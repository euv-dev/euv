use super::*;

/// Construction, zero-allocation in-place capture, discontinuity handling, and interpolation sampling for `DoubleBufferedSnapshot`.
impl<TextValue> DoubleBufferedSnapshot<TextValue>
where
    TextValue: Clone,
{
    /// Initializes a three-slot double-buffered snapshot store with `initial` across all persistent slots.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Initial simulation state snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized three-slot snapshot buffer.
    #[must_use]
    pub fn new(initial: TextValue) -> Self {
        Self {
            prev_state: initial.clone(),
            interp_scratch: initial.clone(),
            curr_state: initial,
            tick: 0,
            discontinuity_tick: 0,
            has_prev: false,
            cached_tick: 0,
            cached_alpha_bits: 0,
            cached_valid: false,
        }
    }

    /// Commits a continuous fixed-step snapshot, promoting the prior `curr_state` into `prev_state`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `TextValue` - New immutable simulation state snapshot.
    pub fn commit(&mut self, next: TextValue) {
        let mut incoming: TextValue = next;
        swap(self.get_mut_curr_state(), &mut incoming);
        self.set_prev_state(incoming);
        let next_tick: u64 = self.get_tick().wrapping_add(1);
        self.set_tick(next_tick);
        self.set_has_prev(true);
        let Self { cached_valid, .. } = self;
        *cached_valid = false;
    }

    /// Rotates `curr_state` into `prev_state` and populates the recycled `curr_state` slot in place via `capture_fn` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `CallbackFn` - Closure overwriting the recycled `&mut S` slot in place.
    pub fn capture_into<CallbackFn>(&mut self, capture_fn: CallbackFn)
    where
        CallbackFn: FnOnce(&mut TextValue),
    {
        let Self {
            prev_state,
            curr_state,
            cached_valid,
            ..
        } = self;
        swap(prev_state, curr_state);
        capture_fn(curr_state);
        *cached_valid = false;
        let next_tick: u64 = self.get_tick().wrapping_add(1);
        self.set_tick(next_tick);
        self.set_has_prev(true);
    }

    /// Captures a discontinuous snapshot in place via `capture_fn`, preventing interpolation across the boundary without reallocating backing vectors.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `CallbackFn` - Closure overwriting `curr_state` in place.
    pub fn capture_discontinuous_into<CallbackFn>(&mut self, capture_fn: CallbackFn)
    where
        CallbackFn: FnOnce(&mut TextValue),
    {
        let Self {
            curr_state,
            cached_valid,
            ..
        } = self;
        capture_fn(curr_state);
        *cached_valid = false;
        let next_tick: u64 = self.get_tick().wrapping_add(1);
        self.set_tick(next_tick);
        self.set_discontinuity_tick(next_tick);
        self.set_has_prev(false);
    }

    /// Commits a discontinuous snapshot (teleport, scene reset, or hard camera cut), preventing interpolation across the boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `TextValue` - New immutable simulation state snapshot.
    pub fn commit_discontinuous(&mut self, next: TextValue) {
        let next_tick: u64 = self.get_tick().wrapping_add(1);
        self.set_prev_state(next.clone());
        self.set_curr_state(next);
        self.set_tick(next_tick);
        self.set_discontinuity_tick(next_tick);
        self.set_has_prev(false);
        let Self { cached_valid, .. } = self;
        *cached_valid = false;
    }

    /// Samples the render-time state at normalized `alpha` in `[0.0, 1.0]` directly into pre-allocated `out` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot buffer reference.
    /// - `f32` - Normalized interpolation factor between previous and current fixed steps.
    /// - `&mut TextValue` - Persistent destination snapshot overwritten in place.
    pub fn sample_into(&self, alpha: f32, out: &mut TextValue)
    where
        TextValue: InterpolatableState,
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
            out.copy_from_snapshot(self.get_curr_state());
            return;
        }
        if clamped <= 0.0 {
            out.copy_from_snapshot(self.get_prev_state());
            return;
        }
        self.get_prev_state()
            .interpolate_into(self.get_curr_state(), clamped, out);
    }

    /// Samples the render-time state at `alpha` into the internal third persistent `interp_scratch` slot and borrows it with zero allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable snapshot buffer.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `&TextValue` - Borrowed interpolated snapshot stored in the persistent scratch slot.
    #[must_use]
    pub fn sample_cached(&mut self, alpha: f32) -> &TextValue
    where
        TextValue: InterpolatableState,
    {
        let clamped: f32 = if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let cur_tick: u64 = self.get_tick();
        let no_interp: bool = !self.get_has_prev() || self.get_discontinuity_tick() == cur_tick;
        let use_curr: bool = no_interp || clamped >= 1.0;
        let effective_alpha_bits: u32 = if use_curr {
            1.0_f32.to_bits()
        } else if clamped <= 0.0 {
            0.0_f32.to_bits()
        } else {
            clamped.to_bits()
        };
        let Self {
            prev_state,
            curr_state,
            interp_scratch,
            cached_tick,
            cached_alpha_bits,
            cached_valid,
            ..
        } = self;
        if *cached_valid && *cached_tick == cur_tick && *cached_alpha_bits == effective_alpha_bits {
            return interp_scratch;
        }
        if use_curr {
            interp_scratch.copy_from_snapshot(curr_state);
        } else if clamped <= 0.0 {
            interp_scratch.copy_from_snapshot(prev_state);
        } else {
            prev_state.interpolate_into(curr_state, clamped, interp_scratch);
        }
        *cached_tick = cur_tick;
        *cached_alpha_bits = effective_alpha_bits;
        *cached_valid = true;
        interp_scratch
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
    /// - `TextValue` - Interpolated snapshot or exact `curr_state` on discontinuities.
    #[must_use]
    pub fn sample(&self, alpha: f32) -> TextValue
    where
        TextValue: InterpolatableState,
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

/// Snapshot builders and zero-allocation in-place capture helpers for `World2DSnapshot`.
impl World2DSnapshot {
    /// Captures `world` and `camera` into `self` reusing existing `entities` and `discrete_events` capacities with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination 2D snapshot.
    /// - `&GameWorld` - Authoritative 2D ECS world.
    /// - `Camera2D` - Active 2D camera state.
    /// - `bool` - Whether a hard camera cut occurred on this tick.
    /// - `&[DiscreteGameEvent]` - Discrete un-interpolated gameplay events emitted on this tick.
    pub fn capture_into(
        &mut self,
        world: &GameWorld,
        camera: Camera2D,
        camera_cut: bool,
        discrete_events: &[DiscreteGameEvent],
    ) {
        self.set_tick(world.get_tick());
        self.set_camera(camera);
        self.set_camera_cut(camera_cut);
        let entities: &mut Vec<EntityPose2D> = self.get_mut_entities();
        entities.clear();
        let records: &[EntityRecord] = world.get_entities().as_slice();
        if entities.capacity() < records.len() {
            entities.reserve(records.len() - entities.capacity());
        }
        for ent in records.iter() {
            entities.push(EntityPose2D::new(
                ent.get_id(),
                ent.get_transform(),
                ent.get_teleport_epoch(),
                ent.get_spawn_tick(),
                ent.get_alive(),
            ));
        }
        let events_buf: &mut Vec<DiscreteGameEvent> = self.get_mut_discrete_events();
        events_buf.clear();
        events_buf.extend_from_slice(discrete_events);
    }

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
        let mut snap: Self = Self::default();
        snap.capture_into(world, camera, camera_cut, &[]);
        snap.set_discrete_events(discrete_events);
        snap
    }
}

