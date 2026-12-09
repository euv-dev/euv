use super::*;

/// Cycle evaluation helpers for `TrafficLightPhase3D`.
impl TrafficLightPhase3D {
    /// Evaluates the active signal phase for elapsed simulation time `time_secs` and intersection `offset_secs`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous simulation time in seconds.
    /// - `f32` - Per-intersection cycle phase offset in seconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Active `Green`, `Amber`, or `Red` phase.
    #[must_use]
    pub fn from_cycle_time(time_secs: f32, offset_secs: f32) -> Self {
        let wrapped: f32 = (time_secs + offset_secs).rem_euclid(TRAFFIC_CYCLE_TOTAL_SECS);
        if wrapped < TRAFFIC_PHASE_GREEN_SECS {
            Self::Green
        } else if wrapped < TRAFFIC_PHASE_GREEN_SECS + TRAFFIC_PHASE_AMBER_SECS {
            Self::Amber
        } else {
            Self::Red
        }
    }
}

/// Default empty state construction for `CityEcosystemState3D`.
impl Default for CityEcosystemState3D {
    /// Returns an unpopulated `CityEcosystemState3D` with a deterministic `BoidsFlockSolver`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty ecosystem state ready for `populate_city_ecosystem_and_furniture`.
    fn default() -> Self {
        let boids_cfg: BoidsConfig = BoidsConfig {
            perception_radius: 26.0,
            separation_radius: 7.5,
            separation_weight: 2.35,
            alignment_weight: 1.25,
            cohesion_weight: 1.05,
            obstacle_weight: 4.5,
            wander_weight: 0.45,
            goal_weight: 1.35,
        };
        Self {
            populated: false,
            traffic_signals: Vec::new(),
            clouds: Vec::new(),
            bird_flock: BoidsFlockSolver::new(boids_cfg, CITY_ECO_BOIDS_SEED),
            birds: Vec::new(),
            wind_sway_props: Vec::new(),
            interactive_props: Vec::new(),
            tree_canopy_anchors: Vec::new(),
            river_water_objects: Vec::new(),
            summary: CityEcosystemSummary3D::default(),
        }
    }
}

/// Physical material parameters for `InteractivePropKind3D`.
impl InteractivePropKind3D {
    /// Returns authentic rigid-body `(mass_kg, restitution, friction, shear_speed_mps)` parameters for this prop category.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32, f32)` - `(mass_kg, restitution, friction, shear_speed_mps)`.
    #[must_use]
    pub(crate) fn physical_params(self) -> (f32, f32, f32, f32) {
        match self {
            Self::TrashBin => (18.0, 0.28, 0.62, 0.8),
            Self::RoadSign => (24.0, 0.22, 0.58, 1.4),
            Self::Bollard => (46.0, 0.20, 0.66, 2.2),
            Self::ParkBench => (68.0, 0.18, 0.72, 1.6),
            Self::FireHydrant => (84.0, 0.20, 0.68, 2.2),
            Self::StreetLamp => (135.0, 0.16, 0.66, 2.4),
            Self::Flowerbed | Self::FoliageClump => (12.0, 0.10, 0.80, 0.5),
        }
    }

    /// Returns the vertical center-of-mass height fraction within `[local_min.y, local_max.y]` for this prop category.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized COM height fraction in `(0.0, 1.0)`.
    #[must_use]
    pub(crate) fn com_height_fraction(self) -> f32 {
        match self {
            Self::StreetLamp => 0.44,
            Self::FireHydrant => 0.40,
            Self::Bollard => 0.45,
            Self::ParkBench => 0.42,
            Self::RoadSign => 0.52,
            Self::TrashBin | Self::Flowerbed | Self::FoliageClump => 0.46,
        }
    }
}

