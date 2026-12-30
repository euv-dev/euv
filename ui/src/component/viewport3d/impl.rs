use super::*;

/// Conversion and labeling helpers for `EuvViewport3DDebugView`.
impl EuvViewport3DDebugView {
    /// Returns the numeric GPU shader mode value (`0=LitPBR, 1=Meshlets, 2=LodHeatmap, 3=MipResidency`).
    ///
    /// # Returns
    ///
    /// - `u8` - Hardware shader debug visualization mode index.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Converts a zero-based UI index (`0..=3`) into the matching `EuvViewport3DDebugView` variant.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based mode index.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved debug visualization mode (defaults to `LitPbr` out of range).
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Meshlets,
            2 => Self::LodHeatmap,
            3 => Self::MipResidency,
            _ => Self::LitPbr,
        }
    }

    /// Returns the human-readable UI label for this debug shading visualization mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display label for the mode.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::LitPbr => VIEWPORT3D_DEBUG_LIT,
            Self::Meshlets => VIEWPORT3D_DEBUG_MESHLETS,
            Self::LodHeatmap => VIEWPORT3D_DEBUG_LOD,
            Self::MipResidency => VIEWPORT3D_DEBUG_MIP,
        }
    }
}

/// Default animation, skinning, and morph control state for `EuvViewport3DAnimState`.
impl Default for EuvViewport3DAnimState {
    /// Returns a playing LBS animation state with a single default clip and zeroed timeline.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `EuvViewport3DAnimState`.
    fn default() -> Self {
        Self {
            playing: true,
            clip_index: 0,
            clip_names: vec![VIEWPORT3D_DEFAULT_CLIP_NAME.to_string()],
            timeline_secs: 0.0,
            duration_secs: 4.0,
            skinning_mode: SkinningMode::LinearBlend,
            morph_weight: 0.0,
        }
    }
}

/// Default three-quarter studio orbit camera for `EuvViewport3DCameraState`.
impl Default for EuvViewport3DCameraState {
    /// Returns the canonical three-quarter studio camera looking at the world origin.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `EuvViewport3DCameraState`.
    fn default() -> Self {
        Self {
            target: Vec3::new(0.0, 0.5, 0.0),
            yaw_rad: VIEWPORT3D_DEFAULT_YAW_RAD,
            pitch_rad: VIEWPORT3D_DEFAULT_PITCH_RAD,
            distance: VIEWPORT3D_DEFAULT_DISTANCE,
            fov_deg: VIEWPORT3D_DEFAULT_FOV_DEG,
            near: VIEWPORT3D_DEFAULT_NEAR,
            far: VIEWPORT3D_DEFAULT_FAR,
            orbit_sensitivity: VIEWPORT3D_DEFAULT_ORBIT_SENS,
            pan_sensitivity: VIEWPORT3D_DEFAULT_PAN_SENS,
            zoom_sensitivity: VIEWPORT3D_DEFAULT_ZOOM_SENS,
            move_speed: VIEWPORT3D_DEFAULT_MOVE_SPEED,
            navigation_mode: EuvViewport3DNavigationMode::Orbit,
        }
    }
}

/// Interactive orbit, pan, zoom, keyboard navigation, and preset helpers for `EuvViewport3DCameraState`.
impl EuvViewport3DCameraState {
    /// Computes the unit forward look direction derived from `(yaw_rad, pitch_rad)`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit forward direction vector pointing toward `target`.
    #[must_use]
    pub fn forward(&self) -> Vec3 {
        let yaw: f32 = self.get_yaw_rad();
        let pitch: f32 = self.get_pitch_rad();
        let cp: f32 = pitch.cos();
        Vec3::new(yaw.cos() * cp, pitch.sin(), yaw.sin() * cp).normalize()
    }