/// Discontinuity-safe render-time interpolation for `World2DSnapshot`.
impl InterpolatableState for World2DSnapshot {
    /// Copies `src` into `self` reusing backing vector allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination snapshot.
    /// - `&Self` - Source snapshot.
    fn copy_from_snapshot(&mut self, src: &Self) {
        self.set_tick(src.get_tick());
        self.set_camera(src.get_camera());
        self.set_camera_cut(src.get_camera_cut());
        let ents: &mut Vec<EntityPose2D> = self.get_mut_entities();
        ents.clear();
        ents.extend_from_slice(src.get_entities().as_slice());
        let evs: &mut Vec<DiscreteGameEvent> = self.get_mut_discrete_events();
        evs.clear();
        evs.extend_from_slice(src.get_discrete_events().as_slice());
    }

    /// Interpolates camera and continuous entity poses into `out` with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous fixed-step 2D snapshot.
    /// - `&Self` - Current fixed-step 2D snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    /// - `&mut Self` - Pre-allocated destination 2D snapshot overwritten in place.
    fn interpolate_into(&self, next: &Self, alpha: f32, out: &mut Self) {
        let entry_index: f32 = alpha.clamp(0.0, 1.0);
        let camera: Camera2D = if next.get_camera_cut() {
            next.get_camera()
        } else {
            self.get_camera().lerp(next.get_camera(), entry_index)
        };
        out.set_tick(next.get_tick());
        out.set_camera(camera);
        out.set_camera_cut(next.get_camera_cut());
        let prev_entities: &[EntityPose2D] = self.get_entities().as_slice();
        let next_entities: &[EntityPose2D] = next.get_entities().as_slice();
        let out_entities: &mut Vec<EntityPose2D> = out.get_mut_entities();
        out_entities.clear();
        if out_entities.capacity() < next_entities.len() {
            out_entities.reserve(next_entities.len() - out_entities.capacity());
        }
        let prev_tick: u64 = self.get_tick();
        for (idx, curr) in next_entities.iter().copied().enumerate() {
            let mut blended: EntityPose2D = curr;
            if curr.get_alive()
                && let Some(prev) = prev_entities.get(idx).copied()
            {
                let same_entity: bool = prev.get_alive() && prev.get_id() == curr.get_id();
                let no_teleport: bool = prev.get_teleport_epoch() == curr.get_teleport_epoch();
                let not_fresh_spawn: bool = curr.get_spawn_tick() <= prev_tick;
                if same_entity && no_teleport && not_fresh_spawn {
                    let interp_tr: EntityTransform =
                        prev.get_transform().lerp(curr.get_transform(), entry_index);
                    blended.set_transform(interp_tr);
                }
            }
            out_entities.push(blended);
        }
        let out_events: &mut Vec<DiscreteGameEvent> = out.get_mut_discrete_events();
        out_events.clear();
        out_events.extend_from_slice(next.get_discrete_events().as_slice());
    }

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
        let mut out: Self = Self::default();
        self.interpolate_into(next, alpha, &mut out);
        out
    }
}