/// Construction and classification helpers for `InteractiveProp3D`.
impl InteractiveProp3D {
    /// Creates an upright, undisturbed interactive city prop anchored at `transform` with exact local bounds and rigid-body inertia.
    ///
    /// # Arguments
    ///
    /// - `usize` - Primary scene object index.
    /// - `InteractivePropKind3D` - Knockable or crushable behavior category.
    /// - `Transform3D` - Initial anchored world transform.
    /// - `AxisAlignedBox3D` - Exact local-space mesh bounding box.
    /// - `f32` - Horizontal collision trigger radius in meters.
    /// - `f32` - Vertical center offset when resting on the ground.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized interactive prop ready for live 3D rigid-body physics simulation.
    #[must_use]
    pub(crate) fn new_upright(
        object_index: usize,
        prop_kind: InteractivePropKind3D,
        transform: Transform3D,
        local_bounds: AxisAlignedBox3D,
        hit_radius: f32,
        rest_height_offset: f32,
    ) -> Self {
        let base_position: Vec3 = transform.get_position();
        let base_yaw_rad: f32 = transform.get_yaw_rad();
        let base_scale: Vec3 = transform.get_scale();
        let lmin: Vec3 = local_bounds.get_min();
        let lmax: Vec3 = local_bounds.get_max();
        let com_frac: f32 = prop_kind.com_height_fraction();
        let com_local: Vec3 = Vec3::new(
            (lmin.get_x() + lmax.get_x()) * 0.5,
            lmin.get_y() + (lmax.get_y() - lmin.get_y()) * com_frac,
            (lmin.get_z() + lmax.get_z()) * 0.5,
        );
        let com_offset_scaled: Vec3 = Vec3::new(
            com_local.get_x() * base_scale.get_x(),
            com_local.get_y() * base_scale.get_y(),
            com_local.get_z() * base_scale.get_z(),
        );
        let width_m: f32 = ((lmax.get_x() - lmin.get_x()) * base_scale.get_x())
            .abs()
            .max(0.22);
        let height_m: f32 = ((lmax.get_y() - lmin.get_y()) * base_scale.get_y())
            .abs()
            .max(0.24);
        let depth_m: f32 = ((lmax.get_z() - lmin.get_z()) * base_scale.get_z())
            .abs()
            .max(0.22);
        let (mass_kg, _, _, _): (f32, f32, f32, f32) = prop_kind.physical_params();
        let ix: f32 = (mass_kg * (height_m * height_m + depth_m * depth_m) / 12.0).max(0.8);
        let iy: f32 = (mass_kg * (width_m * width_m + depth_m * depth_m) / 12.0).max(0.6);
        let iz: f32 = (mass_kg * (width_m * width_m + height_m * height_m) / 12.0).max(0.8);
        Self {
            object_index,
            attached_obj_index: None,
            attached_light_index: None,
            attached_local_offset: Vec3::zero(),
            attached_base_scale: Vec3::splat(1.0),
            prop_kind,
            base_position,
            position: base_position,
            base_yaw_rad,
            base_scale,
            rotation: transform.get_rotation().normalize(),
            velocity: Vec3::zero(),
            angular_velocity: Vec3::zero(),
            hit_radius,
            rest_height_offset,
            knocked: false,
            settled: false,
            geyser_timer_secs: 0.0,
            crush_amount: 0.0,
            crush_dir_east: 0.0,
            crush_dir_north: -1.0,
            burst_cooldown_secs: 0.0,
            local_bounds,
            attached_local_bounds: AxisAlignedBox3D::new(
                Vec3::new(-0.5, 0.0, -0.5),
                Vec3::new(0.5, 1.0, 0.5),
            ),
            com_offset_scaled,
            mass_kg,
            inv_inertia_local: Vec3::new(1.0 / ix, 1.0 / iy, 1.0 / iz),
            sleep_timer_secs: 0.0,
        }
    }

    /// Returns the current world-space center-of-mass position of this rigid prop.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Center-of-mass position in world space.
    #[must_use]
    pub(crate) fn com_world(&self) -> Vec3 {
        self.get_position().add(
            self.get_rotation()
                .rotate_vec3(self.get_com_offset_scaled()),
        )
    }

    /// Updates `position` (mesh base pivot) and normalized `rotation` from a world-space center-of-mass pose.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable interactive prop.
    /// - `Vec3` - New world-space center-of-mass position.
    /// - `Quat` - New world-space orientation quaternion.
    pub(crate) fn set_from_com(&mut self, com_world: Vec3, rotation: Quat) {
        let unit_rot: Quat = rotation.normalize();
        let base_pos: Vec3 = com_world.sub(unit_rot.rotate_vec3(self.get_com_offset_scaled()));
        self.set_position(base_pos);
        self.set_rotation(unit_rot);
    }

    /// Computes this prop's current world-space `OrientedBox3D`.
    ///
    /// # Returns
    ///
    /// - `OrientedBox3D` - Exact world-space oriented bounding box of the primary mesh.
    #[must_use]
    pub(crate) fn world_obb(&self) -> OrientedBox3D {
        Transform3D::from_trs(
            self.get_position(),
            self.get_rotation(),
            self.get_base_scale(),
        )
        .to_oriented_box(self.get_local_bounds())
    }

