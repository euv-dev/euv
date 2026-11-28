use super::*;

/// Construction, commit, discontinuity handling, and interpolation sampling for `DoubleBufferedSnapshot`.
impl<S> DoubleBufferedSnapshot<S>
where
    S: Clone,
{
    /// Initializes a double-buffered snapshot pair with `initial` in both `prev_state` and `curr_state`.
    ///
    /// # Arguments
    ///
    /// - `S` - Initial immutable simulation state snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized snapshot buffer.
    #[must_use]
    pub fn new(initial: S) -> Self {
        Self {
            prev_state: initial.clone(),
            curr_state: initial,
            tick: 0,
            discontinuity_tick: 0,
            has_prev: false,
        }
    }

    /// Commits a continuous fixed-step snapshot, promoting the prior `curr_state` into `prev_state`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `S` - New immutable simulation state snapshot.
    pub fn commit(&mut self, next: S) {
        let mut incoming: S = next;
        swap(self.get_mut_curr_state(), &mut incoming);
        self.set_prev_state(incoming);
        let next_tick: u64 = self.get_tick().wrapping_add(1);
        self.set_tick(next_tick);
        self.set_has_prev(true);
    }

    /// Commits a discontinuous snapshot (teleport, scene reset, or hard camera cut), preventing interpolation across the boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `S` - New immutable simulation state snapshot.
    pub fn commit_discontinuous(&mut self, next: S) {
        let next_tick: u64 = self.get_tick().wrapping_add(1);
        self.set_prev_state(next.clone());
        self.set_curr_state(next);
        self.set_tick(next_tick);
        self.set_discontinuity_tick(next_tick);
        self.set_has_prev(false);
    }

    /// Samples the render-time state at normalized `alpha` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot buffer reference.
    /// - `f32` - Normalized interpolation factor between previous and current fixed steps.
    ///
    /// # Returns
    ///
    /// - `S` - Interpolated snapshot or exact `curr_state` on discontinuities.
    #[must_use]
    pub fn sample(&self, alpha: f32) -> S
    where
        S: InterpolatableState,
    {
        let clamped: f32 = if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            1.0
        };
        if !self.get_has_prev()
            || self.get_discontinuity_tick() == self.get_tick()
            || clamped >= 1.0
        {
            return self.get_curr_state().clone();
        }
        if clamped <= 0.0 {
            return self.get_prev_state().clone();
        }
        self.get_prev_state()
            .interpolate(self.get_curr_state(), clamped)
    }
}

/// Snapshot builders and event helpers for `World2DSnapshot`.
impl World2DSnapshot {
    /// Captures an immutable `World2DSnapshot` from `world` and `camera`.
    ///
    /// # Arguments
    ///
    /// - `&GameWorld` - Authoritative 2D ECS world.
    /// - `Camera2D` - Active 2D camera state.
    /// - `bool` - Whether a hard camera cut occurred on this tick.
    /// - `Vec<DiscreteGameEvent>` - Discrete un-interpolated gameplay events emitted on this tick.
    ///
    /// # Returns
    ///
    /// - `Self` - Captured immutable 2D world snapshot.
    #[must_use]
    pub fn capture(
        world: &GameWorld,
        camera: Camera2D,
        camera_cut: bool,
        discrete_events: Vec<DiscreteGameEvent>,
    ) -> Self {
        let records: &[EntityRecord] = world.get_entities().as_slice();
        let mut entities: Vec<EntityPose2D> = Vec::with_capacity(records.len());
        for ent in records.iter() {
            entities.push(EntityPose2D::new(
                ent.get_id(),
                ent.get_transform(),
                ent.get_teleport_epoch(),
                ent.get_spawn_tick(),
                ent.get_alive(),
            ));
        }
        Self {
            tick: world.get_tick(),
            camera,
            camera_cut,
            entities,
            discrete_events,
        }
    }
}

/// Discontinuity-safe render-time interpolation for `World2DSnapshot`.
impl InterpolatableState for World2DSnapshot {
    /// Interpolates camera and continuous entity poses while snapping spawns, despawns, teleports, camera cuts, and discrete events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous fixed-step 2D snapshot.
    /// - `&Self` - Current fixed-step 2D snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Render-time interpolated 2D world snapshot.
    fn interpolate(&self, next: &Self, alpha: f32) -> Self {
        let k: f32 = alpha.clamp(0.0, 1.0);
        let camera: Camera2D = if next.get_camera_cut() {
            next.get_camera()
        } else {
            self.get_camera().lerp(next.get_camera(), k)
        };
        let prev_entities: &[EntityPose2D] = self.get_entities().as_slice();
        let next_entities: &[EntityPose2D] = next.get_entities().as_slice();
        let mut out_entities: Vec<EntityPose2D> = Vec::with_capacity(next_entities.len());
        for (idx, curr) in next_entities.iter().copied().enumerate() {
            let mut blended: EntityPose2D = curr;
            if curr.get_alive()
                && let Some(prev) = prev_entities.get(idx).copied()
            {
                let same_entity: bool = prev.get_alive() && prev.get_id() == curr.get_id();
                let no_teleport: bool = prev.get_teleport_epoch() == curr.get_teleport_epoch();
                let not_fresh_spawn: bool = curr.get_spawn_tick() <= self.get_tick();
                if same_entity && no_teleport && not_fresh_spawn {
                    let interp_tr: EntityTransform =
                        prev.get_transform().lerp(curr.get_transform(), k);
                    blended.set_transform(interp_tr);
                }
            }
            out_entities.push(blended);
        }
        Self {
            tick: next.get_tick(),
            camera,
            camera_cut: next.get_camera_cut(),
            entities: out_entities,
            discrete_events: next.get_discrete_events().clone(),
        }
    }
}