/// Discontinuity-safe skeletal joint interpolation for `SkeletonPoseSnapshot`.
impl InterpolatableState for SkeletonPoseSnapshot {
    /// Copies `src` into `self` reusing backing joint transform storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination skeletal pose snapshot.
    /// - `&Self` - Source skeletal pose snapshot.
    fn copy_from_snapshot(&mut self, src: &Self) {
        self.set_cut(src.get_cut());
        let dst: &mut Vec<Transform3D> = self.get_mut_joint_transforms();
        dst.clear();
        dst.extend_from_slice(src.get_joint_transforms().as_slice());
    }

    /// Interpolates joint transforms between `self` and `next` into `out` without heap reallocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous skeletal pose snapshot.
    /// - `&Self` - Current skeletal pose snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    /// - `&mut Self` - Pre-allocated destination skeletal pose snapshot.
    fn interpolate_into(&self, next: &Self, alpha: f32, out: &mut Self) {
        let prev_joints: &[Transform3D] = self.get_joint_transforms().as_slice();
        let next_joints: &[Transform3D] = next.get_joint_transforms().as_slice();
        if next.get_cut() || prev_joints.len() != next_joints.len() {
            out.copy_from_snapshot(next);
            return;
        }
        let entry_index: f32 = alpha.clamp(0.0, 1.0);
        out.set_cut(false);
        let dst: &mut Vec<Transform3D> = out.get_mut_joint_transforms();
        dst.clear();
        if dst.capacity() < next_joints.len() {
            dst.reserve(next_joints.len() - dst.capacity());
        }
        for (alpha_val, blue_val) in prev_joints.iter().copied().zip(next_joints.iter().copied()) {
            dst.push(alpha_val.lerp_shortest_angle(blue_val, entry_index));
        }
    }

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
        let mut out: Self = Self::default();
        self.interpolate_into(next, alpha, &mut out);
        out
    }
}