    /// Computes the unit right vector orthogonal to `forward()` and world `+Y`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit right basis vector.
    #[must_use]
    pub fn right(&self) -> Vec3 {
        let cross: Vec3 = self.forward().cross(Vec3::new(0.0, 1.0, 0.0));
        if cross.length_sq() < 1e-6 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            cross.normalize()
        }
    }

    /// Computes the unit camera up vector orthogonal to `right()` and `forward()`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit camera up basis vector.
    #[must_use]
    pub fn up(&self) -> Vec3 {
        self.right().cross(self.forward()).normalize()
    }

    /// Computes the world-space eye position at `target - forward() * distance`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - World-space camera eye coordinates.
    #[must_use]
    pub fn eye_position(&self) -> Vec3 {
        self.get_target() - self.forward().scale(self.get_distance())
    }

    /// Converts this orbit camera state into a core `Camera3D` for `Renderer3D`, GPU PBR, and projection math.
    ///
    /// # Returns
    ///
    /// - `Camera3D` - Equivalent perspective `Camera3D`.
    #[must_use]
    pub fn to_camera3d(&self) -> Camera3D {
        let mut cam: Camera3D = Camera3D::default();
        let _: &mut Camera3D = cam
            .set_position(self.eye_position())
            .set_yaw(self.get_yaw_rad())
            .set_pitch(
                self.get_pitch_rad()
                    .clamp(VIEWPORT3D_PITCH_MIN, VIEWPORT3D_PITCH_MAX),
            )
            .set_fov_deg(self.get_fov_deg().clamp(15.0, 120.0))
            .set_near(self.get_near().max(0.01))
            .set_far(self.get_far().max(self.get_near() + 1.0));
        cam
    }

    /// Rotates camera orbit yaw and pitch from a screen-space pointer drag delta `(dx, dy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Horizontal drag delta in logical pixels.
    /// - `f32` - Vertical drag delta in logical pixels.
    pub fn apply_orbit_delta(&mut self, dx: f32, dy: f32) {
        let sens: f32 = self.get_orbit_sensitivity();
        let next_yaw: f32 = (self.get_yaw_rad() + dx * sens).rem_euclid(TAU);
        let next_pitch: f32 =
            (self.get_pitch_rad() - dy * sens).clamp(VIEWPORT3D_PITCH_MIN, VIEWPORT3D_PITCH_MAX);
        let _: &mut Self = self.set_yaw_rad(next_yaw).set_pitch_rad(next_pitch);
    }

    /// Translates the orbit focus target parallel to the view plane from pointer drag delta `(dx, dy)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Horizontal drag delta in logical pixels.
    /// - `f32` - Vertical drag delta in logical pixels.
    pub fn apply_pan_delta(&mut self, dx: f32, dy: f32) {
        let scale: f32 = self.get_distance() * self.get_pan_sensitivity();
        let right_vec: Vec3 = self.right().scale(-dx * scale);
        let up_vec: Vec3 = self.up().scale(dy * scale);
        let next_target: Vec3 = self.get_target() + right_vec + up_vec;
        let _: &mut Self = self.set_target(next_target);
    }

    /// Adjusts orbit distance smoothly from scroll wheel or trackpad vertical delta.
    ///
    /// # Arguments
    ///
    /// - `f32` - Scroll delta along the Y axis (positive zooms out, negative zooms in).
    pub fn apply_zoom_delta(&mut self, scroll_y: f32) {
        let factor: f32 = (1.0 + scroll_y * self.get_zoom_sensitivity()).clamp(0.5, 2.0);
        let next_dist: f32 =
            (self.get_distance() * factor).clamp(VIEWPORT3D_DIST_MIN, VIEWPORT3D_DIST_MAX);
        let _: &mut Self = self.set_distance(next_dist);
    }

    /// Applies keyboard WASD/Arrow/Q/E/R/+- camera controls, returning `true` when camera state changed.
    ///
    /// # Arguments
    ///
    /// - `KeyCode` - Pressed keyboard key.
    /// - `Modifiers` - Active modifier keys (`Shift` accelerates step size `2.5x`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the key mutated camera state.
    pub fn apply_key_navigation(&mut self, code: KeyCode, modifiers: Modifiers) -> bool {
        let boost: f32 = if modifiers.get_shift() { 2.5 } else { 1.0 };
        let step: f32 = self.get_move_speed() * boost;
        let forward_flat: Vec3 = {
            let fwd: Vec3 = self.forward();
            let flat: Vec3 = Vec3::new(fwd.get_x(), 0.0, fwd.get_z());
            if flat.length_sq() < 1e-6 {
                Vec3::new(0.0, 0.0, -1.0)
            } else {
                flat.normalize()
            }
        };
        let right_vec: Vec3 = self.right();
        match code {
            KeyCode::Character('w') | KeyCode::Character('W') | KeyCode::ArrowUp => {
                let _: &mut Self = self.set_target(self.get_target() + forward_flat.scale(step));
                true
            }
            KeyCode::Character('s') | KeyCode::Character('S') | KeyCode::ArrowDown => {
                let _: &mut Self = self.set_target(self.get_target() - forward_flat.scale(step));
                true
            }
            KeyCode::Character('d') | KeyCode::Character('D') | KeyCode::ArrowRight => {
                let _: &mut Self = self.set_target(self.get_target() + right_vec.scale(step));
                true
            }
            KeyCode::Character('a') | KeyCode::Character('A') | KeyCode::ArrowLeft => {
                let _: &mut Self = self.set_target(self.get_target() - right_vec.scale(step));
                true
            }
            KeyCode::Character('e') | KeyCode::Character('E') | KeyCode::PageUp => {
                let _: &mut Self = self.set_target(self.get_target() + Vec3::new(0.0, step, 0.0));
                true
            }
            KeyCode::Character('q') | KeyCode::Character('Q') | KeyCode::PageDown => {
                let _: &mut Self = self.set_target(self.get_target() - Vec3::new(0.0, step, 0.0));
                true
            }
            KeyCode::Character('+') | KeyCode::Character('=') => {
                self.apply_zoom_delta(-90.0);
                true
            }
            KeyCode::Character('-') | KeyCode::Character('_') => {
                self.apply_zoom_delta(90.0);
                true
            }
            KeyCode::Character('r') | KeyCode::Character('R') | KeyCode::Home => {
                self.apply_preset_reset();
                true
            }
            _ => false,
        }
    }

    /// Resets orbit angle, target, and distance to the default three-quarter studio view.
    pub fn apply_preset_reset(&mut self) {
        let _: &mut Self = self
            .set_target(Vec3::new(0.0, 0.5, 0.0))
            .set_yaw_rad(VIEWPORT3D_DEFAULT_YAW_RAD)
            .set_pitch_rad(VIEWPORT3D_DEFAULT_PITCH_RAD)
            .set_distance(VIEWPORT3D_DEFAULT_DISTANCE);
    }

    /// Aligns the camera to a top-down orthographic-like overview preset.
    pub fn apply_preset_top(&mut self) {
        let _: &mut Self = self
            .set_yaw_rad(0.0)
            .set_pitch_rad(-1.38)
            .set_distance(VIEWPORT3D_DEFAULT_DISTANCE * 1.25);
    }

    /// Aligns the camera to a level front elevation preset.
    pub fn apply_preset_front(&mut self) {
        let _: &mut Self = self
            .set_yaw_rad(-FRAC_PI_2)
            .set_pitch_rad(0.0)
            .set_distance(VIEWPORT3D_DEFAULT_DISTANCE);
    }

    /// Aligns the camera to a level side elevation preset.
    pub fn apply_preset_side(&mut self) {
        let _: &mut Self = self
            .set_yaw_rad(0.0)
            .set_pitch_rad(0.0)
            .set_distance(VIEWPORT3D_DEFAULT_DISTANCE);
    }
}

