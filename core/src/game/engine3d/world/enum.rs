/// Supported physically based 3D camera controller modes for `World3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum CameraMode3D {
    /// Dynamic third-person chase camera trailing behind the player vehicle.
    #[default]
    Chase,
    /// Close low bumper and hood racing perspective mounted over the front axle.
    Hood,
    /// Continuous 360-degree cinematic side orbital camera around the active vehicle.
    Orbit,
    /// High-altitude overhead helicopter tracking camera above the player vehicle.
    Aerial,
    /// Unrestricted 6-DOF free-fly camera controlled directly by user input.
    FreeFly,
    /// Smooth cinematic dolly camera gliding along a sinusoidal showcase arc.
    CinematicDolly,
    /// First-person driver cockpit camera mounted over the steering column looking through the windshield.
    Cockpit,
    /// Elevated wide city skyline panorama overlooking the downtown towers and coastal bay.
    CitySkylinePanorama,
    /// Scenic riverfront and waterfront bridge overlook framing the shoreline promenade and traffic.
    CityRiverfrontBridge,
    /// Street-level downtown boulevard intersection angle watching supercars and traffic pass by.
    CityDowntownIntersection,
    /// Sweeping high-altitude aerial drone orbit circling the entire coastal metropolis.
    CityAerialDroneOrbit,
}

/// Selectable physical time-of-day lighting presets cycled via the `T` shortcut in `World3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum TimeOfDayPreset3D {
    /// Low warm eastern sunrise sun with rose-gold horizon and soft morning shadows.
    MorningSunrise,
    /// High brilliant midday sun with vivid azure sky and crisp overhead lighting.
    BrightNoon,
    /// Rich amber-coral golden sunset over Vice Boulevard with warm specular highlights.
    #[default]
    GoldenSunset,
    /// Deep neon midnight with silvery moonlight, boosted streetlamps, and blazing car headlights.
    NeonMidnight,
}

/// Selectable dynamic atmospheric weather presets cycled via the `Y` shortcut in `World3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum WeatherPreset3D {
    /// Crisp clear sky with minimal atmospheric haze and dry asphalt grip appearance.
    #[default]
    ClearSunny,
    /// Soft diffused cloud-filtered sunlight with subtle warm-cool horizon haze.
    PartlyCloudy,
    /// Dense atmospheric mist reducing visibility distance with damp road sheen.
    MistyFog,
    /// Overcast storm sky with wet specular asphalt, diagonal wind-driven rain streaks, and tire spray.
    Rainstorm,
}

/// Selectable sculpted hero supercar bodywork and livery archetype for `World3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum HeroVehicleStyle {
    /// Lamborghini Aventador SVJ V12 stealth-fighter angular wedge supercar.
    #[default]
    AventadorV12,
    /// Ford Mustang Shelby GT500 Cobra fastback muscle supercar with twin Le Mans stripes.
    ShelbyCobra,
}

/// Real-time incremental scene mutation received from Blender Live-Link without resetting camera or rebuilding unrelated meshes.
#[derive(Clone, Debug, PartialEq)]
pub enum BlenderLiveDelta3D {
    /// Updates a named scene-graph node's local TRS transform (optionally converting from Blender Z-up).
    NodeTransform {
        /// Target scene-graph node name.
        node_name: String,
        /// Local translation `[x, y, z]`.
        translation: [f32; 3],
        /// Local rotation quaternion `[x, y, z, w]`.
        rotation: [f32; 4],
        /// Local non-uniform scale `[sx, sy, sz]`.
        scale: [f32; 3],
        /// Whether inputs are in Blender Z-up space requiring basis conversion to Engine Y-up.
        blender_z_up: bool,
    },
    /// Updates Principled BSDF parameters on a named material in place.
    MaterialParams {
        /// Target material name inside `World3D::principled_materials`.
        material_name: String,
        /// Optional linear base color RGBA override.
        base_color_factor: Option<[f32; 4]>,
        /// Optional metallic scalar override.
        metallic_factor: Option<f32>,
        /// Optional roughness scalar override.
        roughness_factor: Option<f32>,
        /// Optional clearcoat intensity override.
        clearcoat_factor: Option<f32>,
        /// Optional clearcoat roughness override.
        clearcoat_roughness_factor: Option<f32>,
        /// Optional microfiber sheen RGB tint override.
        sheen_color_factor: Option<[f32; 3]>,
        /// Optional microfiber sheen roughness override.
        sheen_roughness_factor: Option<f32>,
        /// Optional linear emissive RGB override.
        emissive_factor: Option<[f32; 3]>,
        /// Optional HDR emissive luminance strength override.
        emissive_strength: Option<f32>,
        /// Optional optical transmission factor override.
        transmission_factor: Option<f32>,
        /// Optional dielectric index of refraction override.
        ior: Option<f32>,
    },
    /// Updates shape-key morph weights for a named scene-graph node in place.
    MorphWeights {
        /// Target scene-graph node name.
        node_name: String,
        /// Replacement per-shape-key weights.
        weights: Vec<f32>,
    },
    /// Updates parameters on an existing point, spot, or area light by index.
    LightUpdate {
        /// Target light index.
        light_index: usize,
        /// Optional linear RGB emission color.
        color: Option<[f32; 3]>,
        /// Optional luminous intensity.
        intensity: Option<f32>,
        /// Optional world position.
        position: Option<[f32; 3]>,
        /// Optional world emitting direction.
        direction: Option<[f32; 3]>,
    },
    /// Updates the primary viewport camera pose and vertical field of view.
    CameraUpdate {
        /// World-space camera position.
        position: [f32; 3],
        /// Horizontal yaw in radians.
        yaw: f32,
        /// Vertical pitch in radians.
        pitch: f32,
        /// Vertical field of view in degrees.
        fov_deg: f32,
    },
    /// Toggles viewport visibility for a named Blender Collection.
    CollectionVisibility {
        /// Target collection name inside `SceneGraph3D::collections`.
        collection_name: String,
        /// Desired viewport visibility state.
        visible: bool,
    },
    /// Updates IBL environment Y-rotation and global radiance intensity.
    EnvironmentUpdate {
        /// World environment rotation around Y axis in radians.
        rotation_y_rad: f32,
        /// Global IBL intensity multiplier.
        intensity: f32,
    },
}
