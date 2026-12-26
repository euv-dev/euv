use super::*;

/// Mesh identifier for procedural skyscraper blocks in `World3D::create_dense_open_world_city`.
pub const DENSE_TOWER_MESH_NAME: &str = "dense_tower";
/// Center X coordinate in meters of the closed-loop coastal city stadium circuit.
pub const CITY_LOOP_CENTER_X: f32 = 64.0;
/// Half-length along Z in meters of the parallel West and East straights of the closed-loop circuit.
pub const CITY_LOOP_STRAIGHT_HALF_Z: f32 = 140.0;
/// Semicircular turn centerline radius in meters of the closed-loop coastal city circuit.
pub const CITY_LOOP_RADIUS: f32 = 64.0;
/// Half-width in meters of the 4-lane asphalt roadway around the closed-loop centerline (`|road_u| <= 10.2`).
pub const CITY_LOOP_ROAD_HALF_WIDTH: f32 = 10.2;
/// Outer edge distance in meters of the curb and tiled sidewalk band around the centerline (`|road_u| <= 13.8`).
pub const CITY_LOOP_SIDEWALK_HALF_WIDTH: f32 = 13.8;
/// Total continuous centerline circumference in meters of the closed-loop circuit (`4 * 140 + 2 * PI * 64`).
pub const CITY_LOOP_TOTAL_LENGTH: f32 = 560.0 + 2.0 * PI * 64.0;
/// Westernmost X extent in meters of the extended closed-loop city ground plane and Western Sierra mountain range.
pub const CITY_GROUND_X_MIN: f32 = -380.0;
/// Easternmost X extent in meters of the extended closed-loop city and coastal bay ground plane.
pub const CITY_GROUND_X_MAX: f32 = 420.0;
/// Northernmost Z extent in meters of the extended closed-loop city ground plane and northern coastal mountains.
pub const CITY_GROUND_Z_MIN: f32 = -460.0;
/// Southernmost Z extent in meters of the extended closed-loop city ground plane and southern coastal mountains.
pub const CITY_GROUND_Z_MAX: f32 = 460.0;
/// Eastern shoreline X threshold beyond which the open sunlit coastal ocean bay begins.
pub const CITY_EAST_OCEAN_MIN_X: f32 = 144.0;
/// Local-space central high-mounted twin exhaust tip coordinates `[x, y, z]` for Lamborghini supercars.
pub const LAMBORGHINI_EXHAUST_TIPS_LOCAL: [[f32; 3]; 2] = [[-0.20, 0.56, 2.44], [0.20, 0.56, 2.44]];
/// Local-space outboard quad dual-pair exhaust tip coordinates `[x, y, z]` for Ford Mustang S650 supercars.
pub const MUSTANG_S650_EXHAUST_TIPS_LOCAL: [[f32; 3]; 4] = [
    [-0.64, 0.31, 2.42],
    [-0.46, 0.31, 2.42],
    [0.46, 0.31, 2.42],
    [0.64, 0.31, 2.42],
];
/// Human-readable label for `CameraMode3D::Chase`.
pub const CAMERA_LABEL_CHASE: &str = "Chase Dynamic";
/// Human-readable label for `CameraMode3D::Hood`.
pub const CAMERA_LABEL_HOOD: &str = "Close Low Hood";
/// Human-readable label for `CameraMode3D::Cockpit`.
pub const CAMERA_LABEL_COCKPIT: &str = "Cockpit Driver";
/// Human-readable label for `CameraMode3D::Orbit`.
pub const CAMERA_LABEL_ORBIT: &str = "Cinematic Orbit";
/// Human-readable label for `CameraMode3D::Aerial`.
pub const CAMERA_LABEL_AERIAL: &str = "Overhead Helicopter";
/// Human-readable label for `CameraMode3D::FreeFly`.
pub const CAMERA_LABEL_FREE_FLY: &str = "Free Fly";
/// Human-readable label for `CameraMode3D::CinematicDolly`.
pub const CAMERA_LABEL_CINEMATIC_DOLLY: &str = "Cinematic Dolly";
/// Human-readable label for `CameraMode3D::CitySkylinePanorama`.
pub const CAMERA_LABEL_CITY_SKYLINE: &str = "City Skyline";
/// Human-readable label for `CameraMode3D::CityRiverfrontBridge`.
pub const CAMERA_LABEL_CITY_RIVERFRONT: &str = "Riverfront Bridge";
/// Human-readable label for `CameraMode3D::CityDowntownIntersection`.
pub const CAMERA_LABEL_CITY_DOWNTOWN: &str = "Downtown Street";
/// Human-readable label for `CameraMode3D::CityAerialDroneOrbit`.
pub const CAMERA_LABEL_CITY_DRONE: &str = "Aerial Drone Orbit";
/// Human-readable label for `TimeOfDayPreset3D::MorningSunrise`.
pub const TIME_LABEL_MORNING_SUNRISE: &str = "Morning Sunrise";
/// Human-readable label for `TimeOfDayPreset3D::BrightNoon`.
pub const TIME_LABEL_BRIGHT_NOON: &str = "Bright Noon";
/// Human-readable label for `TimeOfDayPreset3D::GoldenSunset`.
pub const TIME_LABEL_GOLDEN_SUNSET: &str = "Golden Sunset";
/// Human-readable label for `TimeOfDayPreset3D::NeonMidnight`.
pub const TIME_LABEL_NEON_MIDNIGHT: &str = "Neon Midnight";
/// Human-readable label for `WeatherPreset3D::ClearSunny`.
pub const WEATHER_LABEL_CLEAR_SUNNY: &str = "Clear Sunny";
/// Human-readable label for `WeatherPreset3D::PartlyCloudy`.
pub const WEATHER_LABEL_PARTLY_CLOUDY: &str = "Partly Cloudy";
/// Human-readable label for `WeatherPreset3D::MistyFog`.
pub const WEATHER_LABEL_MISTY_FOG: &str = "Misty Fog";
/// Human-readable label for `WeatherPreset3D::Rainstorm`.
pub const WEATHER_LABEL_RAINSTORM: &str = "Rainstorm";

