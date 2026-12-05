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

/// Page header title for the `/blender` Jianlai Ink-Wash Donghua 3D Studio & Massive-Asset Streaming Lab route.
pub(crate) const BLENDER_PAGE_TITLE: &str = "Blender 3D Studio · Jianlai Ink-Wash Donghua";

/// Page header subtitle describing the sculpted 27-bone rigged hero, cliff pavilion, ultimate VFX, and 1,024-tex streaming lab.
pub(crate) const BLENDER_PAGE_SUBTITLE: &str = "Full-pipeline Jianlai ink-wash 3D showcase: 27-bone LBS/DQS rig, Sword-Tip IK, Verlet cloth, Shape Keys, 5 NLA ultimates, 6 Blender render modes, and 256-sword streaming vortex.";

/// Top-level tab label for Tab 1 (Jianlai Ink-Wash 3D Studio).
pub(crate) const BLENDER_TAB_STUDIO: &str = "Jianlai Ink-Wash Studio";

/// Top-level tab label for Tab 2 (Celestial Sword-Vortex Streaming Lab).
pub(crate) const BLENDER_TAB_STRESS: &str = "Sword-Vortex Stress Lab";

/// Tab 1 primary viewport card title.
pub(crate) const BLENDER_STUDIO_CARD_TITLE: &str = "Jianlai Ink-Wash 3D Production Viewport";

/// Tab 1 primary viewport card subtitle.
pub(crate) const BLENDER_STUDIO_CARD_SUB: &str = "Sculpted swordsman rig, flying-eave pavilion, eroded karst cliffs, cliff pine, 18-sword Bagua halo, and Sky-Cleaving Sword Qi.";

/// Tab 1 inspector rail card title.
pub(crate) const BLENDER_INSPECTOR_TITLE: &str = "Blender Rig, Action & Render Inspector";

/// Tab 1 inspector rail card subtitle.
pub(crate) const BLENDER_INSPECTOR_SUB: &str = "Live NLA actions, ultimate attacks, 6 render modes, LBS/DQS, IK, Verlet cloth, Shape Keys, and Principled BSDF.";

/// Tab 1 structured `.blend` SDNA & production specification card title.
pub(crate) const BLENDER_SPEC_CARD_TITLE: &str = "Blender Pipeline & Rig Architecture";

/// Tab 1 structured specification card subtitle.
pub(crate) const BLENDER_SPEC_CARD_SUB: &str = "Real-time `.blend` SDNA inspection, 27-bone armature hierarchy, procedural ink-wash shaders, and VFX telemetry.";

/// Tab 2 primary viewport card title.
pub(crate) const BLENDER_STRESS_CARD_TITLE: &str =
    "256-Entity Celestial Sword-Vortex Streaming Viewport";

/// Tab 2 primary viewport card subtitle.
pub(crate) const BLENDER_STRESS_CARD_SUB: &str = "Streams 1,024 PBR mip-tail/mid/full textures + 256 instanced sculpted spirit swords, jade talismans, and monolith spires under <= 4 MB / <= 1.5 ms caps.";

/// Tab 2 controls card title.
pub(crate) const BLENDER_STRESS_CTRL_TITLE: &str = "Burst, Fly-Through & Budget Controls";

/// Tab 2 controls card subtitle.
pub(crate) const BLENDER_STRESS_CTRL_SUB: &str = "Trigger full 1,280-asset burst, toggle velocity-predicted spatial prefetch fly-through, and test strict VRAM caps.";

/// Tab 2 telemetry card title.
pub(crate) const BLENDER_TELEMETRY_TITLE: &str = "Live Streaming & GPU Telemetry HUD";

/// Tab 2 telemetry card subtitle.
pub(crate) const BLENDER_TELEMETRY_SUB: &str = "Real-time StreamingTelemetrySnapshot, GpuUploadBelt compliance, mip residency tiers, and meshlet/LOD cull ratios.";

/// Studio viewport canvas accessible title.
pub(crate) const BLENDER_VP_STUDIO_TITLE: &str = "Jianlai Ink-Wash Blender 3D Studio Viewport";

/// Stress lab viewport canvas accessible title.
pub(crate) const BLENDER_VP_STRESS_TITLE: &str =
    "Celestial Sword-Vortex Massive-Asset Streaming Viewport";

