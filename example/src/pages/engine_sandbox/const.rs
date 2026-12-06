/// Page title for `/engine-sandbox`.
pub(crate) const SANDBOX_TITLE: &str = "3D Raytrace, Fluid & Algorithms Studio";
/// Page subtitle for `/engine-sandbox`.
pub(crate) const SANDBOX_SUBTITLE: &str = "Declarative EuvSceneStudio integrating live progressive PBR Path Tracing + SVGF, multi-model Ocean/SPH/MAC Fluid simulation, 3D Modeling, Physical Sky/LTC Lighting, and Game Algorithms.";
/// Eyebrow label for `/engine-sandbox`.
pub(crate) const SANDBOX_EYEBROW: &str = "V0.58.0 3D ENGINE KITS";
/// Version badge text for `/engine-sandbox`.
pub(crate) const SANDBOX_BADGE: &str = "5 Core Kits";
/// Toolbar badge text for ray tracing mode.
pub(crate) const SANDBOX_TB_BADGE_RT: &str = "PBR Path Tracing + SVGF";
/// Toolbar badge text for fluid kit.
pub(crate) const SANDBOX_TB_BADGE_FLUID: &str = "Ocean · SPH · MAC";
/// Default fluid kernel status label before the first simulation step reports telemetry.
pub(crate) const SANDBOX_DEFAULT_FLUID_STATUS: &str = "Ocean + Wake · SPH · MAC";
/// Inspector panel title.
pub(crate) const SANDBOX_INSPECTOR_TITLE: &str = "Live Engine Inspector";
/// Telemetry panel title.
pub(crate) const SANDBOX_TELEMETRY_TITLE: &str = "Active Viewport Status";
/// Inspector group title for raytrace viewport controls.
pub(crate) const SANDBOX_GROUP_RT: &str = "Raytrace Viewport";
/// Inspector group title for fluid viewport controls.
pub(crate) const SANDBOX_GROUP_FLUID: &str = "Fluid & Ocean Viewport";
/// Section title for the live fluid simulation viewport.
pub(crate) const SANDBOX_SEC_FLUID_TITLE: &str = "Interactive Fluid & Ocean Simulation";
/// Section subtitle for the fluid viewport.
pub(crate) const SANDBOX_SEC_FLUID_SUB: &str = "Switch between Gerstner/JONSWAP Ocean + Buoyancy, 2D/3D PBF/SPH Liquid, and incompressible staggered MAC Dye/Smoke via keyboard 1/2/3 or the inspector above.";
/// Section title for the live 5-kit core telemetry workbench.
pub(crate) const SANDBOX_SEC_KITS_TITLE: &str = "Live Core Engine Kit Outputs";
/// Section subtitle for the 5-kit workbench.
pub(crate) const SANDBOX_SEC_KITS_SUB: &str = "Real deterministic outputs computed directly by euv-core's modeling, raytrace, fluid_kit, light_rig, and algorithms modules.";
/// Tab 0 label (Modeling Kit).
pub(crate) const SANDBOX_TAB_MODELING: &str = "Modeling Kit";
/// Tab 1 label (Raytrace Engine).
pub(crate) const SANDBOX_TAB_RAYTRACE: &str = "Raytrace";
/// Tab 2 label (Fluid Kit).
pub(crate) const SANDBOX_TAB_FLUID: &str = "Fluid & Ocean";
/// Tab 3 label (Lighting & Atmosphere).
pub(crate) const SANDBOX_TAB_LIGHTING: &str = "Lighting & Sky";
/// Tab 4 label (Game Algorithms).
pub(crate) const SANDBOX_TAB_ALGO: &str = "Algorithms";
/// Raytrace preset options for `EuvPropertyInspector`.
pub(crate) const SANDBOX_RT_PRESET_OPTS: [&str; 3] =
    ["Cornell Box", "Glass Gallery", "Lit Outdoor"];
/// Raytrace integrator mode options for `EuvPropertyInspector`.
pub(crate) const SANDBOX_RT_MODE_OPTS: [&str; 4] = ["PathTrace", "Whitted", "RTAO", "Hybrid"];
/// Fluid solver options for `EuvPropertyInspector`.
pub(crate) const SANDBOX_FLUID_SOLVER_OPTS: [&str; 3] =
    ["Ocean & Buoyancy", "PBF/SPH Liquid", "MAC Dye/Smoke"];
/// Ocean preset options for `EuvPropertyInspector`.
pub(crate) const SANDBOX_OCEAN_PRESET_OPTS: [&str; 4] =
    ["Calm Lagoon", "Coastal Swell", "Open Ocean", "Stormy Gale"];
/// Raytrace viewport accessible stage title.
pub(crate) const SANDBOX_RT_STAGE_TITLE: &str = "PBR Raytrace Viewport";
/// Fluid viewport accessible stage title.
pub(crate) const SANDBOX_FLUID_STAGE_TITLE: &str = "Fluid & Ocean Viewport";
/// Property label for scene preset.
pub(crate) const SANDBOX_PROP_SCENE: &str = "Scene Preset";
/// Property label for integrator mode.
pub(crate) const SANDBOX_PROP_INTEGRATOR: &str = "Integrator";
/// Property label for SVGF denoiser.
pub(crate) const SANDBOX_PROP_SVGF: &str = "SVGF Denoiser";
/// Property label for fluid solver.
pub(crate) const SANDBOX_PROP_FLUID_SOLVER: &str = "Fluid Solver";
/// Property label for ocean sea state.
pub(crate) const SANDBOX_PROP_OCEAN_STATE: &str = "Ocean Sea State";
/// Telemetry label for raytrace kernel.
pub(crate) const SANDBOX_TEL_RT_KEY: &str = "Raytrace Pass";
/// Telemetry label for fluid kernel.
pub(crate) const SANDBOX_TEL_FLUID_KEY: &str = "Fluid Solver";
/// Telemetry label for controls hint.
pub(crate) const SANDBOX_TEL_CONTROLS_KEY: &str = "Viewport Keys";
/// Telemetry value for viewport keyboard controls.
pub(crate) const SANDBOX_TEL_CONTROLS_VAL: &str =
    "1/2/3 Preset · M Mode · D SVGF · Space Pulse · R Reset · F Fullscreen";
