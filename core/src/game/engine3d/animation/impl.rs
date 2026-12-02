use super::*;

/// Parent accessor for `SkeletonJoint3D`.
impl SkeletonJoint3D {
    /// Creates a new `SkeletonJoint3D`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Joint label.
    /// - `Option<usize>` - Optional parent joint index.
    /// - `Transform3D` - Bind-pose local transform.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed joint record.
    #[must_use]
    pub fn new(name: &str, parent: Option<usize>, rest_transform: Transform3D) -> Self {
        Self {
            name: name.to_string(),
            parent,
            rest_transform,
        }
    }

    /// Returns the optional parent joint index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Joint reference.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Parent joint index if non-root.
    #[must_use]
    pub fn parent_index(&self) -> Option<usize> {
        let Self { parent, .. } = self;
        *parent
    }
}

/// Keyframe sampling helpers for `JointTrack3D`.
impl JointTrack3D {
    /// Creates a new `JointTrack3D` for `joint_index` sorting keyframes by timestamp.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target joint index.
    /// - `Vec<Keyframe3D>` - Unsorted or sorted keyframes.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready animation track.
    #[must_use]
    pub fn new(joint_index: usize, mut keyframes: Vec<Keyframe3D>) -> Self {
        keyframes.sort_by(|alpha_val: &Keyframe3D, blue_val: &Keyframe3D| {
            alpha_val
                .get_time_secs()
                .total_cmp(&blue_val.get_time_secs())
        });
        Self {
            joint_index,
            keyframes,
        }
    }

    /// Samples this track at `time_secs` via O(log K) binary search, linearly interpolating between neighboring keyframes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Track reference.
    /// - `f32` - Evaluation time in seconds.
    /// - `Transform3D` - Fallback bind-pose transform when track is empty.
    ///
    /// # Returns
    ///
    /// - `Transform3D` - Interpolated local transform.
    #[must_use]
    pub fn sample(&self, time_secs: f32, fallback: Transform3D) -> Transform3D {
        let keys: &[Keyframe3D] = self.get_keyframes().as_slice();
        if keys.is_empty() {
            return fallback;
        }
        if keys.len() == 1 || time_secs <= keys[0].get_time_secs() {
            return keys[0].get_transform();
        }
        let last: Keyframe3D = keys[keys.len() - 1];
        if time_secs >= last.get_time_secs() {
            return last.get_transform();
        }
        let hi: usize = keys
            .partition_point(|entry_index: &Keyframe3D| entry_index.get_time_secs() <= time_secs);
        let idx1: usize = hi.clamp(1, keys.len() - 1);
        let k0: Keyframe3D = keys[idx1 - 1];
        let k1: Keyframe3D = keys[idx1];
        let span: f32 = (k1.get_time_secs() - k0.get_time_secs()).max(1e-5);
        let alpha: f32 = ((time_secs - k0.get_time_secs()) / span).clamp(0.0, 1.0);
        k0.get_transform().lerp(k1.get_transform(), alpha)
    }
}

/// Clip construction and time normalization for `AnimationClip3D`.
impl AnimationClip3D {
    /// Creates a new `AnimationClip3D`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clip name.
    /// - `f32` - Total duration in seconds.
    /// - `bool` - Looping flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty animation clip ready for tracks.
    #[must_use]
    pub fn new(name: &str, duration_secs: f32, looping: bool) -> Self {
        Self {
            name: name.to_string(),
            duration_secs: duration_secs.max(1e-4),
            looping,
            tracks: Vec::new(),
        }
    }

    /// Appends a `JointTrack3D` to this clip and returns `self` for fluent chaining.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base animation clip.
    /// - `JointTrack3D` - Joint animation track.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated animation clip.
    #[must_use]
    pub fn with_track(mut self, track: JointTrack3D) -> Self {
        self.get_mut_tracks().push(track);
        self
    }

    /// Normalizes raw playback time into `[0.0, duration_secs]` respecting `looping`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Clip reference.
    /// - `f32` - Unclamped playback time in seconds.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized local evaluation timestamp.
    #[must_use]
    pub fn normalize_time(&self, time_secs: f32) -> f32 {
        let dur: f32 = self.get_duration_secs().max(1e-4);
        if self.get_looping() {
            time_secs - (time_secs / dur).floor() * dur
        } else {
            time_secs.clamp(0.0, dur)
        }
    }
}

