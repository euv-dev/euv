use super::*;

/// Embedded compact deterministic Blender 4.2 `.blend` fixture parsed purely in Rust (zero external Blender process).
pub const BLENDER_FIXTURE_BLEND_BYTES: &[u8] =
    include_bytes!("../../../assets/blender/studio_sample.blend");

/// Embedded compact deterministic GLB v2 fixture containing rigged/morphed PBR geometry, cameras, collections, and NLA animations.
pub const BLENDER_FIXTURE_GLB_BYTES: &[u8] =
    include_bytes!("../../../assets/blender/pbr_showcase.glb");

/// Total procedural PBR textures packed into the Massive-Asset Streaming Stress Lab `.euvpak` archive.
pub const BLENDER_STRESS_TEXTURE_COUNT: usize = 1_024;

/// Total sculpted LOD0..3 PBR meshes packed into the Massive-Asset Streaming Stress Lab `.euvpak` archive.
pub const BLENDER_STRESS_MESH_COUNT: usize = 256;

/// Active procedural PBR texture count packed into the Streaming Stress Lab `.euvpak` archive.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const BLENDER_ACTIVE_STRESS_TEXTURE_COUNT: usize = BLENDER_STRESS_TEXTURE_COUNT;

/// Active procedural PBR texture count packed into the Streaming Stress Lab `.euvpak` archive under `guest-wasm`.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const BLENDER_ACTIVE_STRESS_TEXTURE_COUNT: usize = 128;

/// Active sculpted PBR mesh count populated in the Streaming Stress Lab scene.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const BLENDER_ACTIVE_STRESS_MESH_COUNT: usize = BLENDER_STRESS_MESH_COUNT;

/// Active sculpted PBR mesh count populated in the Streaming Stress Lab scene under `guest-wasm`.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const BLENDER_ACTIVE_STRESS_MESH_COUNT: usize = 32;

/// Software viewport resolution scale under `guest-wasm` keeping Blender CPU passes within `<= 384x240` px.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const BLENDER_GUEST_VIEWPORT_RES_SCALE: f32 = 0.40;

/// Page header title for the `/blender` Simple Object Modeling Studio & Streaming Stress Lab route.
pub(crate) const BLENDER_PAGE_TITLE: &str = "Blender 3D Studio · Object Modeling";

/// Page header subtitle describing the sculpted single-object PBR studio, offline `.blend`/`.glb`/`.euv3d` v2 parsing, and streaming stress lab.
pub(crate) const BLENDER_PAGE_SUBTITLE: &str = "Clean single-object 3D modeling showcase: sculpted ceramic mug, studio desk lamp, and fluted vase with Principled BSDF materials, turntable orbit, offline .blend/.glb/.euv3d v2 inspection, and streaming lab.";

/// Top-level tab label for Tab 1 (Object Modeling Studio).
pub(crate) const BLENDER_TAB_STUDIO: &str = "Object Modeling Studio";

/// Top-level tab label for Tab 2 (Streaming Stress Lab).
pub(crate) const BLENDER_TAB_STRESS: &str = "Streaming Stress Lab";

/// Tab 1 primary viewport card title.
pub(crate) const BLENDER_STUDIO_CARD_TITLE: &str = "Blender Single-Object PBR Viewport";

/// Tab 1 primary viewport card subtitle.
pub(crate) const BLENDER_STUDIO_CARD_SUB: &str = "Smooth lathe & Bezier-swept single-object studio modeling with live Principled BSDF glaze/metal edits, turntable rotation, and raycast pick.";

/// Tab 1 inspector rail card title.
pub(crate) const BLENDER_INSPECTOR_TITLE: &str = "Object & Material Inspector";

/// Tab 1 inspector rail card subtitle.
pub(crate) const BLENDER_INSPECTOR_SUB: &str = "Switch sculpted studio objects, frame cameras, spin turntable, toggle collections, and tune Principled BSDF sliders.";

/// Tab 1 structured `.blend` SDNA & modeling specification card title.
pub(crate) const BLENDER_SPEC_CARD_TITLE: &str = "Modeling & Pipeline Specification";

/// Tab 1 structured specification card subtitle.
pub(crate) const BLENDER_SPEC_CARD_SUB: &str = "Pure-Rust `.blend` SDNA offline inspection, smooth surface topology, and hardware PBR shading metrics.";