/// Default atmospheric preset hour for Morning Sunrise (`6.4`).
pub(crate) const ATMOSPHERE_HOUR_SUNRISE: f32 = 6.4;
/// Default atmospheric preset hour for golden-hour Sunset (`0`).
pub(crate) const ATMOSPHERE_HOUR_SUNSET: f32 = 17.2;
/// Atmospheric preset hour for cyberpunk Rainy Night (`1`).
pub(crate) const ATMOSPHERE_HOUR_RAINY_NIGHT: f32 = 21.4;
/// Atmospheric preset hour for crisp daylight Noon (`2`).
pub(crate) const ATMOSPHERE_HOUR_NOON: f32 = 12.5;
/// Atmospheric preset hour for deep neon Midnight (`3`).
pub(crate) const ATMOSPHERE_HOUR_MIDNIGHT: f32 = 23.0;
/// Maximum simultaneous ambient Niagara rain streaks in Rainstorm mode.
pub(crate) const RAINY_NIGHT_MAX_PARTICLES: usize = 96;
/// Asset name for the sculpted multi-ring volumetric exhaust afterburner flame cone mesh.
pub(crate) const EXHAUST_FLAME_CONE_MESH_NAME: &str = "exhaust_afterburner_cone";
/// Scene object name prefix for volumetric exhaust flame cone layers.
pub(crate) const EXHAUST_FLAME_OBJ_PREFIX: &str = "exhaust_flame_";
/// Maximum exhaust pipes supported simultaneously across all hero vehicles (quad pipes on Mustang S650).
pub(crate) const EXHAUST_MAX_PIPES: usize = 4;
/// Number of layered volumetric flame cones rendered per active exhaust tip (inner core, plasma mid, outer sheath).
pub(crate) const EXHAUST_LAYERS_PER_PIPE: usize = 3;
/// Total pre-allocated volumetric exhaust flame cone scene objects (`EXHAUST_MAX_PIPES * EXHAUST_LAYERS_PER_PIPE`).
pub(crate) const EXHAUST_TOTAL_FLAME_OBJECTS: usize = EXHAUST_MAX_PIPES * EXHAUST_LAYERS_PER_PIPE;
/// Maximum active Niagara particles allowed when emitting continuous boost afterburner plumes.
pub(crate) const EXHAUST_BOOST_MAX_PARTICLES: usize = 240;
/// Maximum active Niagara particles allowed when emitting idle/cruise translucent exhaust vapor.
pub(crate) const EXHAUST_VAPOR_MAX_PARTICLES: usize = 64;
/// Sustained equilibrium nitro/turbo reserve plateau during continuous Shift overdrive boost (never drains to zero).
pub(crate) const VEHICLE_BOOST_SUSTAIN_CHARGE: f32 = 0.86;
/// Exponential spool-up rate per second for smooth Shift turbocharger build-up.
pub(crate) const VEHICLE_BOOST_SPOOL_UP_RATE: f32 = 4.8;
/// Exponential spool-down rate per second when releasing Shift boost.
pub(crate) const VEHICLE_BOOST_SPOOL_DOWN_RATE: f32 = 4.2;
/// Exponential approach rate per second for the live overdrive gauge plateau while boosting.
pub(crate) const VEHICLE_BOOST_GAUGE_APPROACH_RATE: f32 = 2.4;
/// Natural aerodynamic overspeed bleed coefficient per second above normal top speed after releasing Shift.
pub(crate) const VEHICLE_OVERSPEED_AERO_BLEED: f32 = 0.45;
/// Duration in seconds of crisp off-throttle lift or upshift exhaust backfire pop bursts.
pub(crate) const VEHICLE_BACKFIRE_DURATION_SECS: f32 = 0.22;
/// Minimum continuous stalled duration in seconds below `NPC_STUCK_SPEED_MPS` before triggering 3-point reverse unstick recovery.
pub(crate) const NPC_STUCK_TRIGGER_SECS: f32 = 0.75;
/// Speed threshold in meters per second below which an intending-to-move NPC accumulates `stuck_timer`.
pub(crate) const NPC_STUCK_SPEED_MPS: f32 = 1.2;
/// Duration in seconds of the active Ackermann reverse-and-turn unstick maneuver.
pub(crate) const NPC_UNSTICK_REVERSE_SECS: f32 = 1.4;
/// Target reverse speed in meters per second during active 3-point unstick recovery.
pub(crate) const NPC_UNSTICK_REVERSE_SPEED_MPS: f32 = -6.5;
/// Active Ackermann reverse steering yaw rate magnitude in radians per second during unstick recovery.
pub(crate) const NPC_UNSTICK_YAW_RATE_RAD_S: f32 = 1.85;
/// Duration in seconds to hold a verified obstacle-free escape heading after reversing clear of a wall.
pub(crate) const NPC_ESCAPE_HOLD_SECS: f32 = 1.35;
/// Near obstacle feeler probe distance in meters for the 5-ray NPC avoidance fan.
pub(crate) const NPC_FEELER_NEAR_M: f32 = 3.5;
/// Far obstacle feeler probe distance in meters for the 5-ray NPC avoidance fan.
pub(crate) const NPC_FEELER_FAR_M: f32 = 9.5;
/// Five-ray obstacle feeler heading offsets in radians (`-55°, -25°, 0°, +25°, +55°`).
pub(crate) const NPC_FEELER_ANGLES_RAD: [f32; 5] =
    [-0.959_931, -0.436_332, 0.0, 0.436_332, 0.959_931];