/// Construction helpers converting core `ImportedScene3D` and `World3D` instances into `EuvViewport3DSceneSummary`.
impl EuvViewport3DSceneSummary {
    /// Builds a lightweight Studio inspector summary directly from a parsed Blender/glTF `ImportedScene3D`.
    ///
    /// # Arguments
    ///
    /// - `&ImportedScene3D` - Imported 3D scene graph, meshes, materials, and animations.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated Studio inspector summary.
    #[must_use]
    pub fn from_imported_scene(scene: &ImportedScene3D) -> Self {
        let nodes: Vec<EuvViewport3DNodeItem> = scene
            .get_scene_graph()
            .get_nodes()
            .iter()
            .enumerate()
            .map(|(idx, node): (usize, &SceneNode3D)| {
                EuvViewport3DNodeItem::new(
                    idx as u32,
                    node.get_name().clone(),
                    node.get_depth(),
                    node.get_visible(),
                    node.try_get_mesh_id().is_some(),
                    node.try_get_camera_id().is_some(),
                    node.try_get_light_id().is_some(),
                )
            })
            .collect();
        let materials: Vec<EuvViewport3DMaterialItem> = scene
            .get_materials()
            .iter()
            .enumerate()
            .map(
                |(idx, mat): (usize, &PrincipledMaterial3D)| EuvViewport3DMaterialItem {
                    index: idx,
                    name: mat.get_name().clone(),
                    base_color: mat.get_base_color_factor(),
                    metallic: mat.get_metallic_factor(),
                    roughness: mat.get_roughness_factor(),
                    ior: mat.get_ior(),
                    clearcoat: mat.get_clearcoat_factor(),
                    transmission: mat.get_transmission_factor(),
                    emissive_strength: mat.get_emissive_strength(),
                },
            )
            .collect();
        let collections: Vec<String> = scene
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
            .map(|entry: &CollectionEntry3D| entry.get_name().clone())
            .collect();
        let collection_states: Vec<EuvViewport3DCollectionItem> = scene
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
            .map(|entry: &CollectionEntry3D| {
                EuvViewport3DCollectionItem::new(
                    entry.get_name().clone(),
                    entry.get_visible_viewport(),
                )
            })
            .collect();
        let cameras: Vec<String> = scene
            .get_cameras()
            .iter()
            .map(|cam: &ImportedCamera3D| cam.get_name().clone())
            .collect();
        let animation_names: Vec<String> = scene
            .get_animations()
            .iter()
            .map(|clip: &ImportedAnimationClip3D| clip.get_name().clone())
            .collect();
        let mut total_vertices: usize = 0;
        let mut total_triangles: usize = 0;
        for mesh in scene.get_meshes().iter() {
            total_vertices = total_vertices.saturating_add(mesh.get_vertices().len());
            total_triangles = total_triangles.saturating_add(mesh.get_indices().len());
        }
        Self {
            scene_name: scene.get_name().clone(),
            generator: scene.get_generator().clone(),
            nodes,
            materials,
            collections,
            collection_states,
            cameras,
            animation_names,
            total_vertices,
            total_triangles,
            animation_count: scene.get_animations().len(),
        }
    }

    /// Builds a Studio inspector summary from a live `World3D` scene including collections, cameras, and Principled materials.
    ///
    /// # Arguments
    ///
    /// - `&World3D` - Live `World3D` scene instance.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated inspector summary listing scene objects, collections, cameras, and materials.
    #[must_use]
    pub fn from_world(world: &World3D) -> Self {
        let nodes: Vec<EuvViewport3DNodeItem> = world
            .get_objects()
            .iter()
            .enumerate()
            .map(|(idx, obj): (usize, &SceneObject3D)| {
                EuvViewport3DNodeItem::new(
                    idx as u32,
                    obj.get_name().clone(),
                    0,
                    world.is_object_visible(idx),
                    true,
                    false,
                    false,
                )
            })
            .collect();
        let materials: Vec<EuvViewport3DMaterialItem> =
            if world.get_principled_materials().is_empty() {
                world
                    .get_objects()
                    .iter()
                    .enumerate()
                    .map(|(idx, obj): (usize, &SceneObject3D)| {
                        let pbr: PbrMaterial = obj.get_material();
                        let albedo: Vec3 = pbr.get_base_color();
                        EuvViewport3DMaterialItem {
                            index: idx,
                            name: obj.get_name().clone(),
                            base_color: [albedo.get_x(), albedo.get_y(), albedo.get_z(), 1.0],
                            metallic: pbr.get_metallic(),
                            roughness: pbr.get_roughness(),
                            ior: 1.5,
                            clearcoat: 0.0,
                            transmission: 0.0,
                            emissive_strength: pbr.get_emissive().length(),
                        }
                    })
                    .collect()
            } else {
                world
                    .get_principled_materials()
                    .iter()
                    .enumerate()
                    .map(
                        |(idx, mat): (usize, &PrincipledMaterial3D)| EuvViewport3DMaterialItem {
                            index: idx,
                            name: mat.get_name().clone(),
                            base_color: mat.get_base_color_factor(),
                            metallic: mat.get_metallic_factor(),
                            roughness: mat.get_roughness_factor(),
                            ior: mat.get_ior(),
                            clearcoat: mat.get_clearcoat_factor(),
                            transmission: mat.get_transmission_factor(),
                            emissive_strength: mat.get_emissive_strength(),
                        },
                    )
                    .collect()
            };
        let collections: Vec<String> = world
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
            .map(|entry: &CollectionEntry3D| entry.get_name().clone())
            .collect();
        let collection_states: Vec<EuvViewport3DCollectionItem> = world
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
            .map(|entry: &CollectionEntry3D| {
                EuvViewport3DCollectionItem::new(
                    entry.get_name().clone(),
                    entry.get_visible_viewport(),
                )
            })
            .collect();
        let cameras: Vec<String> = world
            .get_scene_cameras()
            .iter()
            .map(|cam: &SceneCamera3D| cam.get_name().clone())
            .collect();
        let animation_names: Vec<String> = world
            .get_animation_mixer()
            .get_clips()
            .iter()
            .map(|clip: &ImportedAnimationClip3D| clip.get_name().clone())
            .collect();
        let animation_count: usize = animation_names.len();
        let mut total_vertices: usize = 0;
        let mut total_triangles: usize = 0;
        for chain in world.get_mesh_library().iter() {
            if let Some(lod0) = chain.get_levels().first() {
                total_vertices = total_vertices.saturating_add(lod0.get_vertices().len());
                total_triangles = total_triangles.saturating_add(lod0.get_indices().len());
            }
        }
        Self {
            scene_name: VIEWPORT3D_DEFAULT_TITLE.to_string(),
            generator: String::new(),
            nodes,
            materials,
            collections,
            collection_states,
            cameras,
            animation_names,
            total_vertices,
            total_triangles,
            animation_count,
        }
    }
}