/// Scene preset label 0 (Full Jianlai Hero & Immortal Cliff Stage).
pub(crate) const BLENDER_PRESET_MECH: &str = "Jianlai Cliff";

/// Scene preset label 1 (Five Sculpted Spirit Swords PBR Gallery).
pub(crate) const BLENDER_PRESET_PBR: &str = "Spirit Swords";

/// Scene preset label 2 (Flying-Eave Pavilion Multi-Cam Showcase).
pub(crate) const BLENDER_PRESET_ARCH: &str = "Pavilion Cams";

/// Hardware PBR debug shading segmented option 0.
pub(crate) const BLENDER_DBG_LIT: &str = "Lit";

/// Hardware PBR debug shading segmented option 1.
pub(crate) const BLENDER_DBG_MESHLETS: &str = "Meshlets";

/// Hardware PBR debug shading segmented option 2.
pub(crate) const BLENDER_DBG_LOD: &str = "LOD";

/// Hardware PBR debug shading segmented option 3.
pub(crate) const BLENDER_DBG_MIPS: &str = "Mip Res";

/// Shader debug channel segmented option 0 (Normals).
pub(crate) const BLENDER_SH_DBG_NORMALS: &str = "Normals";

/// Shader debug channel segmented option 1 (Roughness / Metallic).
pub(crate) const BLENDER_SH_DBG_PBR: &str = "Rough/Met";

/// Shader debug channel segmented option 2 (Depth).
pub(crate) const BLENDER_SH_DBG_DEPTH: &str = "Depth";

/// Shader debug channel segmented option 3 (Freestyle Ink Contour).
pub(crate) const BLENDER_SH_DBG_FREESTYLE: &str = "Ink Line";

/// VRAM budget segmented option 0 (64 MB Strict Mobile).
pub(crate) const BLENDER_VRAM_MOBILE: &str = "64 MB Mobile";

/// VRAM budget segmented option 1 (256 MB Standard).
pub(crate) const BLENDER_VRAM_STANDARD: &str = "256 MB Std";

/// VRAM budget segmented option 2 (512 MB Desktop).
pub(crate) const BLENDER_VRAM_DESKTOP: &str = "512 MB Desk";

/// Section heading for Scene Preset switcher.
pub(crate) const BLENDER_SEC_PRESET: &str = "Sculpted Scene Stage";

/// Section heading for 6 Blender Render Modes.
pub(crate) const BLENDER_SEC_RENDER_MODE: &str = "Blender Render Mode (6 Passes)";

/// Section heading for Shader Debug Channels.
pub(crate) const BLENDER_SEC_SHADER_DEBUG: &str = "Shader Debug Channel";

/// Section heading for Hardware GPU Pass Debug Shading switcher.
pub(crate) const BLENDER_SEC_DEBUG: &str = "Hardware PBR Pass Overlay";

/// Section heading for Camera Switcher.
pub(crate) const BLENDER_SEC_CAMERAS: &str = "Cinematic Cameras";

/// Section heading for Collections Visibility Tree.
pub(crate) const BLENDER_SEC_COLLECTIONS: &str = "Blender Collections";

/// Section heading for 5 NLA Martial Actions & Ultimates.
pub(crate) const BLENDER_SEC_ACTIONS: &str = "NLA Martial Actions & Ultimates";

/// Section heading for Rigging, IK, Verlet Cloth & Shape Keys.
pub(crate) const BLENDER_SEC_ANIM: &str = "Armature, IK, Verlet Cloth & Shape Keys";

/// Section heading for Principled BSDF Material Inspector.
pub(crate) const BLENDER_SEC_MATERIAL: &str = "Principled BSDF Material Override";

/// Section heading for VRAM budget selector.
pub(crate) const BLENDER_SEC_VRAM: &str = "VRAM Budget Mode";

/// Button label triggering the 1,024-texture + 256-mesh live streaming burst.
pub(crate) const BLENDER_BTN_TRIGGER_BURST: &str = "Trigger 1,024-Tex + 256-Mesh Burst";

/// Button label returning camera to Hero 3/4 Orbit.
pub(crate) const BLENDER_BTN_CAM_ORBIT: &str = "Hero 3/4";