    /// Computes the world-space `OrientedBox3D` of any attached child object (e.g. boulevard `lamp_head_*`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Interactive prop reference.
    ///
    /// # Returns
    ///
    /// - `Option<OrientedBox3D>` - Oriented bounding box of the attached child mesh when present.
    #[must_use]
    pub(crate) fn attached_world_obb(&self) -> Option<OrientedBox3D> {
        let _: usize = self.try_get_attached_obj_index()?;
        let rot: Quat = self.get_rotation();
        let att_pos: Vec3 = self
            .get_position()
            .add(rot.rotate_vec3(self.get_attached_local_offset()));
        let att_tr: Transform3D =
            Transform3D::from_trs(att_pos, rot, self.get_attached_base_scale());
        Some(att_tr.to_oriented_box(self.get_attached_local_bounds()))
    }

    /// Applies the world-space inverse inertia tensor `R * I_local^-1 * R^T` to a world-space torque/angular-impulse vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Interactive prop reference.
    /// - `Vec3` - World-space angular impulse or torque vector.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Resulting world-space angular velocity change.
    #[must_use]
    pub(crate) fn apply_world_inv_inertia(&self, vec_world: Vec3) -> Vec3 {
        let rot: Quat = self.get_rotation();
        let local_v: Vec3 = rot.conjugate().rotate_vec3(vec_world);
        let inv_i: Vec3 = self.get_inv_inertia_local();
        let scaled_local: Vec3 = Vec3::new(
            local_v.get_x() * inv_i.get_x(),
            local_v.get_y() * inv_i.get_y(),
            local_v.get_z() * inv_i.get_z(),
        );
        rot.rotate_vec3(scaled_local)
    }

    /// Returns `true` when this prop is crushable vegetation rather than a rigid knockable object.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for flowerbeds, shrubs, reeds, and grass clumps.
    #[must_use]
    pub fn is_crushable_flora(&self) -> bool {
        matches!(
            self.get_prop_kind(),
            InteractivePropKind3D::Flowerbed | InteractivePropKind3D::FoliageClump
        )
    }
}

/// Spatial clearance and collision-free placement queries for `CityOccupancyTracker3D`.
impl CityOccupancyTracker3D {
    /// Seeds a `CityOccupancyTracker3D` from all existing static solid objects in `world`.
    ///
    /// # Arguments
    ///
    /// - `&World3D` - Existing city world whose static solid AABBs are reserved.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated occupancy tracker enforcing zero static overlap.
    #[must_use]
    pub(crate) fn from_world(world: &World3D) -> Self {
        let mut occupied_boxes: Vec<AxisAlignedBox3D> =
            Vec::with_capacity(world.get_objects().len() + 384);
        for obj in world.get_objects().iter() {
            if obj.get_solid_collider() && !obj.get_is_dynamic() {
                occupied_boxes.push(obj.get_world_bounds());
            }
        }
        let ground_bounds: (f32, f32, f32, f32) = world.ground_play_bounds().unwrap_or((
            CITY_GROUND_X_MIN,
            CITY_GROUND_X_MAX,
            CITY_GROUND_Z_MIN,
            CITY_GROUND_Z_MAX,
        ));
        Self {
            occupied_boxes,
            ground_bounds,
        }
    }

    /// Returns `true` when `candidate` fits cleanly inside world ground limits and does not overlap any reserved static AABB within `margin`.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate world-space bounding box.
    /// - `f32` - Safety separation clearance margin in meters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when placement is collision-free and strictly in bounds.
    #[must_use]
    pub(crate) fn can_place_static(&self, candidate: AxisAlignedBox3D, margin: f32) -> bool {
        let (min_x, max_x, min_z, max_z): (f32, f32, f32, f32) = self.get_ground_bounds();
        let cmin: Vec3 = candidate.get_min();
        let cmax: Vec3 = candidate.get_max();
        if cmin.get_x() < min_x + 0.8
            || cmax.get_x() > max_x - 0.8
            || cmin.get_z() < min_z + 0.8
            || cmax.get_z() > max_z - 0.8
        {
            return false;
        }
        let pad: f32 = margin.max(0.02);
        for existing in self.get_occupied_boxes().iter() {
            let emin: Vec3 = existing.get_min();
            let emax: Vec3 = existing.get_max();
            let ox: f32 = cmax.get_x().min(emax.get_x()) - cmin.get_x().max(emin.get_x());
            let oy: f32 = cmax.get_y().min(emax.get_y()) - cmin.get_y().max(emin.get_y());
            let oz: f32 = cmax.get_z().min(emax.get_z()) - cmin.get_z().max(emin.get_z());
            if ox > -pad && oy > -pad && oz > -pad {
                return false;
            }
        }
        true
    }