/// Default Live-Link connection state targeting `http://127.0.0.1:9877/blender/events`.
impl Default for EuvViewport3DLiveLinkState {
    /// Returns a disconnected Live-Link state targeting port `9877`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `EuvViewport3DLiveLinkState`.
    fn default() -> Self {
        Self {
            endpoint_url: VIEWPORT3D_DEFAULT_LIVE_LINK_URL.to_string(),
            status: EuvViewport3DLiveLinkStatus::Disconnected,
            last_seq: 0,
            delta_count: 0,
            asset_count: 0,
            last_message: VIEWPORT3D_STATUS_DISCONNECTED.to_string(),
        }
    }
}

/// Constructors and fluent `#[prop(custom)]` helpers for `EuvViewport3D`.
impl EuvViewport3D {
    /// Creates an `EuvViewport3D` in clean `Game` mode (screen+keyboard controls and ONLY a single fullscreen toggle button; inspector OFF by default).
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active `euv-ui` design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `EuvViewport3D` in `Game` mode.
    #[must_use]
    pub fn new(tokens: ThemeTokens) -> Self {
        Self {
            title: VIEWPORT3D_DEFAULT_TITLE.to_string(),
            mode: EuvViewport3DMode::Game,
            camera: Signal::new(EuvViewport3DCameraState::default()),
            fullscreen: Signal::new(false),
            show_inspector: false,
            inspector_open: Signal::new(false),
            active_tab: Signal::new(EuvViewport3DInspectorTab::Scene),
            debug_view: Signal::new(EuvViewport3DDebugView::LitPbr),
            active_camera: Signal::new(None),
            animation_state: Signal::new(EuvViewport3DAnimState::default()),
            selected_node: Signal::new(None),
            picked_hit: Signal::new(None),
            selected_material: Signal::new(None),
            scene_summary: None,
            live_link: None,
            world: None,
            defer_host: None,
            upload_belt: None,
            last_pbr_stats: None,
            quality: None,
            painter: None,
            on_key_input: None,
            on_pick: None,
            on_select_node: None,
            on_camera_switch: None,
            on_collection_toggle: None,
            on_animation_change: None,
            on_debug_view_change: None,
            on_material_change: None,
            on_live_link_toggle: None,
            on_live_link_reload: None,
            tokens,
            style: None,
            parts: EuvPartStyles::default(),
        }
    }