/// Button label switching to Low-Angle Ultimate framing.
pub(crate) const BLENDER_BTN_CAM_HERO: &str = "Ultimate Low";

/// Button label switching to Wide Cliff Panorama framing.
pub(crate) const BLENDER_BTN_CAM_WIDE: &str = "Cliff Wide";

/// Button label switching to Bagua Overhead framing.
pub(crate) const BLENDER_BTN_CAM_TOP: &str = "Bagua Top";

/// Button label resetting orbit camera view.
pub(crate) const BLENDER_BTN_CAM_RESET: &str = "Reset";

/// Button label toggling NLA Play/Pause.
pub(crate) const BLENDER_BTN_PLAY_PAUSE: &str = "Play / Pause";

/// Button label stepping timeline backward.
pub(crate) const BLENDER_BTN_SCRUB_BACK: &str = "-0.25s";

/// Button label stepping timeline forward.
pub(crate) const BLENDER_BTN_SCRUB_FWD: &str = "+0.25s";

/// Button label triggering Action 0: Ink Stance.
pub(crate) const BLENDER_BTN_ACT_STANCE: &str = "Ink Stance";

/// Button label triggering Action 1: Flowing Sword Dance.
pub(crate) const BLENDER_BTN_ACT_DANCE: &str = "Sword Dance";

/// Button label triggering Ultimate Action 2: Myriad Swords Return.
pub(crate) const BLENDER_BTN_ACT_MYRIAD: &str = "Myriad Swords Ult";

/// Button label triggering Ultimate Action 3: Sky-Cleaving Sword Qi.
pub(crate) const BLENDER_BTN_ACT_CLEAVE: &str = "Sky-Cleave Qi Ult";

/// Button label triggering Action 4: Cloud-Step Glide.
pub(crate) const BLENDER_BTN_ACT_GLIDE: &str = "Cloud Glide";

/// Button label for Render Mode 0: Ink-Wash Donghua.
pub(crate) const BLENDER_BTN_RM_INK: &str = "Ink-Wash";

/// Button label for Render Mode 1: Cycles PBR.
pub(crate) const BLENDER_BTN_RM_CYCLES: &str = "Cycles PBR";

/// Button label for Render Mode 2: Eevee Volumetric.
pub(crate) const BLENDER_BTN_RM_EEVEE: &str = "Eevee Mist";

/// Button label for Render Mode 3: Solid Matcap Clay.
pub(crate) const BLENDER_BTN_RM_MATCAP: &str = "Matcap Clay";

/// Button label for Render Mode 4: Wireframe + Armature Bones.
pub(crate) const BLENDER_BTN_RM_WIRE: &str = "Wire + Bones";

/// Button label for Render Mode 5: Shader Debug Pass.
pub(crate) const BLENDER_BTN_RM_DEBUG: &str = "Debug Pass";

/// Button label cycling Principled BSDF Base Color swatch.
pub(crate) const BLENDER_BTN_CYCLE_TINT: &str = "Cycle Mineral Pigment";

/// Switch label toggling Dual Quaternion Skinning (`DQS`) vs Linear Blend (`LBS`).
pub(crate) const BLENDER_SWITCH_DQS: &str = "Dual Quaternion Skinning (DQS vs LBS)";

/// Switch label toggling 3D 27-Bone Octahedral Armature Visualizer overlay.
pub(crate) const BLENDER_SWITCH_BONES: &str = "3D Armature Bones Overlay (27 Bones)";

/// Switch label toggling live Sword-Tip IK (`IkSolver3D`).
pub(crate) const BLENDER_SWITCH_IK: &str = "Sword-Tip IK Solver (Two-Bone + FABRIK)";

/// Switch label toggling live Verlet Cloth & Hair Ribbon Physics.
pub(crate) const BLENDER_SWITCH_CLOTH: &str = "Verlet Cloth & Hair Ribbon Physics";

/// Switch label toggling Freestyle Inverted-Hull Calligraphy Ink Outlines.
pub(crate) const BLENDER_SWITCH_FREESTYLE: &str = "Freestyle Ink Silhouette Outlines";

/// Switch label toggling `HeroRig` collection visibility.
pub(crate) const BLENDER_SWITCH_COL_HERO: &str = "Collection: HeroRig (Swordsman & Blade)";