/// Tab 2 primary viewport card title.
pub(crate) const BLENDER_STRESS_CARD_TITLE: &str = "256-Object Studio Gallery Streaming Viewport";

/// Tab 2 primary viewport card subtitle.
pub(crate) const BLENDER_STRESS_CARD_SUB: &str = "Streams 1,024 PBR mip-tail/mid/full textures + 256 instanced sculpted ceramic mugs, fluted vases, and lamps under <= 4 MB / <= 1.5 ms caps.";

/// Tab 2 controls card title.
pub(crate) const BLENDER_STRESS_CTRL_TITLE: &str = "Burst, Fly-Through & Budget Controls";

/// Tab 2 controls card subtitle.
pub(crate) const BLENDER_STRESS_CTRL_SUB: &str = "Trigger full 1,280-asset burst, toggle velocity-predicted spatial prefetch fly-through, and test strict VRAM caps.";

/// Tab 2 telemetry card title.
pub(crate) const BLENDER_TELEMETRY_TITLE: &str = "Live Streaming & GPU Telemetry HUD";

/// Tab 2 telemetry card subtitle.
pub(crate) const BLENDER_TELEMETRY_SUB: &str = "Real-time StreamingTelemetrySnapshot, GpuUploadBelt compliance, mip residency tiers, and meshlet/LOD cull ratios.";

/// Studio viewport canvas accessible title.
pub(crate) const BLENDER_VP_STUDIO_TITLE: &str = "Blender Single-Object Modeling Studio Viewport";

/// Stress lab viewport canvas accessible title.
pub(crate) const BLENDER_VP_STRESS_TITLE: &str =
    "Blender 256-Object Studio Streaming Stress Viewport";

/// Scene preset label 0 (Sculpted Ceramic Coffee Mug).
pub(crate) const BLENDER_PRESET_MUG: &str = "Ceramic Mug";

/// Scene preset label 1 (Minimalist Studio Desk Lamp).
pub(crate) const BLENDER_PRESET_LAMP: &str = "Desk Lamp";

/// Scene preset label 2 (Fluted Porcelain Vase).
pub(crate) const BLENDER_PRESET_VASE: &str = "Glazed Vase";

/// Hardware PBR debug shading segmented option 0.
pub(crate) const BLENDER_DBG_LIT: &str = "Lit";

/// Hardware PBR debug shading segmented option 1.
pub(crate) const BLENDER_DBG_MESHLETS: &str = "Meshlets";

/// Hardware PBR debug shading segmented option 2.
pub(crate) const BLENDER_DBG_LOD: &str = "LOD";

/// Hardware PBR debug shading segmented option 3.
pub(crate) const BLENDER_DBG_MIPS: &str = "Mip Res";

/// VRAM budget segmented option 0 (64 MB Strict Mobile).
pub(crate) const BLENDER_VRAM_MOBILE: &str = "64 MB Mobile";

/// VRAM budget segmented option 1 (256 MB Standard).
pub(crate) const BLENDER_VRAM_STANDARD: &str = "256 MB Std";

/// VRAM budget segmented option 2 (512 MB Desktop).
pub(crate) const BLENDER_VRAM_DESKTOP: &str = "512 MB Desk";

/// Section heading for Object Preset switcher.
pub(crate) const BLENDER_SEC_PRESET: &str = "Studio Object Model";

/// Section heading for Turntable playback controls.
pub(crate) const BLENDER_SEC_TURNTABLE: &str = "Studio Turntable";

/// Section heading for Camera Switcher.
pub(crate) const BLENDER_SEC_CAMERAS: &str = "Studio Cameras";

/// Section heading for Hardware GPU Pass Debug Shading switcher.
pub(crate) const BLENDER_SEC_DEBUG: &str = "Hardware PBR Pass Overlay";

/// Section heading for Collections Visibility Tree.
pub(crate) const BLENDER_SEC_COLLECTIONS: &str = "Scene Collections";

/// Section heading for Principled BSDF Material Inspector.
pub(crate) const BLENDER_SEC_MATERIAL: &str = "Principled BSDF Material";

/// Section heading for VRAM budget selector.
pub(crate) const BLENDER_SEC_VRAM: &str = "VRAM Budget Mode";

/// Button label triggering the 1,024-texture + 256-mesh live streaming burst.
pub(crate) const BLENDER_BTN_TRIGGER_BURST: &str = "Trigger 1,024-Tex + 256-Mesh Burst";