/// Snapshot builders and zero-allocation in-place capture helpers for `World3DSnapshot`.
impl World3DSnapshot {
    /// Captures all 3D object poses from `world` into `self` reusing backing buffers with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination 3D snapshot.
    /// - `&World3D` - Authoritative 3D world state.
    /// - `u64` - Fixed simulation tick number.
    /// - `bool` - Whether an instant camera cut occurred on this tick.
    /// - `&[SkeletonPoseSnapshot]` - Skeletal pose snapshots sampled on this tick.
    /// - `&[DiscreteGameEvent]` - Un-interpolated discrete events emitted on this tick.
    pub fn capture_into(
        &mut self,
        world: &World3D,
        tick: u64,
        camera_cut: bool,
        skeletons: &[SkeletonPoseSnapshot],
        discrete_events: &[DiscreteGameEvent],
    ) {
        self.set_tick(tick);
        self.set_camera(world.get_camera());
        self.set_camera_cut(camera_cut);
        let objs: &[SceneObject3D] = world.get_objects().as_slice();
        let poses: &mut Vec<ObjectPose3D> = self.get_mut_objects();
        poses.clear();
        if poses.capacity() < objs.len() {
            poses.reserve(objs.len() - poses.capacity());
        }
        for (idx, obj) in objs.iter().enumerate() {
            poses.push(ObjectPose3D::new(
                idx,
                obj.get_transform(),
                obj.get_teleport_epoch(),
                true,
            ));
        }
        let skels: &mut Vec<SkeletonPoseSnapshot> = self.get_mut_skeletons();
        skels.resize_with(skeletons.len(), SkeletonPoseSnapshot::default);
        for (dst, src) in skels.iter_mut().zip(skeletons.iter()) {
            dst.copy_from_snapshot(src);
        }
        let evs: &mut Vec<DiscreteGameEvent> = self.get_mut_discrete_events();
        evs.clear();
        evs.extend_from_slice(discrete_events);
    }

    /// Captures only dynamic 3D objects from `world` into `self` (skipping static buildings/roads) with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination 3D snapshot.
    /// - `&World3D` - Authoritative 3D world state.
    /// - `u64` - Fixed simulation tick number.
    /// - `bool` - Whether an instant camera cut occurred on this tick.
    /// - `&[SkeletonPoseSnapshot]` - Skeletal pose snapshots sampled on this tick.
    /// - `&[DiscreteGameEvent]` - Un-interpolated discrete events emitted on this tick.
    pub fn capture_dynamic_into(
        &mut self,
        world: &World3D,
        tick: u64,
        camera_cut: bool,
        skeletons: &[SkeletonPoseSnapshot],
        discrete_events: &[DiscreteGameEvent],
    ) {
        self.set_tick(tick);
        self.set_camera(world.get_camera());
        self.set_camera_cut(camera_cut);
        let objs: &[SceneObject3D] = world.get_objects().as_slice();
        let poses: &mut Vec<ObjectPose3D> = self.get_mut_objects();
        poses.clear();
        for (idx, obj) in objs.iter().enumerate() {
            if obj.get_is_dynamic() {
                poses.push(ObjectPose3D::new(
                    idx,
                    obj.get_transform(),
                    obj.get_teleport_epoch(),
                    true,
                ));
            }
        }
        let skels: &mut Vec<SkeletonPoseSnapshot> = self.get_mut_skeletons();
        skels.resize_with(skeletons.len(), SkeletonPoseSnapshot::default);
        for (dst, src) in skels.iter_mut().zip(skeletons.iter()) {
            dst.copy_from_snapshot(src);
        }
        let evs: &mut Vec<DiscreteGameEvent> = self.get_mut_discrete_events();
        evs.clear();
        evs.extend_from_slice(discrete_events);
    }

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
        let mut snap: Self = Self::default();
        snap.capture_into(world, tick, camera_cut, &[], &[]);
        snap.set_skeletons(skeletons);
        snap.set_discrete_events(discrete_events);
        snap
    }
}