/// Switch label toggling `StudioProps` collection visibility.
pub(crate) const BLENDER_SWITCH_COL_PROPS: &str = "Collection: StudioProps (Pavilion & Pine)";

/// Switch label toggling continuous camera fly-through prefetcher in Stress Lab.
pub(crate) const BLENDER_SWITCH_FLY: &str = "Camera Fly-Through (Spatial Prefetch)";

/// Label for Shape Key Battle Aura morph weight slider.
pub(crate) const BLENDER_LBL_MORPH: &str = "Shape Key: Sword-Qi Battle Aura & Billow";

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
    "Raycast Pick: click the hero, spirit sword, pavilion, or cliff spire";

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

/// Badge label for the 27-bone skeletal rig indicator.
pub(crate) const BLENDER_BADGE_RIG: &str = "27-Bone Rig";

/// Badge label for Ink-Wash Donghua Freestyle rendering.
pub(crate) const BLENDER_BADGE_INK: &str = "Ink-Wash Freestyle";

/// Badge label for Verlet Cloth & IK physics.
pub(crate) const BLENDER_BADGE_PHYS: &str = "Verlet + IK";

/// Badge label for Zero-Box sculpted geometry guarantee.
pub(crate) const BLENDER_BADGE_SCULPT: &str = "Zero-Box Sculpt";

/// Specification label 0 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_SDNA: &str = "Pure-Rust .blend SDNA";

/// Specification label 1 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_HERO: &str = "Sculpted Jianlai Hero";

/// Specification label 2 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_STAGE: &str = "Cliff, Pavilion & Pine";

/// Specification label 3 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_VFX: &str = "NLA Actions & Ultimates";

/// Specification label 4 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_SOLVERS: &str = "Skinning, IK & Verlet";

/// Specification label 5 for `EuvDescriptions`.
pub(crate) const BLENDER_DESC_SHADING: &str = "Render & Freestyle Passes";

/// Static description summary for Sculpted Jianlai Hero row.
pub(crate) const BLENDER_DESC_HERO_VAL: &str = "27 bones, layered cross-lapel robes, flared sleeves, jade hairpin, twin hair ribbons, spirit sword & scabbard";

/// Static description summary for Stage row.
pub(crate) const BLENDER_DESC_STAGE_VAL: &str = "Eroded Guilin karst cliff, 7 mountain spires, flying-eave pavilion, Bagua terrace, glowing lanterns, cliff pine";

/// Static description summary for Actions & Ultimates row.
pub(crate) const BLENDER_DESC_VFX_VAL: &str = "5 NLA clips: Ink Stance, Sword Dance, 18-Sword Myriad Halo, Sky-Cleaving Crescent Qi, Cloud-Step Glide";

/// Static description summary for Solvers row.
pub(crate) const BLENDER_DESC_SOLVERS_VAL: &str = "Live LBS/DQS switcher, Two-Bone + FABRIK Sword-Tip IK, Verlet robe cloth & ribbon ropes, 2 Shape Keys";

/// Static description summary for Shading row.
pub(crate) const BLENDER_DESC_SHADING_VAL: &str = "Ink-Wash Donghua, Cycles PBR, Eevee Mist, Solid Matcap Clay, Wireframe + Bones, 4 Shader Debug Passes";

/// Default status string before first scene load.
pub(crate) const BLENDER_DEFAULT_STATUS: &str =
    "Jianlai Ink-Wash 3D Studio + Pure-Rust .blend/.glb/.euv3d v2 ready";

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

/// Chinese mineral pigment swatches cycled by the Principled BSDF Material inspector on `/blender`.
pub(crate) const BLENDER_BASE_COLOR_SWATCHES: [([f32; 4], &str); 5] = [
    ([0.92, 0.94, 0.91, 1.0], "Xuan-Paper Ivory"),
    ([0.24, 0.68, 0.72, 1.0], "Mineral Stone-Cyan"),
    ([0.86, 0.70, 0.28, 1.0], "Gilded Sword-Gold"),
    ([0.76, 0.24, 0.20, 1.0], "Cinnabar Vermilion"),
    ([0.22, 0.54, 0.44, 1.0], "Malachite Cliff-Jade"),
];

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