    /// Sets the presentation mode (`Game` or `Studio`) fluently.
    ///
    /// # Arguments
    ///
    /// - `EuvViewport3DMode` - Target presentation mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn mode(mut self, mode: EuvViewport3DMode) -> Self {
        let _: &mut Self = self.set_mode(mode);
        self
    }

    /// Switches to unobstructed `Game` mode (screen+keyboard controls + ONLY a single fullscreen toggle button).
    ///
    /// # Returns
    ///
    /// - `Self` - Game-mode viewport descriptor.
    #[must_use]
    pub fn game(mut self) -> Self {
        let _: &mut Self = self
            .set_mode(EuvViewport3DMode::Game)
            .set_show_inspector(false);
        self
    }

    /// Switches to `Studio` mode enabling the optional collapsible Scene/Animation/Materials/Camera/Live-Link inspector rail.
    ///
    /// # Returns
    ///
    /// - `Self` - Studio-mode viewport descriptor.
    #[must_use]
    pub fn studio(mut self) -> Self {
        let _: &mut Self = self
            .set_mode(EuvViewport3DMode::Studio)
            .set_show_inspector(true);
        self
    }

    /// Explicitly toggles whether the optional collapsible Studio inspector rail is mounted.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to enable the Studio inspector rail, `false` to hide all inspector chrome.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn show_inspector(mut self, enabled: bool) -> Self {
        let _: &mut Self = self.set_show_inspector(enabled);
        self
    }

    /// Attaches a custom 3D canvas painter replacing the default studio grid / hardware PBR pass.
    ///
    /// # Arguments
    ///
    /// - `PainterFn` - Closure painting into `DisplayList` from `(Rect, EuvViewport3DCameraState)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn painter<PainterFn>(mut self, painter_fn: PainterFn) -> Self
    where
        PainterFn: Fn(Rect, EuvViewport3DCameraState, &mut DisplayList) + 'static,
    {
        let _: &mut Self = self.set_painter(Some(Rc::new(painter_fn)));
        self
    }

    /// Attaches a keyboard hook invoked on every key press while the 3D viewport is focused.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Keyboard callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_key_input<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(KeyCode, Modifiers) + 'static,
    {
        let _: &mut Self = self.set_on_key_input(Some(Rc::new(callback)));
        self
    }

    /// Attaches a raycast pick callback invoked whenever clicking or tapping the 3D viewport canvas.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Raycast pick callback receiving `Option<ScenePickHit3D>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_pick<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(Option<ScenePickHit3D>) + 'static,
    {
        let _: &mut Self = self.set_on_pick(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when a scene node is selected inside the Studio Scene inspector.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Node selection callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_select_node<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(u32) + 'static,
    {
        let _: &mut Self = self.set_on_select_node(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when the active scene camera changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Camera switch callback receiving `Option<usize>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_camera_switch<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(Option<usize>) + 'static,
    {
        let _: &mut Self = self.set_on_camera_switch(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when a Blender Collection's visibility is toggled.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Collection visibility callback receiving `(String, bool)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_collection_toggle<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(String, bool) + 'static,
    {
        let _: &mut Self = self.set_on_collection_toggle(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when NLA playback, timeline, LBS/DQS skinning, or Shape Key weight changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Animation state callback receiving `EuvViewport3DAnimState`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_animation_change<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(EuvViewport3DAnimState) + 'static,
    {
        let _: &mut Self = self.set_on_animation_change(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when switching the hardware PBR debug shading mode.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Debug view callback receiving `EuvViewport3DDebugView`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_debug_view_change<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(EuvViewport3DDebugView) + 'static,
    {
        let _: &mut Self = self.set_on_debug_view_change(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when a Principled BSDF material is adjusted in the Studio Materials inspector.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Material mutation callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_material_change<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, EuvViewport3DMaterialItem) + 'static,
    {
        let _: &mut Self = self.set_on_material_change(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when Live-Link connect/disconnect is toggled in the Studio Live-Link inspector.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Live-Link toggle callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_live_link_toggle<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(bool) + 'static,
    {
        let _: &mut Self = self.set_on_live_link_toggle(Some(Rc::new(callback)));
        self
    }

    /// Attaches a callback invoked when the user clicks Trigger SSE Reload in the Studio Live-Link inspector.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Live-Link reload callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated viewport descriptor.
    #[must_use]
    pub fn on_live_link_reload<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn() + 'static,
    {
        let _: &mut Self = self.set_on_live_link_reload(Some(Rc::new(callback)));
        self
    }
}

/// Component rendering implementation for [`EuvViewport3D`].
impl EuvViewport3D {
    /// Renders `EuvViewport3D` with native hardware `DirectGpuScenePass::PbrScene` (automatic CPU fallback), raycast picking, direct pointer/keyboard controls, edge-to-edge fullscreen portal, and optional Studio inspector rail.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root 3D viewport node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let camera_sig: Signal<EuvViewport3DCameraState> =
            resolve_or_alloc_signal(self.get_camera(), EuvViewport3DCameraState::default());
        let fs_sig: Signal<bool> = resolve_or_alloc_signal(self.get_fullscreen(), false);
        let inspector_enabled: bool =
            self.get_show_inspector() || self.get_mode() == EuvViewport3DMode::Studio;
        let inspector_open: Signal<bool> =
            resolve_or_alloc_signal(self.get_inspector_open(), inspector_enabled);
        let active_tab: Signal<EuvViewport3DInspectorTab> =
            resolve_or_alloc_signal(self.get_active_tab(), EuvViewport3DInspectorTab::Scene);
        let debug_view_sig: Signal<EuvViewport3DDebugView> =
            resolve_or_alloc_signal(self.get_debug_view(), EuvViewport3DDebugView::LitPbr);
        let active_camera_sig: Signal<Option<usize>> =
            resolve_or_alloc_signal(self.get_active_camera(), None);
        let anim_sig: Signal<EuvViewport3DAnimState> = resolve_or_alloc_signal(
            self.get_animation_state(),
            EuvViewport3DAnimState::default(),
        );
        let selected_node: Signal<Option<u32>> =
            resolve_or_alloc_signal(self.get_selected_node(), None);
        let picked_hit_sig: Signal<Option<ScenePickHit3D>> =
            resolve_or_alloc_signal(self.get_picked_hit(), None);
        let selected_material: Signal<Option<usize>> =
            resolve_or_alloc_signal(self.get_selected_material(), None);
        let Self {
            title,
            scene_summary,
            live_link,
            world,
            defer_host,
            upload_belt,
            last_pbr_stats,
            quality,
            painter,
            on_key_input,
            on_pick,
            on_select_node,
            on_camera_switch,
            on_collection_toggle,
            on_animation_change,
            on_debug_view_change,
            on_material_change,
            on_live_link_toggle,
            on_live_link_reload,
            style,
            parts,
            ..
        } = self;
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let content_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let overlay_ov: Option<Style> = parts.get(EuvUiPart::Overlay);
        let title_label: String = if title.trim().is_empty() {
            VIEWPORT3D_DEFAULT_TITLE.to_string()
        } else {
            title.clone()
        };
        let shared_renderer: Rc<RefCell<Option<Box<Renderer3D>>>> = Rc::new(RefCell::new(None));
        let shared_cpu_frame: Rc<RefCell<Option<ImageBuffer>>> = Rc::new(RefCell::new(None));
        let shared_belt: Rc<RefCell<GpuUploadBelt>> = upload_belt
            .clone()
            .unwrap_or_else(|| Rc::new(RefCell::new(GpuUploadBelt::default())));
        let inline_canvas: NodeId = mount_viewport3d_canvas_surface(Viewport3DCanvasSpec {
            camera: camera_sig,
            fullscreen: fs_sig,
            debug_view: debug_view_sig,
            active_camera: active_camera_sig,
            selected_node,
            picked_hit: picked_hit_sig,
            world: world.clone(),
            renderer: Rc::clone(&shared_renderer),
            last_cpu_frame: Rc::clone(&shared_cpu_frame),
            defer_host: defer_host.clone(),
            upload_belt: Rc::clone(&shared_belt),
            last_pbr_stats: last_pbr_stats.clone(),
            quality: *quality,
            painter: painter.clone(),
            on_key_input: on_key_input.clone(),
            on_pick: on_pick.clone(),
            title: title_label.clone(),
            tokens: base_tokens,
        });
        let inline_fs_btn: NodeId = mount_viewport3d_fullscreen_button(fs_sig, false, base_tokens);
        let on_expand_inspector = move |_: &Event| {
            let next: bool = !inspector_open.get_untracked();
            let _: bool = inspector_open.set_if_changed(next);
        };
        let inline_overlay_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(SPACE_SM), Some(SPACE_SM), None, None))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Layout::ZIndex(ZIndex::Layer(10))
        }
        .with_overrides(toolbar_ov);
        let base_container_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(VIEWPORT3D_DEFAULT_HEIGHT))
            Space::Gap(Length::Number(SPACE_MD))
            Flex::AlignItems(AlignItems::Stretch)
            Layout::Overflow(Overflow::Hidden)
        };
        let root_style: Style = parts.apply_root(base_container_style, *style);
        let stage_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Position(Position::Relative)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(palette.get_media_surface())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(content_ov);
        let inspector_rail_opt: Option<NodeId> = if inspector_enabled {
            Some(mount_viewport3d_inspector_rail(Viewport3DInspectorSpec {
                inspector_open,
                active_tab,
                camera: camera_sig,
                debug_view: debug_view_sig,
                active_camera: active_camera_sig,
                animation_state: anim_sig,
                selected_node,
                picked_hit: picked_hit_sig,
                selected_material,
                world: world.clone(),
                scene_summary: *scene_summary,
                live_link: *live_link,
                on_select_node: on_select_node.clone(),
                on_camera_switch: on_camera_switch.clone(),
                on_collection_toggle: on_collection_toggle.clone(),
                on_animation_change: on_animation_change.clone(),
                on_debug_view_change: on_debug_view_change.clone(),
                on_material_change: on_material_change.clone(),
                on_live_link_toggle: on_live_link_toggle.clone(),
                on_live_link_reload: on_live_link_reload.clone(),
                tokens: base_tokens,
            }))
        } else {
            None
        };
        let inspector_toggle_style = move || -> Style {
            let is_open: bool = inspector_open.get();
            let display_mode: Display = if is_open {
                Display::None
            } else {
                Display::Flex
            };
            style! {
                Layout::Display(display_mode)
                Flex::AlignItems(AlignItems::Center)
            }
        };
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(0.0))
            Space::Margin(Edges::all(0.0))
            Paint::Background(palette.get_media_surface())
            Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
            Paint::Radius(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
        }
        .with_overrides(overlay_ov);
        let mut fs_portal: NodeId = NodeId::default();
        let root: NodeId = view! {
            row {
                style: root_style
                column {
                    style: stage_style
                    { inline_canvas }
                    row {
                        style: inline_overlay_style
                        if inspector_enabled {
                            row {
                                bind_style: inspector_toggle_style
                                role: A11yRole::Group
                                a11y_label: VIEWPORT3D_A11Y_TOGGLE_INSPECTOR.to_string()
                                EuvButton {
                                    label: VIEWPORT3D_BTN_INSPECT.to_string()
                                    tokens: tokens
                                    outline()
                                    small()
                                    on_click: on_expand_inspector
                                }
                            }
                        }
                        { inline_fs_btn }
                    }
                }
                if let Some(inspector_node) = inspector_rail_opt {
                    { inspector_node }
                }
                portal {
                    node_ref: fs_portal
                    style: portal_style
                }
            }
        };
        let world_fs: Option<Rc<RefCell<World3D>>> = world.clone();
        let defer_host_fs: Option<GameEngineHost> = defer_host.clone();
        let cpu_frame_fs: Rc<RefCell<Option<ImageBuffer>>> = Rc::clone(&shared_cpu_frame);
        let belt_fs: Rc<RefCell<GpuUploadBelt>> = Rc::clone(&shared_belt);
        let stats_fs: Option<Rc<Cell<GpuPbrCullStats>>> = last_pbr_stats.clone();
        let quality_fs: Option<Signal<RenderQualityConfig>> = *quality;
        let painter_fs: Option<Viewport3DPainter> = painter.clone();
        let key_fs: Option<Viewport3DKeyCallback> = on_key_input.clone();
        let pick_fs: Option<Viewport3DPickCallback> = on_pick.clone();
        let title_fs: String = title_label;
        let ctx_fs: Context = ctx.clone();
        let build_fs_panel = move || -> NodeId {
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let safe_sig: Signal<SafeAreaInsets> = ctx_fs.get_safe_area();
            let vp_sig: Signal<Size> = ctx_fs.get_viewport_size();
            let fs_canvas: NodeId = mount_viewport3d_canvas_surface(Viewport3DCanvasSpec {
                camera: camera_sig,
                fullscreen: fs_sig,
                debug_view: debug_view_sig,
                active_camera: active_camera_sig,
                selected_node,
                picked_hit: picked_hit_sig,
                world: world_fs.clone(),
                renderer: Rc::clone(&shared_renderer),
                last_cpu_frame: Rc::clone(&cpu_frame_fs),
                defer_host: defer_host_fs.clone(),
                upload_belt: Rc::clone(&belt_fs),
                last_pbr_stats: stats_fs.clone(),
                quality: quality_fs,
                painter: painter_fs.clone(),
                on_key_input: key_fs.clone(),
                on_pick: pick_fs.clone(),
                title: title_fs.clone(),
                tokens: base_tokens,
            });
            let fs_exit_btn: NodeId = mount_viewport3d_fullscreen_button(fs_sig, true, base_tokens);
            let fs_root_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Layout::Position(Position::Relative)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(0.0))
                Space::Margin(Edges::all(0.0))
                Paint::Background(live_p.get_media_surface())
                Layout::Overflow(Overflow::Hidden)
                Interact::StopEvent(Toggle::On)
            };
            let fs_controls_style = move || -> Style {
                let (top_inset, right_inset): (f32, f32) =
                    resolve_fullscreen_corner_insets(vp_sig.get(), safe_sig.get());
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Layout::Position(Position::Absolute)
                    Space::Inset(Inset::new(Some(top_inset), Some(right_inset), None, None))
                    Flex::AlignItems(AlignItems::Center)
                    Layout::ZIndex(ZIndex::Layer(10))
                }
            };
            let mut fs_root: NodeId = NodeId::default();
            let fs_node: NodeId = view! {
                column {
                    node_ref: fs_root
                    style: fs_root_style
                    { fs_canvas }
                    row {
                        bind_style: fs_controls_style
                        { fs_exit_btn }
                    }
                }
            };
            ctx_fs.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(tree, &[fs_root]);
                },
                (),
            );
            fs_node
        };
        let on_fs_key: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && fs_sig.get_untracked()
            {
                let _: bool = fs_sig.set_if_changed(false);
            }
        }));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(fs_portal) {
                    let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                    let _: &mut EventHandlers =
                        node.get_mut_handlers().set_on_key_down(Some(on_fs_key));
                }
                mark_theme_owned(tree, &[fs_portal]);
            },
            (),
        );
        let handle: SceneHandle = ctx.get_scene().clone();
        let ctx_build: Context = ctx.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                if fs_cleanup.replace(false) {
                    exit_fullscreen();
                }
            });
            let _: Effect =
                EuvOverlayStack::bind_signal(fs_sig, VIEWPORT3D_OVERLAY_NAME, Z_INDEX_FULLSCREEN);
            let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
            let handle_vp: SceneHandle = handle.clone();
            let prev_vp: Rc<Cell<Size>> = Rc::new(Cell::new(vp_sig.get_untracked()));
            let prev_vp_enter: Rc<Cell<Size>> = Rc::clone(&prev_vp);
            let _: Effect = Effect::new(move || {
                let box_size: Size = vp_sig.get();
                if !fs_sig.get() || box_size == prev_vp.get() {
                    return;
                }
                prev_vp.set(box_size);
                let next_w: Length = Length::Number(box_size.get_width().max(1.0));
                let next_h: Length = Length::Number(box_size.get_height().max(1.0));
                handle_vp.with_write(
                    |scene_tree: &mut SceneTree| {
                        if let Some(node) = scene_tree.get_node_mut(fs_portal) {
                            let lay: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            if lay.get_width() != next_w || lay.get_height() != next_h {
                                let _: &mut LayoutStyle = lay.set_width(next_w).set_height(next_h);
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                scene_tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                Context::notify_frame_needed();
                            }
                        }
                    },
                    (),
                );
            });
            let global_fs_sig: Signal<bool> = use_fullscreen_active();
            let ctx_fs_sig: Signal<bool> = ctx_build.immersive_fullscreen_signal();
            let saw_global_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_ctx_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_global_reset: Rc<Cell<bool>> = Rc::clone(&saw_global_fs);
            let saw_ctx_reset: Rc<Cell<bool>> = Rc::clone(&saw_ctx_fs);
            let fs_acquired_sync: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
            let enter_guard_sync: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
            let _: Effect = Effect::new(move || {
                let g_active: bool = global_fs_sig.get();
                let c_active: bool = ctx_fs_sig.get();
                if enter_guard_sync.get() {
                    if g_active {
                        saw_global_fs.set(true);
                    }
                    if c_active {
                        saw_ctx_fs.set(true);
                    }
                    return;
                }
                if !fs_acquired_sync.get() {
                    saw_global_fs.set(false);
                    saw_ctx_fs.set(false);
                    return;
                }
                if g_active {
                    saw_global_fs.set(true);
                }
                if c_active {
                    saw_ctx_fs.set(true);
                }
                let external_exit: bool =
                    (saw_global_fs.get() && !g_active) || (saw_ctx_fs.get() && !c_active);
                if external_exit {
                    let _: bool = fs_sig.set_if_changed(false);
                }
            });
            Effect::new(move || {
                let is_open: bool = fs_sig.get();
                if is_open == prev_open.replace(is_open) {
                    return;
                }
                if is_open {
                    in_enter_guard.set(true);
                    saw_global_reset.set(false);
                    saw_ctx_reset.set(false);
                    prev_vp_enter.set(vp_sig.get_untracked());
                    let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                    let fs_panel: NodeId = Context::with(ctx_build.clone(), &build_fs_panel);
                    let portal_shown: bool = fs_panel != NodeId::default()
                        && handle.with_write(
                            |tree: &mut SceneTree| {
                                if tree.get_node(fs_portal).is_none()
                                    || tree.get_node(fs_panel).is_none()
                                {
                                    return false;
                                }
                                tree.cancel_subtree_transitions(fs_portal);
                                tree.replace_children(fs_portal, vec![fs_panel]);
                                if let Some(node) = tree.get_node_mut(fs_portal) {
                                    let st: &mut Style = node.get_mut_style();
                                    let _: &mut LayoutStyle = st
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Percent(100.0))
                                        .set_height(Length::Percent(100.0));
                                    let _: &mut PaintStyle = st
                                        .get_mut_paint()
                                        .set_background(Some(live_p.get_media_surface()))
                                        .set_pointer_events(PointerEvents::Auto);
                                    EuvPartStyles::reapply_paint_overrides(
                                        st.get_mut_paint(),
                                        overlay_ov,
                                    );
                                }
                                if let Some(node) = tree.get_node_mut(inline_canvas) {
                                    let _: &mut LayoutStyle = node
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(Display::None);
                                }
                                animate_fullscreen_portal_enter(tree, fs_portal);
                                let _: Vec<(EventHandler, Event)> =
                                    tree.update_focus(Some(fs_portal));
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(inline_canvas, DIRTY_LAYOUT | DIRTY_PAINT);
                                tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                Context::notify_frame_needed();
                                true
                            },
                            false,
                        );
                    let entered: bool = portal_shown
                        && (fs_acquired.get()
                            || enter_fullscreen_for_portal(&ctx_build, fs_portal));
                    if entered {
                        fs_acquired.set(true);
                    } else {
                        handle.dismiss_portal_immediate(fs_portal);
                        ctx_build.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                if let Some(node) = tree.get_node_mut(inline_canvas) {
                                    let _: &mut LayoutStyle = node
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(Display::Flex);
                                    tree.mark_dirty(inline_canvas, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                        if fs_acquired.replace(false) {
                            exit_fullscreen();
                        }
                        prev_open.set(false);
                        let _: bool = fs_sig.set_if_changed(false);
                    }
                    in_enter_guard.set(false);
                    Context::notify_frame_needed();
                } else {
                    in_enter_guard.set(false);
                    if fs_acquired.replace(false) {
                        exit_fullscreen();
                    }
                    ctx_build.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(inline_canvas) {
                                let _: &mut LayoutStyle = node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex);
                                tree.mark_dirty(inline_canvas, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                    animate_fullscreen_portal_exit(&ctx_build, fs_portal, true);
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Static associated API wrappers on `EuvViewport3DCameraState`.
impl EuvViewport3DCameraState {
    /// Projects a 3D world-space position through `view_proj` into logical viewport screen coordinates.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space point `(x, y, z)`.
    /// - `&Mat4` - Column-major view-projection matrix (`Camera3D::view_projection`).
    /// - `Rect` - Target viewport bounds in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<Point>` - Projected 2D viewport point when in front of the near clip plane.
    #[must_use]
    pub fn project_world_point(world_pos: Vec3, view_proj: &Mat4, bounds: Rect) -> Option<Point> {
        project_world_point_to_viewport(world_pos, view_proj, bounds)
    }

    /// Paints a live perspective 3D studio reference grid, RGB world axes, and orbit target marker using `ThemeTokens`.
    ///
    /// # Arguments
    ///
    /// - `EuvViewport3DCameraState` - Active interactive 3D viewport camera state.
    /// - `Rect` - Logical canvas bounds.
    /// - `&mut DisplayList` - Destination vector draw list.
    /// - `ThemeTokens` - Active design tokens providing theme-consistent surfaces and accents.
    pub fn draw_studio_grid(
        camera_state: EuvViewport3DCameraState,
        bounds: Rect,
        display_list: &mut DisplayList,
        tokens: ThemeTokens,
    ) {
        draw_viewport3d_studio_grid(camera_state, bounds, display_list, tokens)
    }

    /// Renders one `World3D` frame into `display_list`, preferring hardware GPU `DirectGpuScenePass::PbrScene` with automatic CPU `Renderer3D` fallback.
    ///
    /// # Arguments
    ///
    /// - `&Rc<RefCell<World3D>>` - Shared mutable 3D scene graph.
    /// - `&Rc<RefCell<Option<Box<Renderer3D>>>>` - Shared lazily allocated CPU fallback renderer.
    /// - `&Rc<RefCell<GpuUploadBelt>>` - Shared frame-budgeted GPU staging upload belt.
    /// - `EuvViewport3DCameraState` - Active interactive orbit/pan/zoom camera state.
    /// - `EuvViewport3DFrameOptions` - Active scene camera index, debug shading mode, selected object index, and render quality config.
    /// - `(Rect, ThemeTokens, Option<&Rc<Cell<GpuPbrCullStats>>>)` - Logical target bounds, live theme tokens, and optional stats output cell.
    /// - `&mut DisplayList` - Destination display list receiving either `DirectGpuScenePass::PbrScene` + `ExternalSurface` or CPU fallback `Image`.
    pub fn render_world_frame(
        world_rc: &Rc<RefCell<World3D>>,
        renderer_rc: &Rc<RefCell<Option<Box<Renderer3D>>>>,
        belt_rc: &Rc<RefCell<GpuUploadBelt>>,
        camera_state: EuvViewport3DCameraState,
        options: EuvViewport3DFrameOptions,
        target: (Rect, ThemeTokens, Option<&Rc<Cell<GpuPbrCullStats>>>),
        display_list: &mut DisplayList,
    ) {
        render_viewport3d_world_frame(
            world_rc,
            renderer_rc,
            belt_rc,
            camera_state,
            options,
            target,
            display_list,
        )
    }

    /// Returns the human-readable status label for a Live-Link connection state.
    ///
    /// # Arguments
    ///
    /// - `EuvViewport3DLiveLinkStatus` - Live-Link status enum value.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display label.
    #[must_use]
    pub const fn status_label(status: EuvViewport3DLiveLinkStatus) -> &'static str {
        viewport3d_status_label(status)
    }

    /// Maps a Live-Link connection status to a semantic `EuvTone` badge color.
    ///
    /// # Arguments
    ///
    /// - `EuvViewport3DLiveLinkStatus` - Live-Link status enum value.
    ///
    /// # Returns
    ///
    /// - `EuvTone` - Corresponding semantic UI tone.
    #[must_use]
    pub const fn status_tone(status: EuvViewport3DLiveLinkStatus) -> EuvTone {
        viewport3d_status_tone(status)
    }

    /// Formats live camera orbit, target, and FOV metrics for the Studio Camera inspector pane.
    ///
    /// # Arguments
    ///
    /// - `EuvViewport3DCameraState` - Active camera state snapshot.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted multi-line telemetry summary.
    #[must_use]
    pub fn format_camera_readout(camera_state: EuvViewport3DCameraState) -> String {
        format_viewport3d_camera_readout(camera_state)
    }
}