/// Discontinuity-safe render-time interpolation for `World3DSnapshot`.
impl InterpolatableState for World3DSnapshot {
    /// Copies `src` into `self` reusing existing vector allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable destination 3D snapshot.
    /// - `&Self` - Source 3D snapshot.
    fn copy_from_snapshot(&mut self, src: &Self) {
        self.set_tick(src.get_tick());
        self.set_camera(src.get_camera());
        self.set_camera_cut(src.get_camera_cut());
        let objs: &mut Vec<ObjectPose3D> = self.get_mut_objects();
        objs.clear();
        objs.extend_from_slice(src.get_objects().as_slice());
        let src_skels: &[SkeletonPoseSnapshot] = src.get_skeletons().as_slice();
        let dst_skels: &mut Vec<SkeletonPoseSnapshot> = self.get_mut_skeletons();
        dst_skels.resize_with(src_skels.len(), SkeletonPoseSnapshot::default);
        for (dst, source_val) in dst_skels.iter_mut().zip(src_skels.iter()) {
            dst.copy_from_snapshot(source_val);
        }
        let evs: &mut Vec<DiscreteGameEvent> = self.get_mut_discrete_events();
        evs.clear();
        evs.extend_from_slice(src.get_discrete_events().as_slice());
    }

    /// Interpolates 3D camera, object transforms, and skeletal poses into `out` without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previous fixed-step 3D snapshot.
    /// - `&Self` - Current fixed-step 3D snapshot.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    /// - `&mut Self` - Pre-allocated destination 3D snapshot overwritten in place.
    fn interpolate_into(&self, next: &Self, alpha: f32, out: &mut Self) {
        let entry_index: f32 = alpha.clamp(0.0, 1.0);
        let camera: Camera3D = if next.get_camera_cut() {
            next.get_camera()
        } else {
            self.get_camera().lerp(next.get_camera(), entry_index)
        };
        out.set_tick(next.get_tick());
        out.set_camera(camera);
        out.set_camera_cut(next.get_camera_cut());
        let prev_objs: &[ObjectPose3D] = self.get_objects().as_slice();
        let next_objs: &[ObjectPose3D] = next.get_objects().as_slice();
        let out_objs: &mut Vec<ObjectPose3D> = out.get_mut_objects();
        out_objs.clear();
        if out_objs.capacity() < next_objs.len() {
            out_objs.reserve(next_objs.len() - out_objs.capacity());
        }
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
                            .lerp_shortest_angle(curr.get_transform(), entry_index),
                    );
                }
            }
            out_objs.push(blended);
        }
        let prev_skels: &[SkeletonPoseSnapshot] = self.get_skeletons().as_slice();
        let next_skels: &[SkeletonPoseSnapshot] = next.get_skeletons().as_slice();
        let out_skels: &mut Vec<SkeletonPoseSnapshot> = out.get_mut_skeletons();
        out_skels.resize_with(next_skels.len(), SkeletonPoseSnapshot::default);
        for (idx, curr_sk) in next_skels.iter().enumerate() {
            if let Some(prev_sk) = prev_skels.get(idx) {
                prev_sk.interpolate_into(curr_sk, entry_index, &mut out_skels[idx]);
            } else {
                out_skels[idx].copy_from_snapshot(curr_sk);
            }
        }
        let out_evs: &mut Vec<DiscreteGameEvent> = out.get_mut_discrete_events();
        out_evs.clear();
        out_evs.extend_from_slice(next.get_discrete_events().as_slice());
    }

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
        let mut out: Self = Self::default();
        self.interpolate_into(next, alpha, &mut out);
        out
    }
}