/// Hierarchical forward-kinematics solver for `SkeletonRig3D`.
impl SkeletonRig3D {
    /// Appends a joint to the skeleton hierarchy and returns its assigned index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable skeleton rig.
    /// - `&str` - Joint label.
    /// - `Option<usize>` - Optional parent joint index.
    /// - `Transform3D` - Bind-pose local transform.
    ///
    /// # Returns
    ///
    /// - `usize` - Assigned joint index.
    pub fn add_joint(
        &mut self,
        name: &str,
        parent: Option<usize>,
        rest_transform: Transform3D,
    ) -> usize {
        let idx: usize = self.get_joints().len();
        self.get_mut_joints()
            .push(SkeletonJoint3D::new(name, parent, rest_transform));
        idx
    }

    /// Samples normalized local joint transforms at `time_secs` for `clip` into an existing `SkeletonPoseSnapshot` with zero allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Skeleton rig reference.
    /// - `&AnimationClip3D` - Active animation clip.
    /// - `f32` - Playback timestamp in seconds.
    /// - `bool` - Whether this sample represents a discontinuous animation cut.
    /// - `&mut SkeletonPoseSnapshot` - Reusable destination pose snapshot overwritten in place.
    pub fn sample_pose_snapshot_into(
        &self,
        clip: &AnimationClip3D,
        time_secs: f32,
        cut: bool,
        out: &mut SkeletonPoseSnapshot,
    ) {
        let blend_factor: f32 = clip.normalize_time(time_secs);
        let joints: &[SkeletonJoint3D] = self.get_joints().as_slice();
        let locals: &mut Vec<Transform3D> = out.get_mut_joint_transforms();
        locals.clear();
        locals.reserve(joints.len());
        for joint in joints.iter() {
            locals.push(joint.get_rest_transform());
        }
        for track in clip.get_tracks().iter() {
            let inner_index: usize = track.get_joint_index();
            if inner_index < locals.len() {
                locals[inner_index] = track.sample(blend_factor, locals[inner_index]);
            }
        }
        out.set_cut(cut);
    }

    /// Samples normalized local joint transforms at `time_secs` for `clip` into a `SkeletonPoseSnapshot`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Skeleton rig reference.
    /// - `&AnimationClip3D` - Active animation clip.
    /// - `f32` - Playback timestamp in seconds.
    /// - `bool` - Whether this sample represents a discontinuous animation cut.
    ///
    /// # Returns
    ///
    /// - `SkeletonPoseSnapshot` - Immutable local joint pose snapshot suitable for render-time interpolation.
    #[must_use]
    pub fn sample_pose_snapshot(
        &self,
        clip: &AnimationClip3D,
        time_secs: f32,
        cut: bool,
    ) -> SkeletonPoseSnapshot {
        let mut out: SkeletonPoseSnapshot = SkeletonPoseSnapshot::default();
        self.sample_pose_snapshot_into(clip, time_secs, cut, &mut out);
        out
    }

    /// Evaluates hierarchical world-space `Mat4` joint palettes from `pose` into a reusable caller buffer with zero allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Skeleton rig reference.
    /// - `&SkeletonPoseSnapshot` - Local joint pose snapshot.
    /// - `Transform3D` - Root world transform of the animated actor.
    /// - `&mut Vec<Mat4>` - Reusable output palette buffer cleared and populated in place.
    pub fn evaluate_world_matrices_into(
        &self,
        pose: &SkeletonPoseSnapshot,
        root_world: Transform3D,
        out: &mut Vec<Mat4>,
    ) {
        let joints: &[SkeletonJoint3D] = self.get_joints().as_slice();
        let locals: &[Transform3D] = pose.get_joint_transforms().as_slice();
        let root_m: Mat4 = root_world.to_mat4();
        out.clear();
        out.reserve(joints.len());
        for (idx, joint) in joints.iter().enumerate() {
            let local_tr: Transform3D = locals
                .get(idx)
                .copied()
                .unwrap_or_else(|| joint.get_rest_transform());
            let local_m: Mat4 = local_tr.to_mat4();
            let parent_m: Mat4 = match joint.parent_index() {
                Some(point_val) if point_val < out.len() => out[point_val],
                _ => root_m,
            };
            out.push(parent_m.mul(local_m));
        }
    }

    /// Evaluates hierarchical world-space `Mat4` joint palettes from an interpolated `SkeletonPoseSnapshot`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Skeleton rig reference.
    /// - `&SkeletonPoseSnapshot` - Local joint pose snapshot (e.g. interpolated between two fixed steps).
    /// - `Transform3D` - Interpolated root world transform of the animated actor.
    ///
    /// # Returns
    ///
    /// - `Vec<Mat4>` - World-space bone matrices indexed by joint id.
    #[must_use]
    pub fn evaluate_world_matrices(
        &self,
        pose: &SkeletonPoseSnapshot,
        root_world: Transform3D,
    ) -> Vec<Mat4> {
        let mut world: Vec<Mat4> = Vec::with_capacity(self.get_joints().len());
        self.evaluate_world_matrices_into(pose, root_world, &mut world);
        world
    }

