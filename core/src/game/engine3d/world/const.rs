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
/// Westernmost X extent in meters of the extended closed-loop city ground plane.
pub const CITY_GROUND_X_MIN: f32 = -160.0;
/// Easternmost X extent in meters of the extended closed-loop city and coastal bay ground plane.
pub const CITY_GROUND_X_MAX: f32 = 420.0;
/// Northernmost Z extent in meters of the extended closed-loop city ground plane.
pub const CITY_GROUND_Z_MIN: f32 = -320.0;
/// Southernmost Z extent in meters of the extended closed-loop city ground plane.
pub const CITY_GROUND_Z_MAX: f32 = 320.0;
/// Eastern shoreline X threshold beyond which the open sunlit coastal ocean bay begins.
pub const CITY_EAST_OCEAN_MIN_X: f32 = 144.0;

/// Default atmospheric preset hour for golden-hour Sunset (`0`).
pub(crate) const ATMOSPHERE_HOUR_SUNSET: f32 = 17.2;
/// Atmospheric preset hour for cyberpunk Rainy Night (`1`).
pub(crate) const ATMOSPHERE_HOUR_RAINY_NIGHT: f32 = 21.4;
/// Atmospheric preset hour for crisp daylight Noon (`2`).
pub(crate) const ATMOSPHERE_HOUR_NOON: f32 = 12.5;
/// Atmospheric preset hour for deep neon Midnight (`3`).
pub(crate) const ATMOSPHERE_HOUR_MIDNIGHT: f32 = 23.0;
/// Maximum simultaneous ambient Niagara rain streaks in Rainy Night mode.
pub(crate) const RAINY_NIGHT_MAX_PARTICLES: usize = 20;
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
/// Scene object name for the drivable player hero vehicle.
pub(crate) const CITY_OBJ_PLAYER_CAR: &str = "player_gt_car";
/// Half-width in meters of the solid coastal Vice Boulevard city island along X (`[-52, +52]`).
pub(crate) const CITY_ISLAND_HALF_X: f32 = 52.0;
/// Northernmost Z bound in meters of the solid coastal Vice Boulevard city island.
pub(crate) const CITY_ISLAND_Z_MIN: f32 = -110.0;
/// Southernmost Z bound in meters of the solid coastal Vice Boulevard city island.
pub(crate) const CITY_ISLAND_Z_MAX: f32 = 82.0;
/// Vertical world elevation in meters of the surrounding liquid ocean water surface below the island deck.
pub(crate) const CITY_OCEAN_SURFACE_Y: f32 = -0.34;
/// Horizontal span in meters of the surrounding liquid ocean surface extending to the horizon on all sides.
pub(crate) const CITY_OCEAN_SPAN_M: f32 = 1_400.0;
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