/// Eight candidate forward escape heading offsets in radians (`±35°, ±70°, ±105°, ±140°`) scanned after reverse unstick.
pub(crate) const NPC_ESCAPE_CANDIDATE_ANGLES_RAD: [f32; 8] = [
    0.610_865, -0.610_865, 1.221_73, -1.221_73, 1.832_596, -1.832_596, 2.443_461, -2.443_461,
];
/// Six-speed gearbox upshift speed thresholds in meters per second for realistic RPM and shift backfire pops.
pub(crate) const VEHICLE_GEAR_THRESHOLDS_MPS: [f32; 6] = [0.0, 11.0, 20.0, 29.0, 38.0, 45.0];
/// Scene object name prefix for neon overhead arch glows dynamically scaled by time of day.
pub(crate) const CITY_OBJ_ARCH_GLOW_PREFIX: &str = "arch_glow_";
/// Scene object name prefix for neon streetlamp heads dynamically scaled by time of day.
pub(crate) const CITY_OBJ_LAMP_HEAD_PREFIX: &str = "lamp_head_";
/// Scene object name for the overhead expressway tunnel ceiling slab.
pub(crate) const CITY_OBJ_MINATO_TUNNEL_CEILING: &str = "minato_tunnel_ceiling";
/// Scene object name prefix for overhead roadway arch beams.
pub(crate) const CITY_OBJ_ARCH_BEAM_PREFIX: &str = "arch_beam_";
/// Scene object name prefix for hero boulevard skyscrapers.
pub(crate) const CITY_OBJ_TOWER_PREFIX: &str = "city_tower";
/// Car camera cycle order for the `C` key (`Chase`, `Hood`, `Cockpit`, `Orbit`, `Aerial`).
pub(crate) const CAR_CAMERA_CYCLE: [CameraMode3D; 5] = [
    CameraMode3D::Chase,
    CameraMode3D::Hood,
    CameraMode3D::Cockpit,
    CameraMode3D::Orbit,
    CameraMode3D::Aerial,
];
/// Asset name for the sculpted multi-spoke rotating wheel mesh for Lamborghini supercars.
pub(crate) const WHEEL_MESH_LAMBORGHINI: &str = "wheel_lamborghini_spoke";
/// Asset name for the sculpted multi-spoke rotating wheel mesh for Mustang S650 supercars.
pub(crate) const WHEEL_MESH_MUSTANG: &str = "wheel_mustang_spoke";
/// Asset name for the sculpted multi-spoke rotating wheel mesh for NPC executive sedans.
pub(crate) const WHEEL_MESH_NPC_SEDAN: &str = "wheel_npc_sedan_spoke";
/// Asset name for the sculpted multi-spoke rotating wheel mesh for NPC sport coupes.
pub(crate) const WHEEL_MESH_NPC_COUPE: &str = "wheel_npc_coupe_spoke";
/// Asset name for the sculpted multi-spoke rotating wheel mesh for NPC luxury SUVs.
pub(crate) const WHEEL_MESH_NPC_SUV: &str = "wheel_npc_suv_spoke";
/// Scene object name prefix for dynamic rotating player vehicle wheels.
pub(crate) const PLAYER_WHEEL_OBJ_PREFIX: &str = "player_wheel_";
/// Scene object name prefix for dynamic rotating NPC vehicle wheels.
pub(crate) const NPC_WHEEL_OBJ_PREFIX: &str = "npc_wheel_";
/// Maximum physical front-wheel steering angle magnitude in radians (`~27.5 degrees`).
pub(crate) const VEHICLE_MAX_FRONT_STEER_RAD: f32 = 0.48;
/// Exponential smoothing rate per second for front-wheel steering actuation.
pub(crate) const VEHICLE_FRONT_STEER_RESP_RATE: f32 = 16.0;
/// City camera cycle order for the `K` key (`Skyline`, `Riverfront`, `Downtown`, `Drone Orbit`).
pub(crate) const CITY_CAMERA_CYCLE: [CameraMode3D; 4] = [
    CameraMode3D::CitySkylinePanorama,
    CameraMode3D::CityRiverfrontBridge,
    CameraMode3D::CityDowntownIntersection,
    CameraMode3D::CityAerialDroneOrbit,
];
/// Asset name for instanced Vice Boulevard coastal palm trees.
pub(crate) const CITY_PALM_MESH_NAME: &str = "vice_palm_tree";
/// Asset name for distant skyline silhouette towers framing the horizon.
pub(crate) const CITY_SKYLINE_MESH_NAME: &str = "skyline_silhouette";
/// Asset name for coastal seawall parapet segments enclosing the city island.
pub(crate) const CITY_SEAWALL_MESH_NAME: &str = "coastal_seawall";
/// Asset name for the surrounding animated liquid ocean boundary mesh.
pub(crate) const CITY_OCEAN_MESH_NAME: &str = "coastal_ocean_water";
/// Asset name for the closed-loop boulevard road ground mesh.
pub(crate) const CITY_GROUND_MESH_NAME: &str = "wet_asphalt_boulevard";
/// Scene object name for the primary ground surface.
pub(crate) const CITY_GROUND_OBJ_NAME: &str = "city_ground";
/// Asset name for retroreflective road lane studs.
pub(crate) const CITY_LANE_STUD_MESH_NAME: &str = "lane_stripe";
/// Asset name for generic structural unit box geometry.
pub(crate) const CITY_UNIT_BOX_MESH_NAME: &str = "city_skyscraper";
/// Asset name for glowing architectural accent trim boxes.
pub(crate) const CITY_NEON_SIGN_MESH_NAME: &str = "neon_sign";
/// Asset name for Archetype 1 Art-Deco stepped setback tower.
pub(crate) const CITY_MESH_ART_DECO: &str = "building_art_deco";
/// Asset name for Archetype 2 chamfered octagonal glass tower.
pub(crate) const CITY_MESH_CHAMFERED: &str = "building_chamfered_glass";
/// Asset name for Archetype 3 twisted tapering futuristic spire.
pub(crate) const CITY_MESH_TWISTED: &str = "building_twisted_spire";
/// Asset name for Archetype 4 cantilevered contemporary tech tower.
pub(crate) const CITY_MESH_CANTILEVER: &str = "building_cantilever_tech";
/// Asset name for Archetype 5 cylindrical landmark glass tower.
pub(crate) const CITY_MESH_CYLINDER: &str = "building_cylindrical_landmark";
/// Asset name for Archetype 6 boutique neo-classical boulevard podium block.
pub(crate) const CITY_MESH_BOUTIQUE: &str = "building_boutique_podium";
/// Asset name for the Lamborghini Aventador SVJ hero supercar mesh.
pub(crate) const CITY_MESH_AVENTADOR: &str = "hero_aventador_svj";
/// Asset name for the Ford Mustang Shelby GT500 Cobra hero supercar mesh.
pub(crate) const CITY_MESH_SHELBY: &str = "hero_shelby_cobra";
/// Asset name for the sculpted wheel-less NPC executive sedan mesh.
pub(crate) const CITY_MESH_NPC_SEDAN: &str = "npc_sculpted_sedan";
/// Asset name for the sculpted wheel-less NPC sport coupe mesh.
pub(crate) const CITY_MESH_NPC_COUPE: &str = "npc_sculpted_coupe";
/// Asset name for the sculpted wheel-less NPC luxury SUV mesh.
pub(crate) const CITY_MESH_NPC_SUV: &str = "npc_sculpted_suv";
/// Scene object name for the drivable player hero vehicle.
pub(crate) const CITY_OBJ_PLAYER_CAR: &str = "player_gt_car";
/// Eastern coastline X bound in meters of the solid coastal city deck where ocean bay surf foam forms.
pub(crate) const CITY_ISLAND_HALF_X: f32 = CITY_EAST_OCEAN_MIN_X;
/// Northernmost Z bound in meters of the solid coastal city deck for ocean shoreline surf foam.
pub(crate) const CITY_ISLAND_Z_MIN: f32 = CITY_GROUND_Z_MIN;
/// Southernmost Z bound in meters of the solid coastal city deck for ocean shoreline surf foam.
pub(crate) const CITY_ISLAND_Z_MAX: f32 = CITY_GROUND_Z_MAX;
/// Vertical world elevation in meters of the surrounding liquid ocean water surface below the island deck.
pub(crate) const CITY_OCEAN_SURFACE_Y: f32 = -0.34;
/// Horizontal span in meters of the surrounding liquid ocean surface extending to the horizon on all sides.
pub(crate) const CITY_OCEAN_SPAN_M: f32 = 1_800.0;
/// Live-Link JSON delta discriminator for node transform updates.
pub(crate) const LIVE_DELTA_KIND_TRANSFORM: &str = "node_transform";
/// Live-Link JSON delta discriminator for Principled BSDF material updates.
pub(crate) const LIVE_DELTA_KIND_MATERIAL: &str = "material_params";
/// Live-Link JSON delta discriminator for shape-key morph weight updates.
pub(crate) const LIVE_DELTA_KIND_MORPH: &str = "morph_weights";
/// Live-Link JSON delta discriminator for punctual or area light updates.
pub(crate) const LIVE_DELTA_KIND_LIGHT: &str = "light_update";
/// Live-Link JSON delta discriminator for camera pose updates.
pub(crate) const LIVE_DELTA_KIND_CAMERA: &str = "camera_update";
/// Live-Link JSON delta discriminator for Blender Collection visibility toggles.
pub(crate) const LIVE_DELTA_KIND_COLLECTION: &str = "collection_visibility";
/// Live-Link JSON delta discriminator for IBL environment updates.
pub(crate) const LIVE_DELTA_KIND_ENVIRONMENT: &str = "environment_update";
/// JSON field key for delta discriminator.
pub(crate) const LIVE_KEY_KIND: &str = "kind";
/// JSON field key for target node name.
pub(crate) const LIVE_KEY_NODE_NAME: &str = "node_name";
/// JSON field key for translation array.
pub(crate) const LIVE_KEY_TRANSLATION: &str = "translation";
/// JSON field key for rotation quaternion array.
pub(crate) const LIVE_KEY_ROTATION: &str = "rotation";
/// JSON field key for scale array.
pub(crate) const LIVE_KEY_SCALE: &str = "scale";
/// JSON field key indicating Blender Z-up coordinate space.
pub(crate) const LIVE_KEY_BLENDER_Z_UP: &str = "blender_z_up";
/// JSON field key for target material name.
pub(crate) const LIVE_KEY_MATERIAL_NAME: &str = "material_name";
/// JSON field key for base color RGBA factor.
pub(crate) const LIVE_KEY_BASE_COLOR: &str = "base_color_factor";
/// JSON field key for metallic scalar.
pub(crate) const LIVE_KEY_METALLIC: &str = "metallic_factor";
/// JSON field key for roughness scalar.
pub(crate) const LIVE_KEY_ROUGHNESS: &str = "roughness_factor";
/// JSON field key for clearcoat factor.
pub(crate) const LIVE_KEY_CLEARCOAT: &str = "clearcoat_factor";
/// JSON field key for clearcoat roughness scalar.
pub(crate) const LIVE_KEY_CLEARCOAT_ROUGHNESS: &str = "clearcoat_roughness_factor";
/// JSON field key for sheen RGB tint.
pub(crate) const LIVE_KEY_SHEEN_COLOR: &str = "sheen_color_factor";
/// JSON field key for sheen roughness scalar.
pub(crate) const LIVE_KEY_SHEEN_ROUGHNESS: &str = "sheen_roughness_factor";
/// JSON field key for emissive RGB color.
pub(crate) const LIVE_KEY_EMISSIVE: &str = "emissive_factor";
/// JSON field key for HDR emissive strength.
pub(crate) const LIVE_KEY_EMISSIVE_STRENGTH: &str = "emissive_strength";
/// JSON field key for transmission factor.
pub(crate) const LIVE_KEY_TRANSMISSION: &str = "transmission_factor";
/// JSON field key for morph target weights array.
pub(crate) const LIVE_KEY_WEIGHTS: &str = "weights";
/// JSON field key for light index.
pub(crate) const LIVE_KEY_LIGHT_INDEX: &str = "light_index";
/// JSON field key for light color RGB.
pub(crate) const LIVE_KEY_COLOR: &str = "color";
/// JSON field key for light or environment intensity.
pub(crate) const LIVE_KEY_INTENSITY: &str = "intensity";
/// JSON field key for light or camera position.
pub(crate) const LIVE_KEY_POSITION: &str = "position";
/// JSON field key for light direction.
pub(crate) const LIVE_KEY_DIRECTION: &str = "direction";
/// JSON field key for camera pitch.
pub(crate) const LIVE_KEY_PITCH: &str = "pitch";
/// JSON field key for camera vertical FOV degrees.
pub(crate) const LIVE_KEY_FOV_DEG: &str = "fov_deg";
/// JSON field key for collection name.
pub(crate) const LIVE_KEY_COLLECTION_NAME: &str = "collection_name";
/// JSON field key for visibility toggle.
pub(crate) const LIVE_KEY_VISIBLE: &str = "visible";
/// JSON field key for environment Y rotation in radians.
pub(crate) const LIVE_KEY_ROTATION_Y_RAD: &str = "rotation_y_rad";
/// Error message returned when Live-Link delta JSON lacks a valid discriminator.
pub(crate) const ERR_LIVE_DELTA_UNKNOWN_KIND: &str = "unknown or missing live delta kind";
/// Default Blender imported mesh prefix for unnamed primitives.
pub(crate) const BLENDER_IMPORTED_NODE_FALLBACK: &str = "blender_node";
/// Default octahedral resolution for auto-baked procedural sky IBL.
pub(crate) const WORLD_DEFAULT_IBL_OCT_SIZE: u32 = 32;
/// Default BRDF LUT resolution for auto-baked procedural sky IBL.
pub(crate) const WORLD_DEFAULT_IBL_LUT_SIZE: u32 = 32;
/// Maximum linear displacement per continuous collision detection substep in meters (smaller than thinnest lamp pole).
pub(crate) const COLLISION_CCD_MAX_STEP_M: f32 = 0.12;
/// Maximum continuous collision detection linear substeps per simulation tick preventing tunneling at arbitrary speeds.
pub(crate) const COLLISION_CCD_MAX_SUBSTEPS: usize = 512;
/// Maximum yaw rotation step per continuous collision detection substep in radians.
pub(crate) const COLLISION_ROT_MAX_STEP_RAD: f32 = 0.06;
/// Maximum continuous collision detection rotation substeps per simulation tick.
pub(crate) const COLLISION_ROT_MAX_SUBSTEPS: usize = 32;
/// Maximum iterative horizontal minimum-translation-vector depenetration passes per vehicle tick.
pub(crate) const COLLISION_MTV_MAX_ITERS: usize = 6;
/// Safety separation bias in meters added to horizontal minimum-translation-vector push-out to clear floating-point contact ties.
pub(crate) const COLLISION_MTV_PUSH_EPS: f32 = 0.015;
/// Maximum single-step horizontal push-out permitted when resolving steering contact against a wall.
pub(crate) const COLLISION_ROT_MAX_PUSH_M: f32 = 0.35;
/// Player supercar base acceleration in meters per second squared.
pub(crate) const VEHICLE_NORMAL_ACCEL_MPS2: f32 = 26.5;
/// Additional low-speed launch torque in meters per second squared tapering off with speed.
pub(crate) const VEHICLE_LAUNCH_BONUS_MPS2: f32 = 30.0;
/// Velocity decay scale in meters per second for first-gear launch torque taper.
pub(crate) const VEHICLE_LAUNCH_TAPER_MPS: f32 = 10.0;
/// Player supercar maximum forward speed without boost in meters per second.
pub(crate) const VEHICLE_NORMAL_TOP_SPEED_MPS: f32 = 32.0;
/// Player supercar maximum reverse speed in meters per second.
pub(crate) const VEHICLE_REVERSE_TOP_SPEED_MPS: f32 = 16.0;
/// Service braking deceleration in meters per second squared.
pub(crate) const VEHICLE_BRAKE_DECEL_MPS2: f32 = 42.0;
/// Nitro boost thrust multiplier applied to forward engine acceleration.
pub(crate) const VEHICLE_BOOST_THRUST_MULT: f32 = 1.75;
/// Player supercar maximum forward speed while Shift boost is active in meters per second.
pub(crate) const VEHICLE_BOOST_TOP_SPEED_MPS: f32 = 50.0;
/// Passive nitro boost charge regeneration rate per second during normal driving.
pub(crate) const VEHICLE_BOOST_REGEN_PER_SEC: f32 = 0.24;
/// Accelerated nitro boost charge regeneration rate per second while powersliding.
pub(crate) const VEHICLE_BOOST_DRIFT_REGEN_PER_SEC: f32 = 0.60;
/// Normal lateral tire friction damping rate per second for sharp cornering.
pub(crate) const VEHICLE_NORMAL_LAT_GRIP: f32 = 9.5;
/// Reduced rear-axle lateral tire friction rate per second while Space handbrake drift is active.
pub(crate) const VEHICLE_DRIFT_LAT_GRIP: f32 = 1.55;
/// Minimum total speed in meters per second required to initiate Space handbrake drift.
pub(crate) const VEHICLE_DRIFT_MIN_SPEED_MPS: f32 = 5.0;
/// Minimum forward velocity component in meters per second required to sustain forward drift.
pub(crate) const VEHICLE_DRIFT_MIN_FWD_MPS: f32 = 2.0;
/// Base steering yaw rate authority in radians per second during normal grip driving.
pub(crate) const VEHICLE_NORMAL_YAW_GAIN: f32 = 2.05;
/// Amplified steering yaw rate authority in radians per second during Space handbrake drift.
pub(crate) const VEHICLE_DRIFT_YAW_GAIN: f32 = 2.85;
/// Minimum sustained drift duration in seconds required to earn an exit-drift speed kick.
pub(crate) const VEHICLE_DRIFT_EXIT_MIN_SECS: f32 = 0.35;
/// Minimum peak slip angle in radians required to earn an exit-drift speed kick.
pub(crate) const VEHICLE_DRIFT_EXIT_MIN_SLIP_RAD: f32 = 0.20;
/// Forward speed surge in meters per second delivered on releasing a sustained powerslide.
pub(crate) const VEHICLE_DRIFT_EXIT_KICK_MPS: f32 = 5.5;
/// Linear rolling resistance drag coefficient per second.
pub(crate) const VEHICLE_ROLLING_DRAG: f32 = 0.95;
/// Quadratic aerodynamic drag coefficient per meter.
pub(crate) const VEHICLE_AERO_DRAG: f32 = 0.018;
/// Simulated chassis mass in kilograms for the player supercar.
pub(crate) const VEHICLE_PLAYER_MASS_KG: f32 = 1_500.0;
/// Simulated chassis yaw moment of inertia in kilogram-square-meters for the player supercar.
pub(crate) const VEHICLE_PLAYER_INERTIA_YAW: f32 = 3_200.0;
/// Simulated chassis mass in kilograms for dynamic NPC rigid-body vehicles.
pub(crate) const VEHICLE_NPC_MASS_KG: f32 = 1_350.0;
/// Simulated chassis yaw moment of inertia in kilogram-square-meters for dynamic NPC vehicles.
pub(crate) const VEHICLE_NPC_INERTIA_YAW: f32 = 2_800.0;
/// Coefficient of restitution for car-vs-building rigid-body collisions.
pub(crate) const COLLISION_WALL_RESTITUTION: f32 = 0.28;
/// Coulomb wall-scrape tangential friction coefficient for car-vs-building collisions.
pub(crate) const COLLISION_WALL_FRICTION: f32 = 0.35;
/// Coefficient of restitution for dynamic car-vs-car rigid-body OBB impacts.
pub(crate) const COLLISION_CAR_RESTITUTION: f32 = 0.42;
/// Coulomb tangential friction coefficient for dynamic car-vs-car OBB impacts.
pub(crate) const COLLISION_CAR_FRICTION: f32 = 0.30;
/// Maximum angular spin speed in radians per second clamped after rigid-body impulses.
pub(crate) const VEHICLE_MAX_YAW_RATE_RAD_S: f32 = 6.5;
/// Maximum dynamic chase camera FOV widen in degrees during nitro boost.
pub(crate) const CAMERA_BOOST_FOV_MAX_DEG: f32 = 9.0;
/// Base chase camera field of view in degrees.
pub(crate) const CAMERA_BASE_FOV_DEG: f32 = 48.0;
/// Open inner landmark island courtyard plaza loop waypoints `(x, z)` entirely off the asphalt road (`|road_u| > 10.2`).
pub(crate) const NPC_INNER_PLAZA_WAYPOINTS: [(f32, f32); 6] = [
    (38.0, -137.0),
    (91.0, -137.0),
    (91.0, -12.0),
    (91.0, 128.0),
    (38.0, 128.0),
    (38.0, -12.0),
];
/// Open west outer urban plaza waypoints `(x, z)` entirely outside the asphalt loop (`|road_u| > 10.2`).
pub(crate) const NPC_OUTER_PLAZA_WAYPOINTS: [(f32, f32); 4] = [
    (-72.0, -118.0),
    (-72.0, 118.0),
    (-112.0, 118.0),
    (-112.0, -118.0),
];
/// Open cross-courtyard waypoints `(x, z)` weaving through inner landmark island plazas (`|road_u| > 10.2`).
pub(crate) const NPC_COURTYARD_CROSS_WAYPOINTS: [(f32, f32); 6] = [
    (38.0, 78.0),
    (91.0, 78.0),
    (91.0, -55.0),
    (38.0, -55.0),
    (38.0, -96.0),
    (91.0, -96.0),
];
/// Minimum `World3D::objects` count required before hierarchical `ObjectBvh4` frustum culling replaces the flat loop.
pub(crate) const OBJECT_BVH4_MIN_OBJECTS: usize = 64;