/// Discontinuity-safe skeletal joint interpolation for `SkeletonPoseSnapshot`.
impl InterpolatableState for SkeletonPoseSnapshot {
    /// Interpolates joint transforms between `self` and `next` unless `next.cut` is set or joint counts differ.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous skeletal pose snapshot.
    /// - `&Self` - Current skeletal pose snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated skeletal pose snapshot.
    fn interpolate(&self, next: &Self, alpha: f32) -> Self {
        let prev_joints: &[Transform3D] = self.get_joint_transforms().as_slice();
        let next_joints: &[Transform3D] = next.get_joint_transforms().as_slice();
        if next.get_cut() || prev_joints.len() != next_joints.len() {
            return next.clone();
        }
        let k: f32 = alpha.clamp(0.0, 1.0);
        let mut out: Vec<Transform3D> = Vec::with_capacity(next_joints.len());
        for (a, b) in prev_joints.iter().copied().zip(next_joints.iter().copied()) {
            out.push(a.lerp_shortest_angle(b, k));
        }
        Self {
            joint_transforms: out,
            cut: false,
        }
    }
}

/// Snapshot builders for `World3DSnapshot`.
impl World3DSnapshot {
    /// Captures an immutable `World3DSnapshot` from `world` with optional skeletal poses and discrete events.
    ///
    /// # Arguments
    ///
    /// - `&World3D` - Authoritative 3D world state.
    /// - `u64` - Fixed simulation tick number.
    /// - `bool` - Whether an instant camera cut occurred on this tick.
    /// - `Vec<SkeletonPoseSnapshot>` - Skeletal pose snapshots sampled on this tick.
    /// - `Vec<DiscreteGameEvent>` - Un-interpolated discrete events emitted on this tick.
    ///
    /// # Returns
    ///
    /// - `Self` - Captured immutable 3D world snapshot.
    #[must_use]
    pub fn capture(
        world: &World3D,
        tick: u64,
        camera_cut: bool,
        skeletons: Vec<SkeletonPoseSnapshot>,
        discrete_events: Vec<DiscreteGameEvent>,
    ) -> Self {
        let objs: &[SceneObject3D] = world.get_objects().as_slice();
        let mut poses: Vec<ObjectPose3D> = Vec::with_capacity(objs.len());
        for (idx, obj) in objs.iter().enumerate() {
            poses.push(ObjectPose3D::new(
                idx,
                obj.get_transform(),
                obj.get_teleport_epoch(),
                true,
            ));
        }
        Self {
            tick,
            camera: world.get_camera(),
            camera_cut,
            objects: poses,
            skeletons,
            discrete_events,
        }
    }
}

/// Discontinuity-safe render-time interpolation for `World3DSnapshot`.
impl InterpolatableState for World3DSnapshot {
    /// Interpolates 3D camera, continuous object transforms, and skeletal poses while snapping cuts, teleports, and discrete events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous fixed-step 3D snapshot.
    /// - `&Self` - Current fixed-step 3D snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Render-time interpolated 3D world snapshot.
    fn interpolate(&self, next: &Self, alpha: f32) -> Self {
        let k: f32 = alpha.clamp(0.0, 1.0);
        let camera: Camera3D = if next.get_camera_cut() {
            next.get_camera()
        } else {
            self.get_camera().lerp(next.get_camera(), k)
        };
        let prev_objs: &[ObjectPose3D] = self.get_objects().as_slice();
        let next_objs: &[ObjectPose3D] = next.get_objects().as_slice();
        let mut out_objs: Vec<ObjectPose3D> = Vec::with_capacity(next_objs.len());
        for (idx, curr) in next_objs.iter().copied().enumerate() {
            let mut blended: ObjectPose3D = curr;
            if curr.get_visible()
                && let Some(prev) = prev_objs.get(idx).copied()
            {
                let continuous: bool = prev.get_visible()
                    && prev.get_object_index() == curr.get_object_index()
                    && prev.get_teleport_epoch() == curr.get_teleport_epoch();
                if continuous {
                    blended.set_transform(
                        prev.get_transform()
                            .lerp_shortest_angle(curr.get_transform(), k),
                    );
                }
            }
            out_objs.push(blended);
        }
        let prev_skels: &[SkeletonPoseSnapshot] = self.get_skeletons().as_slice();
        let next_skels: &[SkeletonPoseSnapshot] = next.get_skeletons().as_slice();
        let mut out_skels: Vec<SkeletonPoseSnapshot> = Vec::with_capacity(next_skels.len());
        for (idx, curr_sk) in next_skels.iter().enumerate() {
            if let Some(prev_sk) = prev_skels.get(idx) {
                out_skels.push(prev_sk.interpolate(curr_sk, k));
            } else {
                out_skels.push(curr_sk.clone());
            }
        }
        Self {
            tick: next.get_tick(),
            camera,
            camera_cut: next.get_camera_cut(),
            objects: out_objs,
            skeletons: out_skels,
            discrete_events: next.get_discrete_events().clone(),
        }
    }
}