    /// Records `bounds` as an occupied static volume so subsequent placements stay strictly disjoint.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Newly placed static object's world-space AABB.
    pub(crate) fn reserve_static(&mut self, bounds: AxisAlignedBox3D) {
        self.get_mut_occupied_boxes().push(bounds);
    }
}

/// Exact barycentric surface-height evaluation matching `build_carved_city_ground_mesh`.
impl CityGroundSurfaceGrid3D {
    /// Builds the process-wide cached ground surface grid for the open-world city bounds.
    ///
    /// # Returns
    ///
    /// - `Self` - Precomputed vertex coordinate axes and elevations matching the rendered ground mesh.
    #[must_use]
    pub(crate) fn build_default() -> Self {
        let (east_samples, north_samples): (Vec<f32>, Vec<f32>) = city_ground_grid_axes(
            (CITY_GROUND_X_MIN, CITY_GROUND_X_MAX),
            (CITY_GROUND_Z_MIN, CITY_GROUND_Z_MAX),
        );
        let col_count: usize = east_samples.len();
        let row_count: usize = north_samples.len();
        let mut elevations: Vec<f32> = Vec::with_capacity(col_count * row_count);
        for &world_north in north_samples.iter() {
            for &world_east in east_samples.iter() {
                elevations.push(
                    river_bed_height(world_east, world_north)
                        + mountain_terrain_height(world_east, world_north),
                );
            }
        }
        Self {
            east_samples,
            north_samples,
            elevations,
        }
    }

    /// Evaluates the exact barycentric triangle elevation of the rendered `city_ground` mesh at `(world_east, world_north)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cached terrain surface grid.
    /// - `f32` - World-space East (X) coordinate in meters.
    /// - `f32` - World-space North (Z) coordinate in meters.
    ///
    /// # Returns
    ///
    /// - `f32` - Exact rendered terrain triangle height in meters.
    #[must_use]
    pub(crate) fn sample_surface_height(&self, world_east: f32, world_north: f32) -> f32 {
        let xs: &[f32] = self.get_east_samples().as_slice();
        let zs: &[f32] = self.get_north_samples().as_slice();
        let elevs: &[f32] = self.get_elevations().as_slice();
        let cols: usize = xs.len();
        let rows: usize = zs.len();
        if cols < 2 || rows < 2 {
            return river_bed_height(world_east, world_north)
                + mountain_terrain_height(world_east, world_north);
        }
        let x_clamped: f32 = world_east.clamp(xs[0], xs[cols - 1]);
        let z_clamped: f32 = world_north.clamp(zs[0], zs[rows - 1]);
        let col_hi: usize = xs
            .partition_point(|&coord: &f32| coord < x_clamped)
            .clamp(1, cols - 1);
        let row_hi: usize = zs
            .partition_point(|&coord: &f32| coord < z_clamped)
            .clamp(1, rows - 1);
        let col_lo: usize = col_hi - 1;
        let row_lo: usize = row_hi - 1;
        let x0: f32 = xs[col_lo];
        let x1: f32 = xs[col_hi];
        let z0: f32 = zs[row_lo];
        let z1: f32 = zs[row_hi];
        let u_frac: f32 = ((x_clamped - x0) / (x1 - x0).max(1.0e-5)).clamp(0.0, 1.0);
        let v_frac: f32 = ((z_clamped - z0) / (z1 - z0).max(1.0e-5)).clamp(0.0, 1.0);
        let idx_bl: usize = row_lo * cols + col_lo;
        let idx_br: usize = idx_bl + 1;
        let idx_tl: usize = row_hi * cols + col_lo;
        let idx_tr: usize = idx_tl + 1;
        let h_bl: f32 = elevs[idx_bl];
        let h_br: f32 = elevs[idx_br];
        let h_tl: f32 = elevs[idx_tl];
        let h_tr: f32 = elevs[idx_tr];
        if u_frac + v_frac <= 1.0 {
            h_bl + u_frac * (h_br - h_bl) + v_frac * (h_tl - h_bl)
        } else {
            h_tr + (1.0 - u_frac) * (h_tl - h_tr) + (1.0 - v_frac) * (h_br - h_tr)
        }
    }
}