/// Button label returning camera to Hero 3/4 framing.
pub(crate) const BLENDER_BTN_CAM_HERO: &str = "Hero 3/4";

/// Button label switching to macro close-up framing.
pub(crate) const BLENDER_BTN_CAM_CLOSEUP: &str = "Close-Up";

/// Button label switching to clean side profile framing.
pub(crate) const BLENDER_BTN_CAM_SIDE: &str = "Side View";

/// Button label switching to top-down studio framing.
pub(crate) const BLENDER_BTN_CAM_TOP: &str = "Top View";

/// Button label resetting orbit camera view.
pub(crate) const BLENDER_BTN_CAM_RESET: &str = "Reset";

/// Button label toggling turntable Play/Pause.
pub(crate) const BLENDER_BTN_PLAY_PAUSE: &str = "Spin / Pause";

/// Button label rotating the studio object backward by 30 degrees.
pub(crate) const BLENDER_BTN_ROT_LEFT: &str = "-30 deg";

/// Button label rotating the studio object forward by 30 degrees.
pub(crate) const BLENDER_BTN_ROT_RIGHT: &str = "+30 deg";

/// Button label cycling Principled BSDF Base Color swatch.
pub(crate) const BLENDER_BTN_CYCLE_TINT: &str = "Cycle Studio Finish";

/// Switch label toggling hero object model visibility (`HeroRig` collection).
pub(crate) const BLENDER_SWITCH_COL_HERO: &str = "Collection: Hero Object Model";

/// Switch label toggling studio turntable plinth visibility (`StudioProps` collection).
pub(crate) const BLENDER_SWITCH_COL_PROPS: &str = "Collection: Turntable Plinth";

/// Switch label toggling continuous camera fly-through prefetcher in Stress Lab.
pub(crate) const BLENDER_SWITCH_FLY: &str = "Camera Fly-Through (Spatial Prefetch)";

/// Label for Principled Metallic slider.
pub(crate) const BLENDER_LBL_METALLIC: &str = "Metallic";

/// Label for Principled Roughness slider.
pub(crate) const BLENDER_LBL_ROUGHNESS: &str = "Roughness";

/// Label for Principled Clearcoat slider.
pub(crate) const BLENDER_LBL_CLEARCOAT: &str = "Clearcoat";

/// Label for Principled Emissive strength slider.
pub(crate) const BLENDER_LBL_EMISSIVE: &str = "Emissive Strength";

/// Default pick readout when no object has been raycast-picked yet.
pub(crate) const BLENDER_PICK_IDLE: &str =
    "Raycast Pick: click the mug body, handle, lamp shade, vase, or plinth";

/// Controls help strip displayed beneath the Studio viewport.
pub(crate) const BLENDER_STUDIO_CONTROLS_HINT: &str = "Drag: Orbit · Scroll / Pinch: Zoom · Click: Raycast Pick · WASD / R: Move / Reset · F: Fullscreen";

/// Collection name 0 containing the primary sculpted studio object.
pub(crate) const BLENDER_COL_HERO: &str = "HeroRig";

/// Collection name 1 containing the studio turntable display plinth.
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

/// Badge label for smooth lathe & Bezier swept geometry.
pub(crate) const BLENDER_BADGE_LATHE: &str = "Lathe + Bezier";

/// Badge label for Principled BSDF shading.
pub(crate) const BLENDER_BADGE_PBR: &str = "Principled BSDF";

/// Badge label for offline pure-Rust `.blend`/`.glb`/`.euv3d` inspection.
pub(crate) const BLENDER_BADGE_SDNA: &str = "Offline .blend SDNA";

/// Badge label for 3-level QEM LOD generation.
pub(crate) const BLENDER_BADGE_LOD: &str = "QEM LOD + Meshlets";

/// Specification label 0 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_SDNA: &str = "Pure-Rust .blend SDNA";

/// Specification label 1 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_MODEL: &str = "Primary Sculpted Object";

/// Specification label 2 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_TOPOLOGY: &str = "Smooth Surface Topology";

/// Specification label 3 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_SHADING: &str = "Principled BSDF Lighting";

/// Static description summary for Sculpted Object row.
pub(crate) const BLENDER_DESC_MODEL_VAL: &str = "Ceramic coffee mug (hollow lathe + Bezier C-handle + espresso surface), desk lamp, and fluted porcelain vase";