    /// Samples `clip` at `time_secs` and writes world-space `Mat4` joint palettes into reusable scratch buffers with zero allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Skeleton rig reference.
    /// - `&AnimationClip3D` - Active animation clip.
    /// - `f32` - Playback timestamp in seconds.
    /// - `Transform3D` - Root world transform of the animated actor.
    /// - `&mut SkeletonPoseSnapshot` - Reusable local pose scratch buffer.
    /// - `&mut Vec<Mat4>` - Reusable world-matrix output buffer.
    pub fn sample_world_matrices_into(
        &self,
        clip: &AnimationClip3D,
        time_secs: f32,
        root_world: Transform3D,
        pose_scratch: &mut SkeletonPoseSnapshot,
        out_matrices: &mut Vec<Mat4>,
    ) {
        self.sample_pose_snapshot_into(clip, time_secs, false, pose_scratch);
        self.evaluate_world_matrices_into(pose_scratch, root_world, out_matrices);
    }

    /// Evaluates hierarchical world-space `Mat4` joint palettes at `time_secs` for `clip`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Skeleton rig reference.
    /// - `&AnimationClip3D` - Active animation clip.
    /// - `f32` - Playback timestamp in seconds.
    /// - `Transform3D` - Root world transform of the animated actor.
    ///
    /// # Returns
    ///
    /// - `Vec<Mat4>` - World-space bone matrices indexed by joint id.
    #[must_use]
    pub fn sample_world_matrices(
        &self,
        clip: &AnimationClip3D,
        time_secs: f32,
        root_world: Transform3D,
    ) -> Vec<Mat4> {
        let pose: SkeletonPoseSnapshot = self.sample_pose_snapshot(clip, time_secs, false);
        self.evaluate_world_matrices(&pose, root_world)
    }

    /// Evaluates 4-bone linear-blend vertex skinning from bind-pose vertices and joint palette into `out_vertices` with zero allocations.
    ///
    /// # Arguments
    ///
    /// - `&[Vertex3D]` - Bind-pose mesh vertices.
    /// - `&[SkinWeight3D]` - Matching per-vertex joint indices and weights.
    /// - `&[Mat4]` - World or skinning joint palette matrices.
    /// - `&mut Vec<Vertex3D>` - Reusable destination skinned vertex buffer overwritten in place.
    pub fn skin_vertices_into(
        &self,
        bind_vertices: &[Vertex3D],
        skin_weights: &[SkinWeight3D],
        world_matrices: &[Mat4],
        out_vertices: &mut Vec<Vertex3D>,
    ) {
        let vertex_count: usize = bind_vertices.len().min(skin_weights.len());
        out_vertices.clear();
        out_vertices.reserve(vertex_count);
        if world_matrices.is_empty() {
            out_vertices.extend_from_slice(&bind_vertices[..vertex_count]);
            return;
        }
        let max_joint: usize = world_matrices.len() - 1;
        for vertex_idx in 0..vertex_count {
            let bind_vertex: Vertex3D = bind_vertices[vertex_idx];
            let bind_pos: Vec3 = bind_vertex.get_position();
            let bind_normal: Vec3 = bind_vertex.get_normal();
            let skin: SkinWeight3D = skin_weights[vertex_idx];
            let indices: [u16; 4] = skin.get_joint_indices();
            let weights: [f32; 4] = skin.get_weights();
            let mut skinned_pos: Vec3 = Vec3::zero();
            let mut skinned_normal: Vec3 = Vec3::zero();
            let mut weight_sum: f32 = 0.0;
            for lane in 0..4usize {
                let bone_weight: f32 = weights[lane];
                if bone_weight <= 1e-6 {
                    continue;
                }
                let joint_idx: usize = (indices[lane] as usize).min(max_joint);
                let bone_matrix: Mat4 = world_matrices[joint_idx];
                skinned_pos = skinned_pos.add(bone_matrix.mul_point3(bind_pos).scale(bone_weight));
                skinned_normal =
                    skinned_normal.add(bone_matrix.mul_vec3(bind_normal).scale(bone_weight));
                weight_sum += bone_weight;
            }
            if weight_sum > 1e-5 {
                let inv_weight: f32 = 1.0 / weight_sum;
                let final_pos: Vec3 = skinned_pos.scale(inv_weight);
                let final_normal: Vec3 = if skinned_normal.length_sq() > 1e-8 {
                    skinned_normal.normalize()
                } else {
                    bind_normal
                };
                out_vertices.push(Vertex3D::new(final_pos, final_normal));
            } else {
                out_vertices.push(bind_vertex);
            }
        }
    }
}