/// Static description summary for Surface Topology row.
pub(crate) const BLENDER_DESC_TOPOLOGY_VAL: &str = "Area-weighted smooth vertex normals, parallel-transport swept tubes, closed rims, and QEM LOD meshlets";

/// Static description summary for Shading row.
pub(crate) const BLENDER_DESC_SHADING_VAL: &str = "Live metallic, roughness, clearcoat glaze, emissive strength, swatch finishes, and AgX filmic tonemapping";

/// Default status string before first scene load.
pub(crate) const BLENDER_DEFAULT_STATUS: &str =
    "Blender Object Modeling Studio + Pure-Rust .blend/.glb/.euv3d v2 ready";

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

/// Simulated decoded RAM overhead per resident LOD0..3 mesh (`96 KiB`).
pub(crate) const BLENDER_MESH_RESIDENT_BYTES: usize = 96 * 1024;

/// Curated studio glaze and material finish swatches cycled by the Principled BSDF inspector on `/blender`.
pub(crate) const BLENDER_BASE_COLOR_SWATCHES: [([f32; 4], &str); 5] = [
    ([0.93, 0.91, 0.87, 1.0], "Porcelain Ivory"),
    ([0.21, 0.42, 0.64, 1.0], "Cobalt Glaze"),
    ([0.74, 0.36, 0.25, 1.0], "Terracotta Clay"),
    ([0.84, 0.68, 0.34, 1.0], "Brushed Brass"),
    ([0.52, 0.66, 0.58, 1.0], "Sage Celadon"),
];

/// Fallback Blender version string when inspection header is unavailable.
pub(crate) const BLENDER_FALLBACK_VER: &str = "4.02";

/// Turntable state label when spinning.
pub(crate) const BLENDER_TURNTABLE_SPINNING: &str = "Spinning";

/// Turntable state label when paused.
pub(crate) const BLENDER_TURNTABLE_PAUSED: &str = "Paused";

/// Budget compliance status token when within hard caps.
pub(crate) const BLENDER_CAP_PASS: &str = "PASS";

/// Budget compliance status token when approaching or exceeding caps.
pub(crate) const BLENDER_CAP_WARN: &str = "WARN";

/// Object name for the primary ceramic mug body & swept handle.
pub(crate) const STUDIO_OBJ_MUG_BODY: &str = "CeramicMug_Body";

/// Object name for the glossy espresso surface inside the mug.
pub(crate) const STUDIO_OBJ_MUG_COFFEE: &str = "CeramicMug_Espresso";

/// Object name for the desk lamp spun dome shade & turned base.
pub(crate) const STUDIO_OBJ_LAMP_SHADE: &str = "StudioLamp_ShadeAndBase";

/// Object name for the desk lamp brushed-brass gooseneck arm.
pub(crate) const STUDIO_OBJ_LAMP_STEM: &str = "StudioLamp_BrassStem";

/// Object name for the desk lamp warm emissive bulb.
pub(crate) const STUDIO_OBJ_LAMP_BULB: &str = "StudioLamp_WarmBulb";

/// Object name for the fluted glazed porcelain vase.
pub(crate) const STUDIO_OBJ_VASE_BODY: &str = "CeramicVase_Fluted";

/// Object name for the matte walnut turntable studio plinth.
pub(crate) const STUDIO_OBJ_PLINTH: &str = "StudioTurntable_Plinth";

/// Material name for the primary hero ceramic/finish material.
pub(crate) const STUDIO_MAT_HERO: &str = "StudioHero_Principled";

/// Material name for the glossy espresso liquid meniscus.
pub(crate) const STUDIO_MAT_ESPRESSO: &str = "StudioEspresso_Glaze";

/// Material name for the brushed brass desk lamp stem.
pub(crate) const STUDIO_MAT_BRASS: &str = "StudioBrass_Stem";

/// Material name for the warm glowing desk lamp filament bulb.
pub(crate) const STUDIO_MAT_BULB: &str = "StudioBulb_Emissive";

/// Material name for the matte dark walnut turntable plinth.
pub(crate) const STUDIO_MAT_PLINTH: &str = "StudioWalnut_Plinth";

/// Turntable angular rotation speed in radians per second when playing.
pub(crate) const BLENDER_TURNTABLE_SPEED_RAD: f32 = 0.58;

/// Manual turntable step angle in radians (30 degrees).
pub(crate) const BLENDER_TURNTABLE_STEP_RAD: f32 = FRAC_PI_6;
