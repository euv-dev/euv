use super::*;

/// Default identity `Transform3D`.
impl Default for Transform3D {
    /// Returns identity transform at origin with unit quaternion rotation and unit scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity `Transform3D`.
    fn default() -> Self {
        Self {
            position: Vec3::zero(),
            rotation: Quat::identity(),
            scale: Vec3::splat(1.0),
        }
    }
}

/// Quaternion-backed matrix, Euler compatibility, SLERP interpolation, and point transformation helpers for `Transform3D`.
impl Transform3D {
    /// Constructs a `Transform3D` from position, Y-axis yaw in radians, and non-uniform scale.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space translation.
    /// - `f32` - Horizontal Y-axis yaw rotation in radians.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed quaternion-backed 3D transform.
    #[must_use]
    pub fn new(position: Vec3, yaw_rad: f32, scale: Vec3) -> Self {
        Self {
            position,
            rotation: Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), yaw_rad),
            scale,
        }
    }

    /// Constructs a `Transform3D` directly from translation, unit quaternion rotation, and scale.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space translation.
    /// - `Quat` - Orientation quaternion.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed 3D transform.
    #[must_use]
    pub fn from_trs(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self {
            position,
            rotation: rotation.normalize(),
            scale,
        }
    }

    /// Decomposes an affine 4x4 matrix into a quaternion-backed `Transform3D`.
    ///
    /// # Arguments
    ///
    /// - `Mat4` - Column-major affine transformation matrix.
    ///
    /// # Returns
    ///
    /// - `Self` - Decomposed 3D transform.
    #[must_use]
    pub fn from_matrix(matrix: Mat4) -> Self {
        let (position, rotation, scale): (Vec3, Quat, Vec3) = matrix.decompose_trs();
        Self {
            position,
            rotation: rotation.normalize(),
            scale,
        }
    }

    /// Returns a copy of this transform rotated by `rotation`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transform.
    /// - `Quat` - Orientation quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transform.
    #[must_use]
    pub fn with_rotation(mut self, rotation: Quat) -> Self {
        self.set_rotation(rotation.normalize());
        self
    }

    /// Returns a copy of this transform with full yaw, pitch, and roll Euler rotation in radians (`Ry * Rx * Rz`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transform.
    /// - `f32` - Y-axis yaw in radians.
    /// - `f32` - X-axis pitch in radians.
    /// - `f32` - Z-axis roll in radians.
    ///
    /// # Returns
    ///
    /// - `Self` - Rotated 3D transform.
    #[must_use]
    pub fn with_euler(mut self, yaw_rad: f32, pitch_rad: f32, roll_rad: f32) -> Self {
        self.set_rotation(Quat::from_euler_yxz(yaw_rad, pitch_rad, roll_rad));
        self
    }

    /// Extracts `(yaw_rad, pitch_rad, roll_rad)` Euler angles matching `Ry(yaw) * Rx(pitch) * Rz(roll)` from this transform's quaternion.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Extracted `(yaw_rad, pitch_rad, roll_rad)` in radians.
    #[must_use]
    pub fn euler_yxz(&self) -> (f32, f32, f32) {
        let elems: [f32; 16] = self.get_rotation().to_mat4().get_elements();
        let rot00: f32 = elems[0];
        let rot10: f32 = elems[1];
        let rot20: f32 = elems[2];
        let rot11: f32 = elems[5];
        let rot02: f32 = elems[8];
        let rot12: f32 = elems[9];
        let rot22: f32 = elems[10];
        let sin_pitch: f32 = (-rot12).clamp(-1.0, 1.0);
        let pitch_rad: f32 = sin_pitch.asin();
        if rot12.abs() < 0.99999 {
            let yaw_rad: f32 = rot02.atan2(rot22);
            let roll_rad: f32 = rot10.atan2(rot11);
            (yaw_rad, pitch_rad, roll_rad)
        } else {
            let yaw_rad: f32 = (-rot20).atan2(rot00);
            (yaw_rad, pitch_rad, 0.0)
        }
    }

    /// Returns the horizontal Y-axis yaw angle extracted from this transform's quaternion.
    ///
    /// # Returns
    ///
    /// - `f32` - Yaw angle in radians.
    #[must_use]
    pub fn get_yaw_rad(&self) -> f32 {
        self.euler_yxz().0
    }

    /// Returns the vertical X-axis pitch angle extracted from this transform's quaternion.
    ///
    /// # Returns
    ///
    /// - `f32` - Pitch angle in radians.
    #[must_use]
    pub fn get_pitch_rad(&self) -> f32 {
        self.euler_yxz().1
    }

    /// Returns the longitudinal Z-axis roll angle extracted from this transform's quaternion.
    ///
    /// # Returns
    ///
    /// - `f32` - Roll angle in radians.
    #[must_use]
    pub fn get_roll_rad(&self) -> f32 {
        self.euler_yxz().2
    }

    /// Updates horizontal Y-axis yaw while preserving current pitch and roll angles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable transform.
    /// - `f32` - New Y-axis yaw angle in radians.
    pub fn set_yaw_rad(&mut self, yaw_rad: f32) {
        let (_, pitch_rad, roll_rad): (f32, f32, f32) = self.euler_yxz();
        self.set_rotation(Quat::from_euler_yxz(yaw_rad, pitch_rad, roll_rad));
    }

    /// Updates vertical X-axis pitch while preserving current yaw and roll angles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable transform.
    /// - `f32` - New X-axis pitch angle in radians.
    pub fn set_pitch_rad(&mut self, pitch_rad: f32) {
        let (yaw_rad, _, roll_rad): (f32, f32, f32) = self.euler_yxz();
        self.set_rotation(Quat::from_euler_yxz(yaw_rad, pitch_rad, roll_rad));
    }

    /// Updates longitudinal Z-axis roll while preserving current yaw and pitch angles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable transform.
    /// - `f32` - New Z-axis roll angle in radians.
    pub fn set_roll_rad(&mut self, roll_rad: f32) {
        let (yaw_rad, pitch_rad, _): (f32, f32, f32) = self.euler_yxz();
        self.set_rotation(Quat::from_euler_yxz(yaw_rad, pitch_rad, roll_rad));
    }

    /// Interpolates position, shortest-arc quaternion rotation (SLERP), and scale between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start transform.
    /// - `Self` - End transform.
    /// - `f32` - Interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Smoothly interpolated transform.
    #[must_use]
    pub fn lerp(self, other: Self, blend_factor: f32) -> Self {
        let clamped_t: f32 = blend_factor.clamp(0.0, 1.0);
        Self {
            position: self.get_position().lerp(other.get_position(), clamped_t),
            rotation: self.get_rotation().slerp(other.get_rotation(), clamped_t),
            scale: self.get_scale().lerp(other.get_scale(), clamped_t),
        }
    }

    /// Interpolates position, scale, and shortest-arc quaternion rotation (SLERP) between `self` and `other` for render-time snapshot blending.
    ///
    /// # Arguments
    ///
    /// - `Self` - Previous fixed-step transform.
    /// - `Self` - Current fixed-step transform.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Shortest-arc SLERP interpolated transform.
    #[must_use]
    pub fn lerp_shortest_angle(self, other: Self, blend_factor: f32) -> Self {
        self.lerp(other, blend_factor)
    }

    /// Converts this quaternion-backed TRS transform into a column-major `Mat4`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    ///
    /// # Returns
    ///
    /// - `Mat4` - Model matrix.
    #[must_use]
    pub fn to_mat4(&self) -> Mat4 {
        Mat4::from_trs_quat(self.get_position(), self.get_rotation(), self.get_scale())
    }

    /// Computes the exact inverse TRS matrix mapping world space back to local object space.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    ///
    /// # Returns
    ///
    /// - `Mat4` - Inverse model matrix.
    #[must_use]
    pub fn to_inv_mat4(&self) -> Mat4 {
        self.to_mat4().inverse().unwrap_or_else(Mat4::identity)
    }

    /// Precomputes the exact cofactor-transpose 3x3 normal basis `[col_x, col_y, col_z]` valid under non-uniform and negative scale.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    ///
    /// # Returns
    ///
    /// - `[Vec3; 3]` - Cofactor 3x3 normal basis columns.
    #[must_use]
    pub fn normal_mat3(&self) -> [Vec3; 3] {
        self.to_mat4().normal_matrix_3x3()
    }

    /// Rotates vector `vec_value` by this transform's unit quaternion orientation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    /// - `Vec3` - Input vector.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Rotated vector.
    #[must_use]
    fn rotate_vec(&self, vec_value: Vec3) -> Vec3 {
        self.get_rotation().rotate_vec3(vec_value)
    }

    /// Transforms a local-space 3D point into world space.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    /// - `Vec3` - Local-space point.
    ///
    /// # Returns
    ///
    /// - `Vec3` - World-space point.
    #[must_use]
    pub fn transform_point(&self, vec_value: Vec3) -> Vec3 {
        let direction_vec: Vec3 = self.get_scale();
        let scaled: Vec3 = Vec3::new(
            vec_value.get_x() * direction_vec.get_x(),
            vec_value.get_y() * direction_vec.get_y(),
            vec_value.get_z() * direction_vec.get_z(),
        );
        self.rotate_vec(scaled).add(self.get_position())
    }

    /// Rotates a local-space surface normal into world space.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    /// - `Vec3` - Local normal.
    ///
    /// # Returns
    ///
    /// - `Vec3` - World-space unit normal.
    #[must_use]
    pub fn transform_normal(&self, vec_value: Vec3) -> Vec3 {
        self.rotate_vec(vec_value).normalize()
    }

    /// Transforms a local `AxisAlignedBox3D` into an enclosing world-space `AxisAlignedBox3D` using Arvo's 18-multiply method (zero 8-corner loop, zero per-corner trigonometry).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    /// - `AxisAlignedBox3D` - Local bounding box.
    ///
    /// # Returns
    ///
    /// - `AxisAlignedBox3D` - Enclosing world-space bounding box.
    #[must_use]
    pub fn transform_bounds(&self, local: AxisAlignedBox3D) -> AxisAlignedBox3D {
        self.to_mat4().transform_bounds(local)
    }

    /// Converts a local-space `AxisAlignedBox3D` into a tight world-space oriented bounding box (`OrientedBox3D`) preserving rotation and non-uniform scale without axis-aligned bounding box corner inflation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    /// - `AxisAlignedBox3D` - Local-space bounding box.
    ///
    /// # Returns
    ///
    /// - `OrientedBox3D` - Oriented bounding box in world space.
    #[must_use]
    pub fn to_oriented_box(&self, local: AxisAlignedBox3D) -> OrientedBox3D {
        let local_center: Vec3 = local.get_min().add(local.get_max()).scale(0.5);
        let local_half: Vec3 = local.get_max().sub(local.get_min()).scale(0.5);
        let vec_value: Vec3 = self.get_scale();
        let center: Vec3 = self.transform_point(local_center);
        let ax: Vec3 = self.rotate_vec(Vec3::new(1.0, 0.0, 0.0)).normalize();
        let ay: Vec3 = self.rotate_vec(Vec3::new(0.0, 1.0, 0.0)).normalize();
        let az: Vec3 = self.rotate_vec(Vec3::new(0.0, 0.0, 1.0)).normalize();
        let half_extents: Vec3 = Vec3::new(
            (local_half.get_x() * vec_value.get_x()).abs().max(1e-4),
            (local_half.get_y() * vec_value.get_y()).abs().max(1e-4),
            (local_half.get_z() * vec_value.get_z()).abs().max(1e-4),
        );
        OrientedBox3D::new(center, [ax, ay, az], half_extents)
    }
}

/// Exact oriented bounding box and 13-axis SAT triangle intersection helpers for `OrientedBox3D`.
impl OrientedBox3D {
    /// Constructs an axis-aligned `OrientedBox3D` from a world-space `AxisAlignedBox3D`.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - World-space axis-aligned bounding box.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent world-space `OrientedBox3D`.
    #[must_use]
    pub fn from_bounds(bounds_rect: AxisAlignedBox3D) -> Self {
        let center: Vec3 = bounds_rect.get_min().add(bounds_rect.get_max()).scale(0.5);
        let half: Vec3 = bounds_rect.get_max().sub(bounds_rect.get_min()).scale(0.5);
        Self::new(
            center,
            [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            Vec3::new(
                half.get_x().abs().max(1e-4),
                half.get_y().abs().max(1e-4),
                half.get_z().abs().max(1e-4),
            ),
        )
    }

    /// Computes the tightest enclosing world-space `AxisAlignedBox3D` for broadphase culling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Oriented bounding box reference.
    ///
    /// # Returns
    ///
    /// - `AxisAlignedBox3D` - Enclosing world-space axis-aligned bounding box.
    #[must_use]
    pub fn to_world_bounds(&self) -> AxisAlignedBox3D {
        let vec_value: Vec3 = self.get_center();
        let axes: [Vec3; 3] = self.get_axes();
        let height_val: Vec3 = self.get_half_extents();
        let ex: f32 = axes[0].get_x().abs() * height_val.get_x()
            + axes[1].get_x().abs() * height_val.get_y()
            + axes[2].get_x().abs() * height_val.get_z();
        let ey: f32 = axes[0].get_y().abs() * height_val.get_x()
            + axes[1].get_y().abs() * height_val.get_y()
            + axes[2].get_y().abs() * height_val.get_z();
        let ez: f32 = axes[0].get_z().abs() * height_val.get_x()
            + axes[1].get_z().abs() * height_val.get_y()
            + axes[2].get_z().abs() * height_val.get_z();
        let ext: Vec3 = Vec3::new(ex, ey, ez);
        AxisAlignedBox3D::new(vec_value.sub(ext), vec_value.add(ext))
    }

    /// Tests exact 13-axis Akenine-Möller SAT intersection between this `OrientedBox3D` and a world-space triangle `(w0, w1, w2)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Oriented bounding box reference.
    /// - `Vec3` - Triangle vertex 0 in world space.
    /// - `Vec3` - Triangle vertex 1 in world space.
    /// - `Vec3` - Triangle vertex 2 in world space.
    ///
    /// # Returns
    ///
    /// - `Option<(Vec3, f32, Vec3)>` - `(world_outward_normal, penetration_depth, world_contact_point)` when intersecting.
    #[must_use]
    pub fn intersect_triangle_world(
        &self,
        w0: Vec3,
        w1: Vec3,
        w2: Vec3,
    ) -> Option<(Vec3, f32, Vec3)> {
        let vec_value: Vec3 = self.get_center();
        let axes: [Vec3; 3] = self.get_axes();
        let height_val: Vec3 = self.get_half_extents();
        let d0: Vec3 = w0.sub(vec_value);
        let d1: Vec3 = w1.sub(vec_value);
        let d2: Vec3 = w2.sub(vec_value);
        let v0: Vec3 = Vec3::new(d0.dot(axes[0]), d0.dot(axes[1]), d0.dot(axes[2]));
        let v1: Vec3 = Vec3::new(d1.dot(axes[0]), d1.dot(axes[1]), d1.dot(axes[2]));
        let v2: Vec3 = Vec3::new(d2.dot(axes[0]), d2.dot(axes[1]), d2.dot(axes[2]));
        let min_x: f32 = v0.get_x().min(v1.get_x()).min(v2.get_x());
        let max_x: f32 = v0.get_x().max(v1.get_x()).max(v2.get_x());
        if min_x >= height_val.get_x() || max_x <= -height_val.get_x() {
            return None;
        }
        let min_y: f32 = v0.get_y().min(v1.get_y()).min(v2.get_y());
        let max_y: f32 = v0.get_y().max(v1.get_y()).max(v2.get_y());
        if min_y >= height_val.get_y() || max_y <= -height_val.get_y() {
            return None;
        }
        let min_z: f32 = v0.get_z().min(v1.get_z()).min(v2.get_z());
        let max_z: f32 = v0.get_z().max(v1.get_z()).max(v2.get_z());
        if min_z >= height_val.get_z() || max_z <= -height_val.get_z() {
            return None;
        }
        let mut best_pen: f32 = f32::INFINITY;
        let mut best_local_n: Vec3 = Vec3::new(0.0, 1.0, 0.0);
        let box_axes: [(f32, f32, f32, Vec3); 3] = [
            (min_x, max_x, height_val.get_x(), Vec3::new(1.0, 0.0, 0.0)),
            (min_y, max_y, height_val.get_y(), Vec3::new(0.0, 1.0, 0.0)),
            (min_z, max_z, height_val.get_z(), Vec3::new(0.0, 0.0, 1.0)),
        ];
        for (t_min, t_max, half_e, axis) in box_axes {
            let pen: f32 = (half_e - t_min).min(t_max + half_e);
            if pen <= 1e-6 {
                return None;
            }
            if pen < best_pen {
                best_pen = pen;
                best_local_n = if t_min + t_max > 0.0 {
                    axis.scale(-1.0)
                } else {
                    axis
                };
            }
        }
        let e0: Vec3 = v1.sub(v0);
        let e1: Vec3 = v2.sub(v1);
        let e2: Vec3 = v0.sub(v2);
        let face_raw: Vec3 = e0.cross(v2.sub(v0));
        let face_len_sq: f32 = face_raw.length_sq();
        if face_len_sq > 1e-12 {
            let face_n: Vec3 = face_raw.scale(1.0 / face_len_sq.sqrt());
            let dist: f32 = face_n.dot(v0);
            let red_val: f32 = height_val.get_x() * face_n.get_x().abs()
                + height_val.get_y() * face_n.get_y().abs()
                + height_val.get_z() * face_n.get_z().abs();
            let pen: f32 = red_val - dist.abs();
            if pen <= 1e-6 {
                return None;
            }
            if pen < best_pen {
                best_pen = pen;
                best_local_n = if dist > 0.0 {
                    face_n.scale(-1.0)
                } else {
                    face_n
                };
            }
        }
        let edges: [Vec3; 3] = [e0, e1, e2];
        let unit_axes: [Vec3; 3] = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        for edge in edges {
            for u_axis in unit_axes {
                let raw_a: Vec3 = edge.cross(u_axis);
                let len_sq: f32 = raw_a.length_sq();
                if len_sq <= 1e-10 {
                    continue;
                }
                let axis: Vec3 = raw_a.scale(1.0 / len_sq.sqrt());
                let p0: f32 = v0.dot(axis);
                let p1: f32 = v1.dot(axis);
                let p2: f32 = v2.dot(axis);
                let t_min: f32 = p0.min(p1).min(p2);
                let t_max: f32 = p0.max(p1).max(p2);
                let radius_val: f32 = height_val.get_x() * axis.get_x().abs()
                    + height_val.get_y() * axis.get_y().abs()
                    + height_val.get_z() * axis.get_z().abs();
                if t_min >= radius_val || t_max <= -radius_val {
                    return None;
                }
                let pen: f32 = (radius_val - t_min).min(t_max + radius_val);
                if pen <= 1e-6 {
                    return None;
                }
                if pen < best_pen {
                    best_pen = pen;
                    best_local_n = if t_min + t_max > 0.0 {
                        axis.scale(-1.0)
                    } else {
                        axis
                    };
                }
            }
        }
        let tri_center: Vec3 = v0.add(v1).add(v2).scale(1.0 / 3.0);
        let local_contact: Vec3 = Vec3::new(
            tri_center
                .get_x()
                .clamp(-height_val.get_x(), height_val.get_x()),
            tri_center
                .get_y()
                .clamp(-height_val.get_y(), height_val.get_y()),
            tri_center
                .get_z()
                .clamp(-height_val.get_z(), height_val.get_z()),
        );
        let world_n: Vec3 = axes[0]
            .scale(best_local_n.get_x())
            .add(axes[1].scale(best_local_n.get_y()))
            .add(axes[2].scale(best_local_n.get_z()))
            .normalize();
        let world_contact: Vec3 = vec_value
            .add(axes[0].scale(local_contact.get_x()))
            .add(axes[1].scale(local_contact.get_y()))
            .add(axes[2].scale(local_contact.get_z()));
        Some((world_n, best_pen, world_contact))
    }

    /// Tests exact 15-axis Separating Axis Theorem intersection between two world-space `OrientedBox3D` volumes for symmetric vehicle-vs-vehicle collision checks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - First oriented bounding box.
    /// - `&Self` - Second oriented bounding box.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the two oriented bounding boxes overlap.
    #[must_use]
    pub fn intersects_oriented_box(&self, other: &Self) -> bool {
        let a_axes: [Vec3; 3] = self.get_axes();
        let b_axes: [Vec3; 3] = other.get_axes();
        let a_ext: [f32; 3] = [
            self.get_half_extents().get_x(),
            self.get_half_extents().get_y(),
            self.get_half_extents().get_z(),
        ];
        let b_ext: [f32; 3] = [
            other.get_half_extents().get_x(),
            other.get_half_extents().get_y(),
            other.get_half_extents().get_z(),
        ];
        let mut rot: [[f32; 3]; 3] = [[0.0; 3]; 3];
        let mut abs_rot: [[f32; 3]; 3] = [[0.0; 3]; 3];
        for row_idx in 0..3_usize {
            for col_idx in 0..3_usize {
                let dot_val: f32 = a_axes[row_idx].dot(b_axes[col_idx]);
                rot[row_idx][col_idx] = dot_val;
                abs_rot[row_idx][col_idx] = dot_val.abs() + 1.0e-5;
            }
        }
        let delta_world: Vec3 = other.get_center().sub(self.get_center());
        let trans: [f32; 3] = [
            delta_world.dot(a_axes[0]),
            delta_world.dot(a_axes[1]),
            delta_world.dot(a_axes[2]),
        ];
        for row_idx in 0..3_usize {
            let ra: f32 = a_ext[row_idx];
            let rb: f32 = b_ext[0] * abs_rot[row_idx][0]
                + b_ext[1] * abs_rot[row_idx][1]
                + b_ext[2] * abs_rot[row_idx][2];
            if trans[row_idx].abs() > ra + rb {
                return false;
            }
        }
        for col_idx in 0..3_usize {
            let ra: f32 = a_ext[0] * abs_rot[0][col_idx]
                + a_ext[1] * abs_rot[1][col_idx]
                + a_ext[2] * abs_rot[2][col_idx];
            let rb: f32 = b_ext[col_idx];
            let proj: f32 = trans[0] * rot[0][col_idx]
                + trans[1] * rot[1][col_idx]
                + trans[2] * rot[2][col_idx];
            if proj.abs() > ra + rb {
                return false;
            }
        }
        for row_idx in 0..3_usize {
            let r1: usize = (row_idx + 1) % 3;
            let r2: usize = (row_idx + 2) % 3;
            for col_idx in 0..3_usize {
                let c1: usize = (col_idx + 1) % 3;
                let c2: usize = (col_idx + 2) % 3;
                let ra: f32 = a_ext[r1] * abs_rot[r2][col_idx] + a_ext[r2] * abs_rot[r1][col_idx];
                let rb: f32 = b_ext[c1] * abs_rot[row_idx][c2] + b_ext[c2] * abs_rot[row_idx][c1];
                let proj: f32 = trans[r2] * rot[r1][col_idx] - trans[r1] * rot[r2][col_idx];
                if proj.abs() > ra + rb {
                    return false;
                }
            }
        }
        true
    }

    /// Computes a full 3D 15-axis Separating Axis Theorem contact manifold between two arbitrary oriented bounding boxes (`self` = `A`, `other` = `B`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Second oriented bounding box (`B`).
    ///
    /// # Returns
    ///
    /// - `Option<(Vec3, f32, Vec3)>` - `(unit_normal_b_to_a, penetration_m, world_contact_point)` when overlapping.
    #[must_use]
    pub fn intersect_oriented_box_3d(&self, other: &Self) -> Option<(Vec3, f32, Vec3)> {
        let a_axes: [Vec3; 3] = self.get_axes();
        let b_axes: [Vec3; 3] = other.get_axes();
        let a_ext: [f32; 3] = [
            self.get_half_extents().get_x(),
            self.get_half_extents().get_y(),
            self.get_half_extents().get_z(),
        ];
        let b_ext: [f32; 3] = [
            other.get_half_extents().get_x(),
            other.get_half_extents().get_y(),
            other.get_half_extents().get_z(),
        ];
        let delta_ba: Vec3 = self.get_center().sub(other.get_center());
        let mut best_pen: f32 = f32::INFINITY;
        let mut best_score: f32 = f32::INFINITY;
        let mut best_normal: Vec3 = Vec3::new(0.0, 1.0, 0.0);
        /// Tests a single candidate SAT separating axis between two OBBs and tracks minimum penetration.
        ///
        /// # Arguments
        ///
        /// - `(&[Vec3; 3], &[f32; 3], &[Vec3; 3], &[f32; 3], Vec3)` - Axes, half-extents, and center delta.
        /// - `(Vec3, f32)` - Candidate raw separating axis and cross-axis bias multiplier.
        /// - `(&mut f32, &mut f32, &mut Vec3)` - Best penetration, score, and normal outputs.
        ///
        /// # Returns
        ///
        /// - `bool` - `true` when boxes overlap on the tested axis.
        fn test_sat_axis(
            boxes: (&[Vec3; 3], &[f32; 3], &[Vec3; 3], &[f32; 3], Vec3),
            candidate: (Vec3, f32),
            best: (&mut f32, &mut f32, &mut Vec3),
        ) -> bool {
            let (a_axes, a_ext, b_axes, b_ext, delta_ba): (
                &[Vec3; 3],
                &[f32; 3],
                &[Vec3; 3],
                &[f32; 3],
                Vec3,
            ) = boxes;
            let (raw_axis, bias): (Vec3, f32) = candidate;
            let (best_pen_ref, best_score_ref, best_n_ref): (&mut f32, &mut f32, &mut Vec3) = best;
            let len_sq: f32 = raw_axis.length_sq();
            if len_sq < 1.0e-7 {
                return true;
            }
            let axis: Vec3 = raw_axis.scale(1.0 / len_sq.sqrt());
            let ra: f32 = a_ext[0] * a_axes[0].dot(axis).abs()
                + a_ext[1] * a_axes[1].dot(axis).abs()
                + a_ext[2] * a_axes[2].dot(axis).abs();
            let rb: f32 = b_ext[0] * b_axes[0].dot(axis).abs()
                + b_ext[1] * b_axes[1].dot(axis).abs()
                + b_ext[2] * b_axes[2].dot(axis).abs();
            let dist: f32 = delta_ba.dot(axis);
            let overlap: f32 = (ra + rb) - dist.abs();
            if overlap <= 1.0e-5 {
                return false;
            }
            let score: f32 = overlap * bias;
            if score < *best_score_ref {
                *best_score_ref = score;
                *best_pen_ref = overlap;
                *best_n_ref = if dist >= 0.0 { axis } else { axis.scale(-1.0) };
            }
            true
        }
        let sat_boxes: (&[Vec3; 3], &[f32; 3], &[Vec3; 3], &[f32; 3], Vec3) =
            (&a_axes, &a_ext, &b_axes, &b_ext, delta_ba);
        for axis in a_axes.iter().copied() {
            if !test_sat_axis(
                sat_boxes,
                (axis, 1.0),
                (&mut best_pen, &mut best_score, &mut best_normal),
            ) {
                return None;
            }
        }
        for axis in b_axes.iter().copied() {
            if !test_sat_axis(
                sat_boxes,
                (axis, 1.0),
                (&mut best_pen, &mut best_score, &mut best_normal),
            ) {
                return None;
            }
        }
        for ax in a_axes.iter().copied() {
            for bx in b_axes.iter().copied() {
                if !test_sat_axis(
                    sat_boxes,
                    (ax.cross(bx), 1.03),
                    (&mut best_pen, &mut best_score, &mut best_normal),
                ) {
                    return None;
                }
            }
        }
        let mut support_a: Vec3 = self.get_center();
        let mut support_b: Vec3 = other.get_center();
        for idx in 0..3usize {
            let dot_a: f32 = a_axes[idx].dot(best_normal);
            if dot_a.abs() >= 0.08 {
                let sign_a: f32 = if dot_a > 0.0 { -1.0 } else { 1.0 };
                support_a = support_a.add(a_axes[idx].scale(sign_a * a_ext[idx]));
            }
            let dot_b: f32 = b_axes[idx].dot(best_normal);
            if dot_b.abs() >= 0.08 {
                let sign_b: f32 = if dot_b > 0.0 { 1.0 } else { -1.0 };
                support_b = support_b.add(b_axes[idx].scale(sign_b * b_ext[idx]));
            }
        }
        let rel_b_on_a: Vec3 = support_b.sub(self.get_center());
        let clamped_b_in_a: Vec3 = self
            .get_center()
            .add(a_axes[0].scale(rel_b_on_a.dot(a_axes[0]).clamp(-a_ext[0], a_ext[0])))
            .add(a_axes[1].scale(rel_b_on_a.dot(a_axes[1]).clamp(-a_ext[1], a_ext[1])))
            .add(a_axes[2].scale(rel_b_on_a.dot(a_axes[2]).clamp(-a_ext[2], a_ext[2])));
        let rel_a_on_b: Vec3 = support_a.sub(other.get_center());
        let clamped_a_in_b: Vec3 = other
            .get_center()
            .add(b_axes[0].scale(rel_a_on_b.dot(b_axes[0]).clamp(-b_ext[0], b_ext[0])))
            .add(b_axes[1].scale(rel_a_on_b.dot(b_axes[1]).clamp(-b_ext[1], b_ext[1])))
            .add(b_axes[2].scale(rel_a_on_b.dot(b_axes[2]).clamp(-b_ext[2], b_ext[2])));
        let contact: Vec3 = clamped_b_in_a.add(clamped_a_in_b).scale(0.5);
        Some((best_normal, best_pen, contact))
    }

    /// Computes the four horizontal XZ corner coordinates of an oriented box centered at `center`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Box center position.
    /// - `(f32, f32)` - Normalized horizontal local X axis `(ux, uz)`.
    /// - `(f32, f32)` - Normalized horizontal local Z axis `(vx, vz)`.
    /// - `(f32, f32)` - Positive horizontal half-extents `(hx, hz)`.
    ///
    /// # Returns
    ///
    /// - `[(f32, f32); 4]` - Four world-space XZ corners of the box.
    #[inline]
    #[must_use]
    fn xz_corners(
        center: Vec3,
        u_vec: (f32, f32),
        v_vec: (f32, f32),
        half_xz: (f32, f32),
    ) -> [(f32, f32); 4] {
        let cx: f32 = center.get_x();
        let cz: f32 = center.get_z();
        let (hx, hz): (f32, f32) = half_xz;
        [
            (
                cx + u_vec.0 * hx + v_vec.0 * hz,
                cz + u_vec.1 * hx + v_vec.1 * hz,
            ),
            (
                cx + u_vec.0 * hx - v_vec.0 * hz,
                cz + u_vec.1 * hx - v_vec.1 * hz,
            ),
            (
                cx - u_vec.0 * hx + v_vec.0 * hz,
                cz - u_vec.1 * hx + v_vec.1 * hz,
            ),
            (
                cx - u_vec.0 * hx - v_vec.0 * hz,
                cz - u_vec.1 * hx - v_vec.1 * hz,
            ),
        ]
    }

    /// Computes an exact horizontal XZ Separating Axis Theorem contact manifold between two world-space `OrientedBox3D` vehicle volumes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Second oriented bounding box (`B`).
    ///
    /// # Returns
    ///
    /// - `Option<(Vec3, f32, Vec3)>` - `(unit_normal_b_to_a, penetration_m, world_contact_point)` when overlapping vertically and horizontally.
    #[must_use]
    pub fn intersect_oriented_box_xz(&self, other: &Self) -> Option<(Vec3, f32, Vec3)> {
        let a_bounds: AxisAlignedBox3D = self.to_world_bounds();
        let b_bounds: AxisAlignedBox3D = other.to_world_bounds();
        if a_bounds.get_max().get_y() <= b_bounds.get_min().get_y()
            || b_bounds.get_max().get_y() <= a_bounds.get_min().get_y()
        {
            return None;
        }
        let norm_xz: fn(Vec3, (f32, f32)) -> (f32, f32) =
            |axis: Vec3, fallback: (f32, f32)| -> (f32, f32) {
                let len: f32 = (axis.get_x() * axis.get_x() + axis.get_z() * axis.get_z()).sqrt();
                if len > 1.0e-5 {
                    (axis.get_x() / len, axis.get_z() / len)
                } else {
                    fallback
                }
            };
        let a_axes: [Vec3; 3] = self.get_axes();
        let b_axes: [Vec3; 3] = other.get_axes();
        let ua: (f32, f32) = norm_xz(a_axes[0], (1.0, 0.0));
        let va: (f32, f32) = norm_xz(a_axes[2], (0.0, 1.0));
        let ub: (f32, f32) = norm_xz(b_axes[0], (1.0, 0.0));
        let vb: (f32, f32) = norm_xz(b_axes[2], (0.0, 1.0));
        let hxa: f32 = self.get_half_extents().get_x();
        let hza: f32 = self.get_half_extents().get_z();
        let hxb: f32 = other.get_half_extents().get_x();
        let hzb: f32 = other.get_half_extents().get_z();
        let ca: Vec3 = self.get_center();
        let cb: Vec3 = other.get_center();
        let dx: f32 = ca.get_x() - cb.get_x();
        let dz: f32 = ca.get_z() - cb.get_z();
        let sat_axes: [(f32, f32); 4] = [ua, va, ub, vb];
        let mut best_pen: f32 = f32::INFINITY;
        let mut best_nx: f32 = 1.0;
        let mut best_nz: f32 = 0.0;
        let mut best_idx: usize = 0;
        for (axis_idx, &(ax, az)) in sat_axes.iter().enumerate() {
            let ra: f32 = hxa * (ua.0 * ax + ua.1 * az).abs() + hza * (va.0 * ax + va.1 * az).abs();
            let rb: f32 = hxb * (ub.0 * ax + ub.1 * az).abs() + hzb * (vb.0 * ax + vb.1 * az).abs();
            let center_proj: f32 = dx * ax + dz * az;
            let overlap: f32 = (ra + rb) - center_proj.abs();
            if overlap <= 1.0e-5 {
                return None;
            }
            if overlap < best_pen {
                best_pen = overlap;
                let sign: f32 = if center_proj >= 0.0 { 1.0 } else { -1.0 };
                best_nx = ax * sign;
                best_nz = az * sign;
                best_idx = axis_idx;
            }
        }
        let (inc_corners, dir_x, dir_z): ([(f32, f32); 4], f32, f32) = if best_idx < 2 {
            (Self::xz_corners(cb, ub, vb, (hxb, hzb)), best_nx, best_nz)
        } else {
            (Self::xz_corners(ca, ua, va, (hxa, hza)), -best_nx, -best_nz)
        };
        let mut max_proj: f32 = f32::NEG_INFINITY;
        for &(px, pz) in inc_corners.iter() {
            let proj: f32 = px * dir_x + pz * dir_z;
            if proj > max_proj {
                max_proj = proj;
            }
        }
        let mut sum_x: f32 = 0.0;
        let mut sum_z: f32 = 0.0;
        let mut count: f32 = 0.0;
        for &(px, pz) in inc_corners.iter() {
            let proj: f32 = px * dir_x + pz * dir_z;
            if proj >= max_proj - 0.08 {
                sum_x += px;
                sum_z += pz;
                count += 1.0;
            }
        }
        let inv_cnt: f32 = if count > 0.0 { 1.0 / count } else { 1.0 };
        let contact_y: f32 = (ca.get_y() + cb.get_y()) * 0.5;
        let contact: Vec3 = Vec3::new(sum_x * inv_cnt, contact_y, sum_z * inv_cnt);
        Some((Vec3::new(best_nx, 0.0, best_nz), best_pen, contact))
    }
}

/// Default full-tank stationary player chassis dynamics state.
impl Default for PlayerVehiclePhysics3D {
    /// Initializes a stationary player vehicle with a full nitro boost tank.
    ///
    /// # Returns
    ///
    /// - `Self` - Stationary `PlayerVehiclePhysics3D` with `boost_charge = 1.0`.
    fn default() -> Self {
        Self {
            vel: Vec3::zero(),
            yaw_rate: 0.0,
            body_roll_rad: 0.0,
            body_pitch_rad: 0.0,
            boost_active: false,
            boost_charge: 1.0,
            boost_spool: 0.0,
            engine_rpm_norm: 0.14,
            active_gear: 1,
            prev_throttle: 0.0,
            backfire_timer: 0.0,
            drift_active: false,
            drift_slip_angle: 0.0,
            drift_duration: 0.0,
            drift_peak_slip: 0.0,
            camera_fov_boost: 0.0,
            camera_shake: 0.0,
            wheel_spin_rad: 0.0,
            front_steer_rad: 0.0,
            water_fold_t: 0.0,
            on_water: false,
        }
    }
}

/// Constructors and navigation route helpers for dynamic rigid-body `NpcVehicle3D` units.
impl NpcVehicle3D {
    /// Creates a rigid-body NPC vehicle initially cruising along the 962m boulevard loop with full freedom to be knocked off-road.
    ///
    /// # Arguments
    ///
    /// - `usize` - Owning scene object index.
    /// - `f32` - Initial loop centerline arc progress in meters.
    /// - `f32` - Initial lateral lane offset in meters.
    /// - `f32` - Signed cruising speed in meters per second.
    /// - `f32` - Initial facing yaw in radians.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized boulevard-cruising rigid-body NPC vehicle.
    #[must_use]
    pub(crate) fn new_boulevard(
        object_index: usize,
        start_s: f32,
        lane_u: f32,
        signed_speed_mps: f32,
        face_yaw: f32,
    ) -> Self {
        let dir: f32 = if signed_speed_mps >= 0.0 { 1.0 } else { -1.0 };
        let speed: f32 = signed_speed_mps.abs();
        let fwd: Vec3 = Vec3::new(-face_yaw.sin(), 0.0, -face_yaw.cos());
        let (target_pos, _): (Vec3, f32) = World3D::loop_pose_at(start_s + dir * 10.0, lane_u);
        Self {
            object_index,
            vel: fwd.scale(speed),
            yaw_rate: 0.0,
            mass: VEHICLE_NPC_MASS_KG,
            cruise_speed: speed,
            recovery_timer: 0.0,
            free_roam_mode: false,
            loop_arc_s: start_s,
            loop_lane_u: lane_u,
            loop_dir: dir,
            nav_target: target_pos,
            waypoint_idx: 0,
            route_id: 0,
            stuck_timer: 0.0,
            unstick_timer: 0.0,
            unstick_steer: 1.0,
            escape_heading: face_yaw,
            escape_timer: 0.0,
            lane_avoid_offset: 0.0,
            last_wall_normal_x: 0.0,
            last_wall_normal_z: 0.0,
            wheel_spin_rad: 0.0,
            front_steer_rad: 0.0,
            wheel_object_indices: [None; 4],
            vehicle_kind: SculptedVehicleKind::NpcSedan,
        }
    }

    /// Creates an unrestricted off-road free-roaming rigid-body NPC vehicle navigating open city plazas and courtyards.
    ///
    /// # Arguments
    ///
    /// - `usize` - Owning scene object index.
    /// - `u8` - Assigned open-city waypoint route identifier.
    /// - `usize` - Starting waypoint index along the route.
    /// - `f32` - Target cruising speed in meters per second.
    /// - `f32` - Initial facing yaw in radians.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized off-road free-roaming rigid-body NPC vehicle.
    #[must_use]
    pub(crate) fn new_free_roam(
        object_index: usize,
        route_id: u8,
        waypoint_idx: usize,
        cruise_speed: f32,
        face_yaw: f32,
    ) -> Self {
        let waypoints: &[(f32, f32)] = Self::route_waypoints(route_id);
        let safe_idx: usize = waypoint_idx % waypoints.len();
        let (tx, tz): (f32, f32) = waypoints[safe_idx];
        let fwd: Vec3 = Vec3::new(-face_yaw.sin(), 0.0, -face_yaw.cos());
        Self {
            object_index,
            vel: fwd.scale(cruise_speed),
            yaw_rate: 0.0,
            mass: VEHICLE_NPC_MASS_KG,
            cruise_speed,
            recovery_timer: 0.0,
            free_roam_mode: true,
            loop_arc_s: 0.0,
            loop_lane_u: 0.0,
            loop_dir: 1.0,
            nav_target: Vec3::new(tx, 0.0, tz),
            waypoint_idx: safe_idx,
            route_id,
            stuck_timer: 0.0,
            unstick_timer: 0.0,
            unstick_steer: 1.0,
            escape_heading: face_yaw,
            escape_timer: 0.0,
            lane_avoid_offset: 0.0,
            last_wall_normal_x: 0.0,
            last_wall_normal_z: 0.0,
            wheel_spin_rad: 0.0,
            front_steer_rad: 0.0,
            wheel_object_indices: [None; 4],
            vehicle_kind: SculptedVehicleKind::NpcSedan,
        }
    }

    /// Returns the static open-city off-road waypoint slice for `route_id`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Open-city route identifier (`0..=2`).
    ///
    /// # Returns
    ///
    /// - `&'static [(f32, f32)]` - Ordered `(x, z)` waypoints outside the asphalt road.
    #[must_use]
    pub(crate) fn route_waypoints(route_id: u8) -> &'static [(f32, f32)] {
        match route_id {
            1 => &NPC_OUTER_PLAZA_WAYPOINTS,
            2 => &NPC_COURTYARD_CROSS_WAYPOINTS,
            _ => &NPC_INNER_PLAZA_WAYPOINTS,
        }
    }

    /// Selects the closest off-road open-city route and waypoint to `pos` so knocked NPCs smoothly resume roaming without ever snapping back to a road lane.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Current world-space vehicle position.
    ///
    /// # Returns
    ///
    /// - `(u8, usize, Vec3)` - `(route_id, waypoint_idx, waypoint_pos)`.
    #[must_use]
    pub(crate) fn nearest_open_waypoint(pos: Vec3) -> (u8, usize, Vec3) {
        let mut best_route: u8 = 0;
        let mut best_idx: usize = 0;
        let mut best_pos: Vec3 = Vec3::new(
            NPC_INNER_PLAZA_WAYPOINTS[0].0,
            0.0,
            NPC_INNER_PLAZA_WAYPOINTS[0].1,
        );
        let mut best_dist_sq: f32 = f32::INFINITY;
        for route_id in 0..3_u8 {
            let pts: &[(f32, f32)] = Self::route_waypoints(route_id);
            for (idx, &(wx, wz)) in pts.iter().enumerate() {
                let dx: f32 = wx - pos.get_x();
                let dz: f32 = wz - pos.get_z();
                let dist_sq: f32 = dx * dx + dz * dz;
                if dist_sq > 25.0 && dist_sq < best_dist_sq {
                    best_dist_sq = dist_sq;
                    best_route = route_id;
                    best_idx = idx;
                    best_pos = Vec3::new(wx, 0.0, wz);
                }
            }
        }
        (best_route, best_idx, best_pos)
    }
}

/// Conversion and label helpers for `CameraMode3D`.
impl CameraMode3D {
    /// Converts a numeric mode index (`0..=10`) into a typed `CameraMode3D`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Numeric camera mode index.
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `CameraMode3D`.
    #[must_use]
    pub const fn from_u8(index: u8) -> Self {
        match index {
            1 => Self::Hood,
            2 => Self::Orbit,
            3 => Self::Aerial,
            4 => Self::FreeFly,
            5 => Self::CinematicDolly,
            6 => Self::Cockpit,
            7 => Self::CitySkylinePanorama,
            8 => Self::CityRiverfrontBridge,
            9 => Self::CityDowntownIntersection,
            10 => Self::CityAerialDroneOrbit,
            _ => Self::Chase,
        }
    }

    /// Converts this `CameraMode3D` into its stable numeric index (`0..=10`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Camera mode variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric mode index.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::Chase => 0,
            Self::Hood => 1,
            Self::Orbit => 2,
            Self::Aerial => 3,
            Self::FreeFly => 4,
            Self::CinematicDolly => 5,
            Self::Cockpit => 6,
            Self::CitySkylinePanorama => 7,
            Self::CityRiverfrontBridge => 8,
            Self::CityDowntownIntersection => 9,
            Self::CityAerialDroneOrbit => 10,
        }
    }

    /// Returns `true` when this camera mode is a world/city viewpoint rather than a vehicle-mounted angle.
    ///
    /// # Arguments
    ///
    /// - `Self` - Camera mode variant.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for city panorama, riverfront, downtown street, or aerial drone views.
    #[must_use]
    pub const fn is_city_camera(self) -> bool {
        matches!(
            self,
            Self::CitySkylinePanorama
                | Self::CityRiverfrontBridge
                | Self::CityDowntownIntersection
                | Self::CityAerialDroneOrbit
        )
    }

    /// Returns the concise human-readable English display label for this camera angle.
    ///
    /// # Arguments
    ///
    /// - `Self` - Camera mode variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Human-readable camera label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Chase => CAMERA_LABEL_CHASE,
            Self::Hood => CAMERA_LABEL_HOOD,
            Self::Cockpit => CAMERA_LABEL_COCKPIT,
            Self::Orbit => CAMERA_LABEL_ORBIT,
            Self::Aerial => CAMERA_LABEL_AERIAL,
            Self::FreeFly => CAMERA_LABEL_FREE_FLY,
            Self::CinematicDolly => CAMERA_LABEL_CINEMATIC_DOLLY,
            Self::CitySkylinePanorama => CAMERA_LABEL_CITY_SKYLINE,
            Self::CityRiverfrontBridge => CAMERA_LABEL_CITY_RIVERFRONT,
            Self::CityDowntownIntersection => CAMERA_LABEL_CITY_DOWNTOWN,
            Self::CityAerialDroneOrbit => CAMERA_LABEL_CITY_DRONE,
        }
    }
}

/// Conversion, hour, and display helpers for `TimeOfDayPreset3D`.
impl TimeOfDayPreset3D {
    /// Converts a numeric index (`0..=3`) into a typed `TimeOfDayPreset3D`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Time-of-day preset index (`0=MorningSunrise, 1=BrightNoon, 2=GoldenSunset, 3=NeonMidnight`).
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `TimeOfDayPreset3D`.
    #[must_use]
    pub const fn from_u8(index: u8) -> Self {
        match index {
            0 => Self::MorningSunrise,
            1 => Self::BrightNoon,
            3 => Self::NeonMidnight,
            _ => Self::GoldenSunset,
        }
    }

    /// Converts this `TimeOfDayPreset3D` into its stable numeric index (`0..=3`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Time-of-day preset variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric index.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::MorningSunrise => 0,
            Self::BrightNoon => 1,
            Self::GoldenSunset => 2,
            Self::NeonMidnight => 3,
        }
    }

    /// Advances to the next time-of-day preset in cyclical order (`MorningSunrise -> BrightNoon -> GoldenSunset -> NeonMidnight`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Current time-of-day preset.
    ///
    /// # Returns
    ///
    /// - `Self` - Next time-of-day preset.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::MorningSunrise => Self::BrightNoon,
            Self::BrightNoon => Self::GoldenSunset,
            Self::GoldenSunset => Self::NeonMidnight,
            Self::NeonMidnight => Self::MorningSunrise,
        }
    }

    /// Returns the representative 24-hour clock hour for this preset.
    ///
    /// # Arguments
    ///
    /// - `Self` - Time-of-day preset variant.
    ///
    /// # Returns
    ///
    /// - `f32` - Hour of day in `[0.0, 24.0]`.
    #[must_use]
    pub const fn hour(self) -> f32 {
        match self {
            Self::MorningSunrise => ATMOSPHERE_HOUR_SUNRISE,
            Self::BrightNoon => ATMOSPHERE_HOUR_NOON,
            Self::GoldenSunset => ATMOSPHERE_HOUR_SUNSET,
            Self::NeonMidnight => ATMOSPHERE_HOUR_MIDNIGHT,
        }
    }

    /// Returns the concise human-readable English display label for this time-of-day preset.
    ///
    /// # Arguments
    ///
    /// - `Self` - Time-of-day preset variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MorningSunrise => TIME_LABEL_MORNING_SUNRISE,
            Self::BrightNoon => TIME_LABEL_BRIGHT_NOON,
            Self::GoldenSunset => TIME_LABEL_GOLDEN_SUNSET,
            Self::NeonMidnight => TIME_LABEL_NEON_MIDNIGHT,
        }
    }
}

/// Conversion, physical fog/wetness, and display helpers for `WeatherPreset3D`.
impl WeatherPreset3D {
    /// Converts a numeric index (`0..=3`) into a typed `WeatherPreset3D`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Weather preset index (`0=ClearSunny, 1=PartlyCloudy, 2=MistyFog, 3=Rainstorm`).
    ///
    /// # Returns
    ///
    /// - `Self` - Corresponding `WeatherPreset3D`.
    #[must_use]
    pub const fn from_u8(index: u8) -> Self {
        match index {
            1 => Self::PartlyCloudy,
            2 => Self::MistyFog,
            3 => Self::Rainstorm,
            _ => Self::ClearSunny,
        }
    }

    /// Converts this `WeatherPreset3D` into its stable numeric index (`0..=3`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Weather preset variant.
    ///
    /// # Returns
    ///
    /// - `u8` - Numeric index.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        match self {
            Self::ClearSunny => 0,
            Self::PartlyCloudy => 1,
            Self::MistyFog => 2,
            Self::Rainstorm => 3,
        }
    }

    /// Advances to the next weather preset in cyclical order (`ClearSunny -> PartlyCloudy -> MistyFog -> Rainstorm`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Current weather preset.
    ///
    /// # Returns
    ///
    /// - `Self` - Next weather preset.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::ClearSunny => Self::PartlyCloudy,
            Self::PartlyCloudy => Self::MistyFog,
            Self::MistyFog => Self::Rainstorm,
            Self::Rainstorm => Self::ClearSunny,
        }
    }

    /// Returns whether this weather condition produces wet reflective specular sheen on road asphalt.
    ///
    /// # Arguments
    ///
    /// - `Self` - Weather preset variant.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for damp fog and rainstorm conditions.
    #[must_use]
    pub const fn is_wet_asphalt(self) -> bool {
        matches!(self, Self::MistyFog | Self::Rainstorm)
    }

    /// Returns the base exponential atmospheric fog density for this weather condition.
    ///
    /// # Arguments
    ///
    /// - `Self` - Weather preset variant.
    ///
    /// # Returns
    ///
    /// - `f32` - Exponential fog density coefficient.
    #[must_use]
    pub const fn base_fog_density(self) -> f32 {
        match self {
            Self::ClearSunny => 0.0022,
            Self::PartlyCloudy => 0.0038,
            Self::MistyFog => 0.0145,
            Self::Rainstorm => 0.0086,
        }
    }

    /// Returns the concise human-readable English display label for this weather preset.
    ///
    /// # Arguments
    ///
    /// - `Self` - Weather preset variant.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::ClearSunny => WEATHER_LABEL_CLEAR_SUNNY,
            Self::PartlyCloudy => WEATHER_LABEL_PARTLY_CLOUDY,
            Self::MistyFog => WEATHER_LABEL_MISTY_FOG,
            Self::Rainstorm => WEATHER_LABEL_RAINSTORM,
        }
    }
}

/// Fluent builder helpers for `SpawnObjectDesc`.
impl SpawnObjectDesc {
    /// Creates an object spawn descriptor with identity transform, default PBR material, and BVH ray tracing enabled.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable object label.
    /// - `usize` - Registered mesh identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready spawn descriptor.
    #[must_use]
    pub fn new(name: &str, mesh_id: usize) -> Self {
        Self {
            name: name.to_string(),
            mesh_id,
            transform: Transform3D::default(),
            material: PbrMaterial::default(),
            ray_trace_caster: true,
            solid_collider: true,
            spin_speed: 0.0,
            is_dynamic: false,
        }
    }

    /// Sets continuous Y-axis spin speed in radians per second.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `f32` - Spin speed in radians/sec.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_spin(mut self, spin_speed: f32) -> Self {
        self.set_spin_speed(spin_speed);
        if spin_speed.abs() > 0.001 {
            self.set_is_dynamic(true);
        }
        self
    }
}

/// Fluent builder helpers for `ImportModelDesc`.
impl ImportModelDesc {
    /// Creates an external model import descriptor with identity transform and default PBR fallback material.
    ///
    /// # Arguments
    ///
    /// - `ModelFormat` - Interchange format (`Obj` or `GltfJson`).
    /// - `&str` - Raw model source text.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready import descriptor.
    #[must_use]
    pub fn new(format: ModelFormat, source: &str) -> Self {
        Self {
            format,
            source: source.to_string(),
            transform: Transform3D::default(),
            fallback_material: PbrMaterial::default(),
            spin_speed: 0.0,
        }
    }
}

/// Dynamic Time-of-Day sun and atmospheric sky lighting for `DirectionalLight3D`.
impl DirectionalLight3D {
    /// Computes physically inspired sun direction, sun color, and sky colors for `hour` in `[0.0, 24.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Hour of day (`6.0` dawn, `12.0` noon, `17.5` golden sunset, `22.0` neon night).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated atmospheric directional light.
    #[must_use]
    pub fn from_time_of_day(hour: f32) -> Self {
        let height_val: f32 = hour.rem_euclid(24.0);
        let elev_angle: f32 = ((height_val - 6.0) / 12.0 * PI).clamp(-0.35, 3.49);
        let sun_y: f32 = elev_angle.sin();
        let sun_x: f32 = elev_angle.cos();
        let dir: Vec3 = Vec3::new(-sun_x * 0.62, sun_y.max(0.22), -0.78).normalize();
        if (7.5..=16.5).contains(&height_val) {
            Self {
                direction: dir,
                color: Vec3::new(2.35, 2.18, 1.96),
                sky_zenith: Vec3::new(0.08, 0.24, 0.64),
                sky_horizon: Vec3::new(0.46, 0.66, 0.88),
                time_of_day: height_val,
            }
        } else if (5.5..7.5).contains(&height_val) || (16.5..19.5).contains(&height_val) {
            Self {
                direction: Vec3::new(-0.14, 0.165, -0.976).normalize(),
                color: Vec3::new(2.85, 1.42, 0.66),
                sky_zenith: Vec3::new(0.028, 0.038, 0.155),
                sky_horizon: Vec3::new(0.62, 0.24, 0.22),
                time_of_day: height_val,
            }
        } else {
            Self {
                direction: Vec3::new(-0.36, 0.56, -0.74).normalize(),
                color: Vec3::new(0.16, 0.20, 0.28),
                sky_zenith: Vec3::new(0.004, 0.006, 0.012),
                sky_horizon: Vec3::new(0.014, 0.019, 0.030),
                time_of_day: height_val,
            }
        }
    }
}

/// Default golden-sunset directional light.
impl Default for DirectionalLight3D {
    /// Creates a golden-hour sunset sun configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Sunset `DirectionalLight3D`.
    fn default() -> Self {
        Self::from_time_of_day(17.2)
    }
}

/// Default empty 3D open world.
impl Default for World3D {
    /// Creates an empty `World3D` with 64m chunk streaming enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty `World3D`.
    fn default() -> Self {
        Self {
            mesh_library: Arc::new(Vec::new()),
            objects: Vec::new(),
            camera: Camera3D::default(),
            sun: DirectionalLight3D::default(),
            bvh: Arc::new(Bvh3D::default()),
            dynamic_bvh: Arc::new(Bvh3D::default()),
            mesh_local_bvhs: Arc::new(Vec::new()),
            dynamic_instances: Vec::new(),
            dynamic_instances_bounds: AxisAlignedBox3D::empty(),
            dynamic_instances_synced_rev: u64::MAX,
            dynamic_instances_topology_sig: (u64::MAX, usize::MAX),
            ground_play_bounds_cache: None,
            ground_play_bounds_sig: (u64::MAX, usize::MAX),
            bvh_dirty: true,
            dynamic_bvh_dirty: true,
            dynamic_topology_dirty: true,
            static_bvh_rebuilds: 0,
            dynamic_bvh_refits: 0,
            dynamic_bvh_rebuilds: 0,
            world_revision: 1,
            materials_revision: NEXT_GPU_PBR_MATERIALS_REVISION.fetch_add(1, Ordering::Relaxed),
            lights_revision: NEXT_GPU_PBR_LIGHTS_REVISION.fetch_add(1, Ordering::Relaxed),
            sim_tick: 0,
            dynamic_tris_scratch: Vec::new(),
            chunk_size: 64.0,
            player_vehicle_index: None,
            hero_vehicle_style: HeroVehicleStyle::AventadorV12,
            hero_vehicle_meshes: [None, None],
            hero_cockpit_meshes: [None, None],
            hero_wheel_meshes: [None, None],
            player_wheel_objects: [None; 4],
            imported_model_count: 0,
            camera_mode: 0,
            last_car_camera_mode: CameraMode3D::Chase,
            camera_orbit_rad: 0.4,
            point_lights: Vec::new(),
            spot_lights: Vec::new(),
            niagara: NiagaraSystem3D::default(),
            atmosphere_preset: 0,
            time_of_day_preset: TimeOfDayPreset3D::GoldenSunset,
            weather_preset: WeatherPreset3D::ClearSunny,
            wet_asphalt: false,
            weather_fog_density: WeatherPreset3D::ClearSunny.base_fog_density(),
            weather_ambient_strength: 0.34,
            weather_exposure: 1.15,
            exhaust_flame_objects: [None; EXHAUST_TOTAL_FLAME_OBJECTS],
            exhaust_flame_visible: [false; EXHAUST_TOTAL_FLAME_OBJECTS],
            exhaust_light_index: None,
            road_ground_object_index: None,
            traffic_vehicles: Vec::new(),
            player_physics: PlayerVehiclePhysics3D::default(),
            world_time_secs: 0.0,
            scene_graph: SceneGraph3D::default(),
            principled_materials: Vec::new(),
            textures: Vec::new(),
            skins: Vec::new(),
            animation_mixer: AnimationMixer3D::default(),
            environment_ibl: None,
            area_lights: Vec::new(),
            scene_cameras: Vec::new(),
            active_scene_camera: None,
            node_object_map: Vec::new(),
            skin_scratch: SkinPaletteScratch3D::default(),
            deformed_meshes: Vec::new(),
            use_agx_tonemap: false,
            gpu_pass_scratch: World3dGpuPassScratch::default(),
            pbr_pass_scratch: World3dPbrPassScratch::default(),
            city_ecosystem: CityEcosystemState3D::default(),
            static_collider_grid: Arc::new(StaticColliderGrid3D::default()),
            static_object_revision: 1,
            rain_roof_cache_revision: 0,
            rain_roof_cache_object_count: 0,
            cached_rain_roofs: Arc::new(Vec::new()),
            rain_roof_cache_rebuilds: 0,
        }
    }
}

/// Open-world construction, model importing, BVH rebuild, and live vehicle/camera simulation for `World3D`.
impl World3D {
    /// Returns a direct reference to the shared copy-on-write LOD mesh library with zero per-item indirection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `&Vec<MeshLodChain>` - Registered LOD mesh chains indexed by `mesh_id`.
    #[inline]
    #[must_use]
    pub fn get_mesh_library(&self) -> &Vec<MeshLodChain> {
        let Self { mesh_library, .. } = self;
        mesh_library.as_ref()
    }

    /// Returns a mutable reference to the LOD mesh library, cloning on write only if shared across worlds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<MeshLodChain>` - Unique mutable mesh library.
    #[inline]
    pub fn get_mut_mesh_library(&mut self) -> &mut Vec<MeshLodChain> {
        let Self { mesh_library, .. } = self;
        Arc::make_mut(mesh_library)
    }

    /// Replaces the entire LOD mesh library with a newly allocated shared vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Vec<MeshLodChain>` - Replacement mesh library.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Updated world reference.
    #[inline]
    pub fn set_mesh_library(&mut self, next_mesh_library: Vec<MeshLodChain>) -> &mut Self {
        let Self { mesh_library, .. } = self;
        *mesh_library = Arc::new(next_mesh_library);
        self
    }

    /// Returns a direct flat `&Bvh3D` reference to the static scene BVH (zero per-ray `Arc` indirection).
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `&Bvh3D` - Static scene acceleration structure.
    #[inline]
    #[must_use]
    pub fn get_bvh(&self) -> &Bvh3D {
        let Self { bvh, .. } = self;
        bvh.as_ref()
    }

    /// Returns a mutable reference to the static scene BVH, cloning on write only if shared.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Bvh3D` - Unique mutable static scene BVH.
    #[inline]
    pub fn get_mut_bvh(&mut self) -> &mut Bvh3D {
        let Self { bvh, .. } = self;
        Arc::make_mut(bvh)
    }

    /// Replaces the static scene BVH with a newly built acceleration structure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Bvh3D` - Newly constructed static BVH.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Updated world reference.
    #[inline]
    pub fn set_bvh(&mut self, next_bvh: Bvh3D) -> &mut Self {
        let Self { bvh, .. } = self;
        *bvh = Arc::new(next_bvh);
        self
    }

    /// Returns a direct flat `&Bvh3D` reference to the dynamic scene BVH (zero per-ray `Arc` indirection).
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `&Bvh3D` - Dynamic scene acceleration structure.
    #[inline]
    #[must_use]
    pub fn get_dynamic_bvh(&self) -> &Bvh3D {
        let Self { dynamic_bvh, .. } = self;
        dynamic_bvh.as_ref()
    }

    /// Returns a mutable reference to the dynamic scene BVH, cloning on write only if shared.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Bvh3D` - Unique mutable dynamic scene BVH.
    #[inline]
    pub fn get_mut_dynamic_bvh(&mut self) -> &mut Bvh3D {
        let Self { dynamic_bvh, .. } = self;
        Arc::make_mut(dynamic_bvh)
    }

    /// Replaces the dynamic scene BVH with a newly built acceleration structure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Bvh3D` - Newly constructed dynamic BVH.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Updated world reference.
    #[inline]
    pub fn set_dynamic_bvh(&mut self, next_bvh: Bvh3D) -> &mut Self {
        let Self { dynamic_bvh, .. } = self;
        *dynamic_bvh = Arc::new(next_bvh);
        self
    }

    /// Registers a `MeshLodChain` in the instancing library and returns its `mesh_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `MeshLodChain` - Multi-level LOD mesh chain.
    ///
    /// # Returns
    ///
    /// - `usize` - Assigned `mesh_id`.
    pub fn register_mesh(&mut self, chain: MeshLodChain) -> usize {
        let id: usize = self.get_mesh_library().len();
        self.get_mut_mesh_library().push(chain);
        id
    }

    /// Spawns an instanced `SceneObject3D` referencing `mesh_id` into its spatial world chunk.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `&str` - Object name.
    /// - `usize` - Registered `mesh_id`.
    /// - `Transform3D` - World transform.
    /// - `PbrMaterial` - Surface PBR material.
    /// - `bool` - Whether this object participates in BVH ray tracing.
    ///
    /// # Returns
    ///
    /// - `usize` - Index of the spawned `SceneObject3D`.
    pub fn spawn_object(
        &mut self,
        name: &str,
        mesh_id: usize,
        transform: Transform3D,
        material: PbrMaterial,
        ray_trace_caster: bool,
    ) -> usize {
        let local_bounds: AxisAlignedBox3D = self
            .get_mesh_library()
            .get(mesh_id)
            .and_then(|char_item: &MeshLodChain| char_item.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)));
        let world_bounds: AxisAlignedBox3D = transform.transform_bounds(local_bounds);
        let cs: f32 = self.get_chunk_size().max(8.0);
        let pos: Vec3 = transform.get_position();
        let chunk_coord: (i32, i32) = (
            (pos.get_x() / cs).floor() as i32,
            (pos.get_z() / cs).floor() as i32,
        );
        let idx: usize = self.get_objects().len();
        self.get_mut_objects().push(SceneObject3D {
            name: name.to_string(),
            mesh_id,
            transform,
            material,
            world_bounds,
            chunk_coord,
            ray_trace_caster,
            solid_collider: ray_trace_caster,
            spin_speed: 0.0,
            is_dynamic: false,
            teleport_epoch: 0,
            node_id: None,
            principled_material_id: None,
            skin_id: None,
        });
        let Self {
            deformed_meshes, ..
        } = self;
        deformed_meshes.push(None);
        if ray_trace_caster {
            self.set_bvh_dirty(true);
        }
        self.bump_static_object_revision();
        self.bump_world_revision();
        idx
    }

    /// Increments the static-object revision counter so static spatial caches such as rain roof occluders invalidate cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    fn bump_static_object_revision(&mut self) {
        let Self {
            static_object_revision,
            ..
        } = self;
        *static_object_revision = static_object_revision.wrapping_add(1);
    }

    /// Returns the shared cached list of static rain roof occluders, rebuilding only when static world revision or object count changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    ///
    /// # Returns
    ///
    /// - `Arc<Vec<AxisAlignedBox3D>>` - Shared cached overhead rain occluder AABBs.
    pub fn ensure_rain_roof_cache(&mut self) -> Arc<Vec<AxisAlignedBox3D>> {
        let obj_count: usize = self.get_objects().len();
        let cur_rev: u64 = self.get_static_object_revision();
        let cache_hit: bool = {
            let Self {
                rain_roof_cache_revision,
                rain_roof_cache_object_count,
                ..
            } = self;
            *rain_roof_cache_revision == cur_rev && *rain_roof_cache_object_count == obj_count
        };
        if !cache_hit {
            let rebuilt: Arc<Vec<AxisAlignedBox3D>> = Arc::new(self.collect_rain_roof_occluders());
            let Self {
                rain_roof_cache_revision,
                rain_roof_cache_object_count,
                cached_rain_roofs,
                rain_roof_cache_rebuilds,
                ..
            } = self;
            *cached_rain_roofs = rebuilt;
            *rain_roof_cache_revision = cur_rev;
            *rain_roof_cache_object_count = obj_count;
            *rain_roof_cache_rebuilds = rain_roof_cache_rebuilds.saturating_add(1);
        }
        let Self {
            cached_rain_roofs, ..
        } = self;
        Arc::clone(cached_rain_roofs)
    }

    /// Increments the 3D world revision counter so 3D render caches invalidate independently of UI HUD updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    pub fn bump_world_revision(&mut self) {
        let next: u64 = self.get_world_revision().wrapping_add(1);
        self.set_world_revision(next);
    }

    /// Marks object `obj_idx` as solid or pass-through for real-mesh vehicle collision checks without altering BVH raytracing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `usize` - Target object index in `objects`.
    /// - `bool` - `true` when vehicles must collide with this object's real triangles.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `obj_idx` existed.
    pub fn set_object_collidable(&mut self, obj_idx: usize, solid_collider: bool) -> bool {
        if let Some(obj) = self.get_mut_objects().get_mut(obj_idx) {
            obj.set_solid_collider(solid_collider);
            true
        } else {
            false
        }
    }

    /// Marks object `obj_idx` as static or dynamic, routing its triangles between the static BVH and incrementally refitted dynamic BVH.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `usize` - Target object index in `objects`.
    /// - `bool` - `true` for dynamic BVH routing, `false` for static BVH routing.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `obj_idx` existed and was updated.
    pub fn set_object_dynamic(&mut self, obj_idx: usize, is_dynamic: bool) -> bool {
        let Some(obj) = self.get_mut_objects().get_mut(obj_idx) else {
            return false;
        };
        if obj.get_is_dynamic() != is_dynamic {
            obj.set_is_dynamic(is_dynamic);
            if obj.get_ray_trace_caster() {
                self.set_bvh_dirty(true);
                self.set_dynamic_bvh_dirty(true);
                self.set_dynamic_topology_dirty(true);
            }
            self.bump_static_object_revision();
            self.bump_world_revision();
        }
        true
    }

    /// Teleports object `obj_idx` to `transform`, incrementing `teleport_epoch` so snapshot interpolation snaps instead of sweeping.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `usize` - Target object index in `objects`.
    /// - `Transform3D` - Destination world transform.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `obj_idx` existed and was teleported.
    pub fn teleport_object(&mut self, obj_idx: usize, transform: Transform3D) -> bool {
        let Some((mesh_id, ray_caster, is_dynamic)) =
            self.get_objects().get(obj_idx).map(|obj: &SceneObject3D| {
                (
                    obj.get_mesh_id(),
                    obj.get_ray_trace_caster(),
                    obj.get_is_dynamic(),
                )
            })
        else {
            return false;
        };
        let local_bounds: AxisAlignedBox3D = self
            .get_mesh_library()
            .get(mesh_id)
            .and_then(|char_item: &MeshLodChain| char_item.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)));
        let world_bounds: AxisAlignedBox3D = transform.transform_bounds(local_bounds);
        if let Some(obj) = self.get_mut_objects().get_mut(obj_idx) {
            obj.set_transform(transform);
            obj.set_world_bounds(world_bounds);
            let next_epoch: u32 = obj.get_teleport_epoch().wrapping_add(1);
            obj.set_teleport_epoch(next_epoch);
        }
        if self.vehicle_index() == Some(obj_idx) {
            let Self { player_physics, .. } = self;
            let saved_charge: f32 = player_physics.get_boost_charge();
            *player_physics = PlayerVehiclePhysics3D::default();
            player_physics.set_boost_charge(saved_charge);
        } else {
            let Self {
                traffic_vehicles, ..
            } = self;
            for npc in traffic_vehicles.iter_mut() {
                if npc.get_object_index() == obj_idx {
                    npc.set_vel(Vec3::zero());
                    npc.set_yaw_rate(0.0);
                    npc.set_recovery_timer(0.0);
                    break;
                }
            }
        }
        if !is_dynamic {
            self.bump_static_object_revision();
        }
        if ray_caster {
            if is_dynamic {
                self.set_dynamic_bvh_dirty(true);
            } else {
                self.set_bvh_dirty(true);
            }
        }
        self.bump_world_revision();
        true
    }

    /// Imports an external `.obj` or `.gltf` model directly into the live 3D world and returns import telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `ModelFormat` - Source model format.
    /// - `&str` - Raw `.obj` or `.gltf` text content.
    /// - `Transform3D` - Placement transform in the 3D scene.
    /// - `PbrMaterial` - Fallback PBR material.
    /// - `f32` - Optional continuous Y-spin speed in radians/sec.
    ///
    /// # Returns
    ///
    /// - `Result<ImportedModel3D, String>` - Imported model summary or parse error.
    pub fn import_model(
        &mut self,
        format: ModelFormat,
        source: &str,
        transform: Transform3D,
        fallback_material: PbrMaterial,
        spin_speed: f32,
    ) -> Result<ImportedModel3D, String> {
        let imported: ImportedModel3D = ModelImporter3D::import(format, source, fallback_material)?;
        let model_name: String = imported.get_name().clone();
        for (item_index, chain) in imported.get_meshes().iter().cloned().enumerate() {
            let mat: PbrMaterial = chain
                .get_levels()
                .first()
                .map(Mesh3D::get_material)
                .unwrap_or(fallback_material);
            let mid: usize = self.register_mesh(chain);
            let obj_idx: usize = self.spawn_object(
                &format!("{model_name}_{item_index}"),
                mid,
                transform,
                mat,
                true,
            );
            if let Some(obj) = self.get_mut_objects().get_mut(obj_idx) {
                obj.set_spin_speed(spin_speed);
            }
            if spin_speed.abs() > 0.001 {
                let _: bool = self.set_object_dynamic(obj_idx, true);
            }
        }
        let next_cnt: usize = self.get_imported_model_count().saturating_add(1);
        self.set_imported_model_count(next_cnt);
        Ok(imported)
    }

    /// Spawns an object from a fluent `SpawnObjectDesc`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `&SpawnObjectDesc` - Spawn descriptor.
    ///
    /// # Returns
    ///
    /// - `usize` - Spawned object index.
    pub fn spawn_with(&mut self, desc: &SpawnObjectDesc) -> usize {
        let idx: usize = self.spawn_object(
            desc.get_name(),
            desc.get_mesh_id(),
            desc.get_transform(),
            desc.get_material(),
            desc.get_ray_trace_caster(),
        );
        if let Some(obj) = self.get_mut_objects().get_mut(idx) {
            obj.set_solid_collider(desc.get_solid_collider());
            obj.set_spin_speed(desc.get_spin_speed());
        }
        if desc.get_is_dynamic() || desc.get_spin_speed().abs() > 0.001 {
            let _: bool = self.set_object_dynamic(idx, true);
        }
        idx
    }

    /// Imports an external `.obj` or `.gltf` model using a fluent `ImportModelDesc`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `&ImportModelDesc` - Import descriptor.
    ///
    /// # Returns
    ///
    /// - `Result<ImportedModel3D, String>` - Imported model telemetry or parse error.
    pub fn import_with(&mut self, desc: &ImportModelDesc) -> Result<ImportedModel3D, String> {
        self.import_model(
            desc.get_format(),
            desc.get_source(),
            desc.get_transform(),
            desc.get_fallback_material(),
            desc.get_spin_speed(),
        )
    }

    /// Returns the typed `CameraMode3D` currently active in this world.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `CameraMode3D` - Active typed camera controller mode.
    #[must_use]
    pub fn active_camera_mode(&self) -> CameraMode3D {
        CameraMode3D::from_u8(self.get_camera_mode())
    }

    /// Sets the active 3D camera controller using a typed `CameraMode3D`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `CameraMode3D` - Desired camera controller mode.
    pub fn set_camera_mode_enum(&mut self, mode: CameraMode3D) {
        self.set_camera_mode(mode.as_u8());
    }

    /// Collects world-space triangles for all ray-trace casters matching `dynamic_filter` into `out_tris`.
    ///
    /// # Arguments
    ///
    /// - `&[SceneObject3D]` - World object slice.
    /// - `&[MeshLodChain]` - Registered mesh library slice.
    /// - `bool` - `true` to gather dynamic casters, `false` to gather static casters.
    /// - `&mut Vec<BvhTriangle>` - Destination triangle buffer cleared and populated in place.
    fn collect_caster_triangles(
        objects: &[SceneObject3D],
        mesh_library: &[MeshLodChain],
        dynamic_filter: bool,
        out_tris: &mut Vec<BvhTriangle>,
    ) {
        out_tris.clear();
        for obj in objects.iter() {
            if !obj.get_ray_trace_caster() || obj.get_is_dynamic() != dynamic_filter {
                continue;
            }
            let Some(chain) = mesh_library.get(obj.get_mesh_id()) else {
                continue;
            };
            let levels: &[Mesh3D] = chain.get_levels().as_slice();
            let Some(lod0) = levels.first() else {
                continue;
            };
            let model_m: Mat4 = obj.get_transform().to_mat4();
            let mat: PbrMaterial = obj.get_material();
            if dynamic_filter && lod0.get_indices().len() > 96 {
                let bounds: AxisAlignedBox3D = lod0.get_bounds();
                let bmin: Vec3 = bounds.get_min();
                let bmax: Vec3 = bounds.get_max();
                let corners: [Vec3; 8] = [
                    model_m.mul_point3(Vec3::new(bmin.get_x(), bmin.get_y(), bmin.get_z())),
                    model_m.mul_point3(Vec3::new(bmax.get_x(), bmin.get_y(), bmin.get_z())),
                    model_m.mul_point3(Vec3::new(bmax.get_x(), bmax.get_y(), bmin.get_z())),
                    model_m.mul_point3(Vec3::new(bmin.get_x(), bmax.get_y(), bmin.get_z())),
                    model_m.mul_point3(Vec3::new(bmin.get_x(), bmin.get_y(), bmax.get_z())),
                    model_m.mul_point3(Vec3::new(bmax.get_x(), bmin.get_y(), bmax.get_z())),
                    model_m.mul_point3(Vec3::new(bmax.get_x(), bmax.get_y(), bmax.get_z())),
                    model_m.mul_point3(Vec3::new(bmin.get_x(), bmax.get_y(), bmax.get_z())),
                ];
                let box_tris: [[usize; 3]; 12] = [
                    [0, 2, 1],
                    [0, 3, 2],
                    [4, 5, 6],
                    [4, 6, 7],
                    [0, 1, 5],
                    [0, 5, 4],
                    [2, 3, 7],
                    [2, 7, 6],
                    [0, 4, 7],
                    [0, 7, 3],
                    [1, 2, 6],
                    [1, 6, 5],
                ];
                for tri in box_tris.iter() {
                    out_tris.push(BvhTriangle::from_points_with_slot(
                        corners[tri[0]],
                        corners[tri[1]],
                        corners[tri[2]],
                        mat,
                        0,
                    ));
                }
                continue;
            }
            let mesh: &Mesh3D = if lod0.get_indices().len() > 256
                && let Some(lod1) = levels.get(1)
                && lod1.get_indices().len() > 16
                && lod1.get_indices().len() < lod0.get_indices().len()
            {
                lod1
            } else {
                lod0
            };
            let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
            for (tri_idx, tri) in mesh.get_indices().iter().enumerate() {
                let (i0, i1, i2): (usize, usize, usize) =
                    (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                if i0 < verts.len() && i1 < verts.len() && i2 < verts.len() {
                    let p0: Vec3 = model_m.mul_point3(verts[i0].get_position());
                    let p1: Vec3 = model_m.mul_point3(verts[i1].get_position());
                    let p2: Vec3 = model_m.mul_point3(verts[i2].get_position());
                    let (tri_mat, mat_slot): (PbrMaterial, u16) =
                        mesh.resolve_triangle_material(tri_idx, mat);
                    out_tris.push(BvhTriangle::from_points_with_slot(
                        p0, p1, p2, tri_mat, mat_slot,
                    ));
                }
            }
        }
    }

    /// Synchronizes the split static and dynamic BVH acceleration structures, refitting moving dynamic casters in O(N) without rebuilding static world geometry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    pub fn ensure_bvh(&mut self) {
        let was_static_dirty: bool = self.get_bvh_dirty();
        let was_dyn_dirty: bool = self.get_dynamic_bvh_dirty();
        let mut was_topology_dirty: bool = false;
        if was_static_dirty {
            let mut static_tris: Vec<BvhTriangle> = Vec::new();
            Self::collect_caster_triangles(
                self.get_objects().as_slice(),
                self.get_mesh_library().as_slice(),
                false,
                &mut static_tris,
            );
            self.set_bvh(Bvh3D::build(static_tris));
            self.rebuild_static_collider_grid();
            self.set_bvh_dirty(false);
            let next_static: u64 = self.get_static_bvh_rebuilds().saturating_add(1);
            self.set_static_bvh_rebuilds(next_static);
        }
        if was_dyn_dirty {
            let topology_dirty: bool = self.get_dynamic_topology_dirty();
            was_topology_dirty = topology_dirty;
            let Self {
                objects,
                mesh_library,
                dynamic_bvh,
                dynamic_tris_scratch,
                dynamic_bvh_dirty,
                dynamic_topology_dirty,
                dynamic_bvh_refits,
                dynamic_bvh_rebuilds,
                ..
            } = self;
            Self::collect_caster_triangles(
                objects.as_slice(),
                mesh_library.as_slice(),
                true,
                dynamic_tris_scratch,
            );
            let dyn_bvh: &mut Bvh3D = Arc::make_mut(dynamic_bvh);
            if dynamic_tris_scratch.is_empty() {
                dyn_bvh.rebuild_in_place(&[]);
            } else if !topology_dirty && dyn_bvh.refit_from_source(dynamic_tris_scratch.as_slice())
            {
                let check_degraded: bool = ((*dynamic_bvh_refits + 1) & 15) == 0;
                if check_degraded && dyn_bvh.needs_rebuild_after_refit(3.5) {
                    dyn_bvh.rebuild_in_place(dynamic_tris_scratch.as_slice());
                    *dynamic_bvh_rebuilds = dynamic_bvh_rebuilds.saturating_add(1);
                } else {
                    *dynamic_bvh_refits = dynamic_bvh_refits.saturating_add(1);
                }
            } else {
                dyn_bvh.rebuild_in_place(dynamic_tris_scratch.as_slice());
                *dynamic_bvh_rebuilds = dynamic_bvh_rebuilds.saturating_add(1);
            }
            *dynamic_bvh_dirty = false;
            *dynamic_topology_dirty = false;
        }
        let missing_instances: bool = {
            let Self {
                dynamic_instances,
                dynamic_bvh,
                ..
            } = self;
            dynamic_instances.is_empty() && !dynamic_bvh.is_empty()
        };
        if was_static_dirty || (was_dyn_dirty && was_topology_dirty) || missing_instances {
            self.sync_dynamic_ray_instances();
        } else if was_dyn_dirty {
            let mut needs_rebuild: bool = false;
            {
                let Self {
                    objects,
                    dynamic_instances,
                    dynamic_instances_bounds,
                    ..
                } = self;
                let mut dyn_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
                for inst in dynamic_instances.iter_mut() {
                    let Some(obj) = objects.get(inst.obj_idx) else {
                        needs_rebuild = true;
                        break;
                    };
                    if !obj.get_is_dynamic()
                        || !obj.get_ray_trace_caster()
                        || obj.get_mesh_id() != inst.mesh_id
                    {
                        needs_rebuild = true;
                        break;
                    }
                    let transform_val: Transform3D = obj.get_transform();
                    let wb: AxisAlignedBox3D = obj.get_world_bounds();
                    inst.world_bounds = wb;
                    inst.inv_model = transform_val.to_inv_mat4();
                    inst.normal_basis = transform_val.normal_mat3();
                    inst.material = obj.get_material();
                    dyn_bounds.expand_box(wb);
                }
                *dynamic_instances_bounds = dyn_bounds;
            }
            if needs_rebuild {
                self.sync_dynamic_ray_instances();
            }
        }
        let synced_rev: u64 = self.get_world_revision();
        let synced_top: (u64, usize) =
            (self.get_static_object_revision(), self.get_objects().len());
        let Self {
            dynamic_instances_synced_rev,
            dynamic_instances_topology_sig,
            ..
        } = self;
        *dynamic_instances_synced_rev = synced_rev;
        *dynamic_instances_topology_sig = synced_top;
    }

    /// Reports whether static BVH or object-space dynamic ray instances require synchronization before `Renderer3D` raytracing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when static BVH or dynamic instance transforms/topology are stale.
    #[inline]
    #[must_use]
    pub(crate) fn needs_instance_bvh_sync(&self) -> bool {
        let cur_rev: u64 = self.get_world_revision();
        let cur_top: (u64, usize) = (self.get_static_object_revision(), self.get_objects().len());
        let static_empty: bool = self.get_bvh().is_empty() && !self.get_objects().is_empty();
        let Self {
            dynamic_instances_synced_rev,
            dynamic_instances_topology_sig,
            ..
        } = self;
        let top_changed: bool = *dynamic_instances_topology_sig != cur_top;
        let dyn_changed: bool = *dynamic_instances_synced_rev != cur_rev;
        if self.get_bvh_dirty() || top_changed {
            return true;
        }
        (dyn_changed && self.get_dynamic_bvh_dirty()) || static_empty
    }

    /// Synchronizes static BVH and object-space `dynamic_instances` in O(K) without refitting or rebuilding the unused world-space `dynamic_bvh`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    pub(crate) fn ensure_bvh_for_instances(&mut self) {
        let was_static_dirty: bool = self.get_bvh_dirty();
        if was_static_dirty {
            let mut static_tris: Vec<BvhTriangle> = Vec::new();
            Self::collect_caster_triangles(
                self.get_objects().as_slice(),
                self.get_mesh_library().as_slice(),
                false,
                &mut static_tris,
            );
            self.set_bvh(Bvh3D::build(static_tris));
            self.rebuild_static_collider_grid();
            self.set_bvh_dirty(false);
            let next_static: u64 = self.get_static_bvh_rebuilds().saturating_add(1);
            self.set_static_bvh_rebuilds(next_static);
        }
        let cur_rev: u64 = self.get_world_revision();
        let cur_top: (u64, usize) = (self.get_static_object_revision(), self.get_objects().len());
        let (top_changed, rev_changed, missing_instances): (bool, bool, bool) = {
            let Self {
                objects,
                dynamic_instances,
                dynamic_instances_synced_rev,
                dynamic_instances_topology_sig,
                ..
            } = self;
            let top_diff: bool = *dynamic_instances_topology_sig != cur_top;
            let rev_diff: bool = *dynamic_instances_synced_rev != cur_rev;
            let missing: bool = dynamic_instances.is_empty()
                && objects
                    .iter()
                    .any(|obj: &SceneObject3D| obj.get_is_dynamic() && obj.get_ray_trace_caster());
            (top_diff, rev_diff, missing)
        };
        let needs_sync: bool = was_static_dirty || top_changed;
        if needs_sync || missing_instances {
            self.sync_dynamic_ray_instances();
        } else if rev_changed || self.get_dynamic_bvh_dirty() {
            let mut needs_rebuild: bool = false;
            {
                let Self {
                    objects,
                    dynamic_instances,
                    dynamic_instances_bounds,
                    ..
                } = self;
                let mut dyn_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
                for inst in dynamic_instances.iter_mut() {
                    let Some(obj) = objects.get(inst.obj_idx) else {
                        needs_rebuild = true;
                        break;
                    };
                    let invalid_inst: bool = !obj.get_is_dynamic() || !obj.get_ray_trace_caster();
                    if invalid_inst || obj.get_mesh_id() != inst.mesh_id {
                        needs_rebuild = true;
                        break;
                    }
                    let transform_val: Transform3D = obj.get_transform();
                    let wb: AxisAlignedBox3D = obj.get_world_bounds();
                    inst.world_bounds = wb;
                    inst.inv_model = transform_val.to_inv_mat4();
                    inst.normal_basis = transform_val.normal_mat3();
                    inst.material = obj.get_material();
                    dyn_bounds.expand_box(wb);
                }
                *dynamic_instances_bounds = dyn_bounds;
            }
            if needs_rebuild {
                self.sync_dynamic_ray_instances();
            }
        }
        let Self {
            dynamic_instances_synced_rev,
            dynamic_instances_topology_sig,
            ..
        } = self;
        *dynamic_instances_synced_rev = cur_rev;
        *dynamic_instances_topology_sig = cur_top;
    }

    /// Rebuilds the flat CSR 2D spatial grid over static solid colliders and dynamic collider indices for O(1) narrow-phase collision queries.
    fn rebuild_static_collider_grid(&mut self) {
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let cell_size: f32 = 16.0;
        let inv_cell: f32 = 1.0 / cell_size;
        let mut min_cx: i32 = i32::MAX;
        let mut max_cx: i32 = i32::MIN;
        let mut min_cz: i32 = i32::MAX;
        let mut max_cz: i32 = i32::MIN;
        let mut static_entries: Vec<(u32, i32, i32, i32, i32)> = Vec::new();
        let mut dynamic_objects: Vec<u32> = Vec::new();
        for (idx, obj) in objects.iter().enumerate() {
            if !(obj.get_solid_collider() || obj.get_ray_trace_caster()) {
                continue;
            }
            if obj.get_is_dynamic() {
                dynamic_objects.push(idx as u32);
                continue;
            }
            let bounds: AxisAlignedBox3D = obj.get_world_bounds();
            let bmin: Vec3 = bounds.get_min();
            let bmax: Vec3 = bounds.get_max();
            let min_x: f32 = bmin.get_x();
            let max_x: f32 = bmax.get_x();
            let min_z: f32 = bmin.get_z();
            let max_z: f32 = bmax.get_z();
            if !(min_x.is_finite() && max_x.is_finite() && min_z.is_finite() && max_z.is_finite())
                || max_x < min_x
                || max_z < min_z
            {
                continue;
            }
            let col_min: i32 = (min_x * inv_cell).floor() as i32;
            let col_max: i32 = (max_x * inv_cell).floor() as i32;
            let row_min: i32 = (min_z * inv_cell).floor() as i32;
            let row_max: i32 = (max_z * inv_cell).floor() as i32;
            if (col_max as i64 - col_min as i64) > 64 || (row_max as i64 - row_min as i64) > 64 {
                dynamic_objects.push(idx as u32);
                continue;
            }
            min_cx = min_cx.min(col_min);
            max_cx = max_cx.max(col_max);
            min_cz = min_cz.min(row_min);
            max_cz = max_cz.max(row_max);
            static_entries.push((idx as u32, col_min, col_max, row_min, row_max));
        }
        let grid_span_opt: Option<(usize, usize, usize)> = if static_entries.is_empty() {
            None
        } else {
            let cols_i64: i64 = (max_cx as i64) - (min_cx as i64) + 1;
            let rows_i64: i64 = (max_cz as i64) - (min_cz as i64) + 1;
            let cols: usize = usize::try_from(cols_i64).unwrap_or(usize::MAX);
            let rows: usize = usize::try_from(rows_i64).unwrap_or(usize::MAX);
            let total_cells: usize = cols.saturating_mul(rows);
            if total_cells <= 262_144 {
                Some((cols, rows, total_cells))
            } else {
                for &(obj_idx, _, _, _, _) in static_entries.iter() {
                    dynamic_objects.push(obj_idx);
                }
                None
            }
        };
        let grid: StaticColliderGrid3D = if let Some((cols, rows, total_cells)) = grid_span_opt {
            let mut counts: Vec<u32> = vec![0; total_cells];
            for &(_, col_min, col_max, row_min, row_max) in static_entries.iter() {
                let mut cell_row: i32 = row_min;
                while cell_row <= row_max {
                    let row_off: usize = ((cell_row - min_cz) as usize).saturating_mul(cols);
                    let mut cell_col: i32 = col_min;
                    while cell_col <= col_max {
                        let cell_idx: usize = row_off.saturating_add((cell_col - min_cx) as usize);
                        counts[cell_idx] = counts[cell_idx].saturating_add(1);
                        cell_col += 1;
                    }
                    cell_row += 1;
                }
            }
            let mut cell_offsets: Vec<u32> = Vec::with_capacity(total_cells.saturating_add(1));
            let mut sum: u32 = 0;
            for &cell_count in counts.iter() {
                cell_offsets.push(sum);
                sum = sum.saturating_add(cell_count);
            }
            cell_offsets.push(sum);
            let mut cursors: Vec<u32> = cell_offsets[..total_cells].to_vec();
            let mut cell_objects: Vec<u32> = vec![0; sum as usize];
            for &(obj_idx, col_min, col_max, row_min, row_max) in static_entries.iter() {
                let mut cell_row: i32 = row_min;
                while cell_row <= row_max {
                    let row_off: usize = ((cell_row - min_cz) as usize).saturating_mul(cols);
                    let mut cell_col: i32 = col_min;
                    while cell_col <= col_max {
                        let cell_idx: usize = row_off.saturating_add((cell_col - min_cx) as usize);
                        let dst: usize = cursors[cell_idx] as usize;
                        cursors[cell_idx] = cursors[cell_idx].saturating_add(1);
                        cell_objects[dst] = obj_idx;
                        cell_col += 1;
                    }
                    cell_row += 1;
                }
            }
            StaticColliderGrid3D {
                cell_size,
                min_cell_col: min_cx,
                min_cell_row: min_cz,
                cols,
                rows,
                cell_offsets,
                cell_objects,
                dynamic_objects,
                object_count: objects.len(),
            }
        } else {
            StaticColliderGrid3D {
                cell_size,
                min_cell_col: 0,
                min_cell_row: 0,
                cols: 0,
                rows: 0,
                cell_offsets: Vec::new(),
                cell_objects: Vec::new(),
                dynamic_objects,
                object_count: objects.len(),
            }
        };
        let Self {
            static_collider_grid,
            ..
        } = self;
        *static_collider_grid = Arc::new(grid);
    }

    /// Lazily constructs local-space BVH4/BVH8 trees for dynamic meshes and updates `dynamic_instances` from current object transforms with zero BVH rebuilds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    pub fn sync_dynamic_ray_instances(&mut self) {
        let Self {
            mesh_library,
            objects,
            mesh_local_bvhs,
            dynamic_instances,
            dynamic_instances_bounds,
            ..
        } = self;
        if mesh_local_bvhs.len() < mesh_library.len() {
            Arc::make_mut(mesh_local_bvhs).resize_with(mesh_library.len(), || None);
        }
        dynamic_instances.clear();
        let mut dyn_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        for (obj_idx, obj) in objects.iter().enumerate() {
            if !obj.get_ray_trace_caster() || !obj.get_is_dynamic() {
                continue;
            }
            let mesh_id: usize = obj.get_mesh_id();
            let Some(chain) = mesh_library.get(mesh_id) else {
                continue;
            };
            let levels: &[Mesh3D] = chain.get_levels().as_slice();
            let Some(lod0) = levels.first() else {
                continue;
            };
            if mesh_local_bvhs[mesh_id].is_none() {
                let owned_proxy: Option<Mesh3D> =
                    if lod0.get_indices().len() > 256 && levels.get(1).is_none() {
                        let candidate: Mesh3D = lod0.build_mid_lod(MESH_LOD1_SUFFIX);
                        if candidate.get_indices().len() > 16
                            && candidate.get_indices().len() < lod0.get_indices().len()
                        {
                            Some(candidate)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                let mesh: &Mesh3D = if let Some(proxy_ref) = owned_proxy.as_ref() {
                    proxy_ref
                } else if lod0.get_indices().len() > 256
                    && let Some(lod1) = levels.get(1)
                    && lod1.get_indices().len() > 16
                    && lod1.get_indices().len() < lod0.get_indices().len()
                {
                    lod1
                } else {
                    lod0
                };
                let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
                let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
                let mut local_tris: Vec<BvhTriangle> = Vec::with_capacity(indices.len());
                let neutral: PbrMaterial = PbrMaterial::default();
                for (tri_idx, tri) in indices.iter().enumerate() {
                    let (i0, i1, i2): (usize, usize, usize) =
                        (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    if i0 < verts.len() && i1 < verts.len() && i2 < verts.len() {
                        let (tri_mat, mat_slot): (PbrMaterial, u16) =
                            mesh.resolve_triangle_material(tri_idx, neutral);
                        local_tris.push(BvhTriangle::from_points_with_slot(
                            verts[i0].get_position(),
                            verts[i1].get_position(),
                            verts[i2].get_position(),
                            tri_mat,
                            mat_slot,
                        ));
                    }
                }
                Arc::make_mut(mesh_local_bvhs)[mesh_id] = Some(Bvh3D::build(local_tris));
            }
            let transform_val: Transform3D = obj.get_transform();
            let wb: AxisAlignedBox3D = obj.get_world_bounds();
            dyn_bounds.expand_box(wb);
            dynamic_instances.push(DynamicRayInstance {
                obj_idx,
                mesh_id,
                world_bounds: wb,
                inv_model: transform_val.to_inv_mat4(),
                normal_basis: transform_val.normal_mat3(),
                material: obj.get_material(),
            });
        }
        *dynamic_instances_bounds = dyn_bounds;
    }

    /// Updates only the inverse-model transform, normal basis, and world axis-aligned bounding box of an existing dynamic instance without rebuilding any BVH.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `usize` - Scene object index.
    /// - `Transform3D` - Interpolated world transform.
    /// - `AxisAlignedBox3D` - Interpolated world axis-aligned bounding box.
    pub(crate) fn override_dynamic_instance_pose(
        &mut self,
        obj_idx: usize,
        transform: Transform3D,
        world_bounds: AxisAlignedBox3D,
    ) {
        let Self {
            dynamic_instances,
            dynamic_instances_bounds,
            ..
        } = self;
        for inst in dynamic_instances.iter_mut() {
            if inst.obj_idx == obj_idx {
                inst.world_bounds = world_bounds;
                inst.inv_model = transform.to_inv_mat4();
                inst.normal_basis = transform.normal_mat3();
                dynamic_instances_bounds.expand_box(world_bounds);
                return;
            }
        }
    }

    /// Traces a shadow ray against object-space dynamic instances via inverse interpolated `Mat4` with zero dynamic BVH rebuilds.
    ///
    /// # Arguments
    ///
    /// - `(&[DynamicRayInstance], AxisAlignedBox3D)` - Active dynamic raytracing instances and their aggregate world bounds.
    /// - `&[Option<Bvh3D>]` - Local-space BVH cache indexed by `mesh_id`.
    /// - `(Vec3, Vec3, Vec3)` - World-space `(origin, dir, inv_dir)` ray triple.
    /// - `(f32, f32)` - Distance bounds `(t_min, t_max)`.
    /// - `&mut u32` - Per-thread local occluder triangle hint.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if occluded by any dynamic object at its current or interpolated pose.
    #[inline(always)]
    #[must_use]
    pub(crate) fn trace_any_shadow_dynamic_instances(
        dyn_scene: (&[DynamicRayInstance], AxisAlignedBox3D),
        local_bvhs: &[Option<Bvh3D>],
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
        dyn_cache: &mut u32,
    ) -> bool {
        let (instances, dyn_bounds): (&[DynamicRayInstance], AxisAlignedBox3D) = dyn_scene;
        let (origin, dir, inv_dir): (Vec3, Vec3, Vec3) = ray;
        let (t_min, t_max): (f32, f32) = bounds;
        if instances.is_empty()
            || !dyn_bounds
                .intersect_ray_near(origin, inv_dir, t_min, t_max)
                .is_finite()
        {
            return false;
        }
        for inst in instances.iter() {
            if !inst
                .world_bounds
                .intersect_ray_near(origin, inv_dir, t_min, t_max)
                .is_finite()
            {
                continue;
            }
            let Some(Some(local_bvh)) = local_bvhs.get(inst.mesh_id) else {
                continue;
            };
            let local_orig: Vec3 = inst.inv_model.mul_point3(origin);
            let local_dir: Vec3 = inst.inv_model.mul_vec3(dir);
            let local_inv: Vec3 = Ray3D::safe_inv_vec(local_dir);
            if local_bvh
                .trace_any_shadow_cached(local_orig, local_dir, local_inv, t_min, t_max, dyn_cache)
            {
                return true;
            }
        }
        false
    }

    /// Traces a coherent 4-ray shadow packet against static BVH and object-space inverse-interpolated dynamic instances.
    ///
    /// # Arguments
    ///
    /// - `&Bvh3D` - Static world BVH4/BVH8.
    /// - `(&[DynamicRayInstance], AxisAlignedBox3D)` - Active object-space dynamic instances and their aggregate world bounds.
    /// - `&[Option<Bvh3D>]` - Local-space BVH cache indexed by `mesh_id`.
    /// - `&RayPacket4` - Coherent 4-ray shadow packet.
    /// - `u8` - 4-bit mask of active rays to trace.
    /// - `(f32, f32)` - Distance bounds `(t_min, t_max)`.
    /// - `(&mut u32, &mut u32)` - `(static_cache, dynamic_cache)` occluder hints.
    ///
    /// # Returns
    ///
    /// - `u8` - 4-bit mask of occluded rays.
    #[inline(always)]
    #[must_use]
    pub(crate) fn trace_any_shadow_packet4_with_instances(
        static_bvh: &Bvh3D,
        dyn_scene: (&[DynamicRayInstance], AxisAlignedBox3D),
        local_bvhs: &[Option<Bvh3D>],
        pkt: &RayPacket4,
        active_mask: u8,
        bounds: (f32, f32),
        caches: (&mut u32, &mut u32),
    ) -> u8 {
        let (instances, dyn_bounds): (&[DynamicRayInstance], AxisAlignedBox3D) = dyn_scene;
        let (t_min, t_max): (f32, f32) = bounds;
        let (static_cache, dyn_cache): (&mut u32, &mut u32) = caches;
        let mut occluded: u8 =
            static_bvh.trace_any_shadow_packet4(pkt, active_mask, t_min, t_max, static_cache);
        let mut rem: u8 = active_mask & !occluded;
        if rem == 0 || instances.is_empty() {
            return occluded;
        }
        let neg_oi: [[f32; 4]; 3] = [
            [
                -pkt.ox[0] * pkt.ix[0],
                -pkt.ox[1] * pkt.ix[1],
                -pkt.ox[2] * pkt.ix[2],
                -pkt.ox[3] * pkt.ix[3],
            ],
            [
                -pkt.oy[0] * pkt.iy[0],
                -pkt.oy[1] * pkt.iy[1],
                -pkt.oy[2] * pkt.iy[2],
                -pkt.oy[3] * pkt.iy[3],
            ],
            [
                -pkt.oz[0] * pkt.iz[0],
                -pkt.oz[1] * pkt.iz[1],
                -pkt.oz[2] * pkt.iz[2],
                -pkt.oz[3] * pkt.iz[3],
            ],
        ];
        let t_max_4: [f32; 4] = [t_max; 4];
        let dyn_min: Vec3 = dyn_bounds.get_min();
        let dyn_max: Vec3 = dyn_bounds.get_max();
        rem &= Bvh4Node::intersect_bounds_packet4(
            [dyn_min.get_x(), dyn_min.get_y(), dyn_min.get_z()],
            [dyn_max.get_x(), dyn_max.get_y(), dyn_max.get_z()],
            pkt,
            &neg_oi,
            t_min,
            t_max_4,
        );
        if rem == 0 {
            return occluded;
        }
        for inst in instances.iter() {
            let imin: Vec3 = inst.world_bounds.get_min();
            let imax: Vec3 = inst.world_bounds.get_max();
            let hit_box_mask: u8 = Bvh4Node::intersect_bounds_packet4(
                [imin.get_x(), imin.get_y(), imin.get_z()],
                [imax.get_x(), imax.get_y(), imax.get_z()],
                pkt,
                &neg_oi,
                t_min,
                t_max_4,
            ) & rem;
            if hit_box_mask == 0 {
                continue;
            }
            let Some(Some(local_bvh)) = local_bvhs.get(inst.mesh_id) else {
                continue;
            };
            let dyn_occ: u8 = if (hit_box_mask & (hit_box_mask - 1)) == 0 {
                let lane: usize = hit_box_mask.trailing_zeros() as usize;
                let lo: Vec3 =
                    inst.inv_model
                        .mul_point3(Vec3::new(pkt.ox[lane], pkt.oy[lane], pkt.oz[lane]));
                let ld: Vec3 =
                    inst.inv_model
                        .mul_vec3(Vec3::new(pkt.dx[lane], pkt.dy[lane], pkt.dz[lane]));
                let li: Vec3 = Ray3D::safe_inv_vec(ld);
                if local_bvh.trace_any_shadow_cached(lo, ld, li, t_min, t_max, dyn_cache) {
                    hit_box_mask
                } else {
                    0
                }
            } else {
                let mut local_pkt: RayPacket4 = *pkt;
                let mut tr_mask: u8 = hit_box_mask;
                while tr_mask != 0 {
                    let radius_val: usize = tr_mask.trailing_zeros() as usize;
                    tr_mask &= tr_mask - 1;
                    let lo: Vec3 = inst.inv_model.mul_point3(Vec3::new(
                        pkt.ox[radius_val],
                        pkt.oy[radius_val],
                        pkt.oz[radius_val],
                    ));
                    let ld: Vec3 = inst.inv_model.mul_vec3(Vec3::new(
                        pkt.dx[radius_val],
                        pkt.dy[radius_val],
                        pkt.dz[radius_val],
                    ));
                    let li: Vec3 = Ray3D::safe_inv_vec(ld);
                    local_pkt.ox[radius_val] = lo.get_x();
                    local_pkt.oy[radius_val] = lo.get_y();
                    local_pkt.oz[radius_val] = lo.get_z();
                    local_pkt.dx[radius_val] = ld.get_x();
                    local_pkt.dy[radius_val] = ld.get_y();
                    local_pkt.dz[radius_val] = ld.get_z();
                    local_pkt.ix[radius_val] = li.get_x();
                    local_pkt.iy[radius_val] = li.get_y();
                    local_pkt.iz[radius_val] = li.get_z();
                }
                local_bvh.trace_any_shadow_packet4(
                    &local_pkt,
                    hit_box_mask,
                    t_min,
                    t_max,
                    dyn_cache,
                )
            };
            occluded |= dyn_occ;
            rem &= !dyn_occ;
            if rem == 0 {
                break;
            }
        }
        occluded
    }

    /// Traces a shadow/occlusion ray across static BVH and object-space inverse-interpolated dynamic instances.
    ///
    /// # Arguments
    ///
    /// - `&Bvh3D` - Static world BVH.
    /// - `(&[DynamicRayInstance], AxisAlignedBox3D)` - Active dynamic raytracing instances and their aggregate world bounds.
    /// - `&[Option<Bvh3D>]` - Local-space BVH cache indexed by `mesh_id`.
    /// - `(Vec3, Vec3, Vec3)` - World-space `(origin, dir, inv_dir)` ray triple.
    /// - `(f32, f32)` - Distance bounds `(t_min, t_max)`.
    /// - `(&mut u32, &mut u32)` - `(static_cache, dynamic_cache)` occluder hints.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when occluded by static or dynamic geometry.
    #[inline(always)]
    #[must_use]
    pub(crate) fn trace_any_shadow_with_instances(
        static_bvh: &Bvh3D,
        dyn_scene: (&[DynamicRayInstance], AxisAlignedBox3D),
        local_bvhs: &[Option<Bvh3D>],
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
        caches: (&mut u32, &mut u32),
    ) -> bool {
        let (origin, dir, inv_dir): (Vec3, Vec3, Vec3) = ray;
        let (t_min, t_max): (f32, f32) = bounds;
        let (static_cache, dyn_cache): (&mut u32, &mut u32) = caches;
        if static_bvh.trace_any_shadow_cached(origin, dir, inv_dir, t_min, t_max, static_cache) {
            return true;
        }
        if !dyn_scene.0.is_empty() {
            return Self::trace_any_shadow_dynamic_instances(
                dyn_scene, local_bvhs, ray, bounds, dyn_cache,
            );
        }
        false
    }

    /// Traces a reflection/GI ray across static BVH and object-space inverse-interpolated dynamic instances, returning `(distance, world_normal, material)`.
    ///
    /// # Arguments
    ///
    /// - `&Bvh3D` - Static world BVH.
    /// - `(&[DynamicRayInstance], AxisAlignedBox3D)` - Active object-space dynamic instances and their aggregate world bounds.
    /// - `&[Option<Bvh3D>]` - Local-space BVH cache indexed by `mesh_id`.
    /// - `(Vec3, Vec3, Vec3)` - World-space `(origin, dir, inv_dir)` ray triple.
    /// - `(f32, f32)` - Distance bounds `(t_min, t_max)`.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, Vec3, PbrMaterial)>` - Closest hit distance, world-space unit normal, and PBR material.
    #[inline(always)]
    #[must_use]
    pub(crate) fn trace_closest_with_instances(
        static_bvh: &Bvh3D,
        dyn_scene: (&[DynamicRayInstance], AxisAlignedBox3D),
        local_bvhs: &[Option<Bvh3D>],
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
    ) -> Option<(f32, Vec3, PbrMaterial)> {
        let (instances, dyn_bounds): (&[DynamicRayInstance], AxisAlignedBox3D) = dyn_scene;
        let (origin, dir, inv_dir): (Vec3, Vec3, Vec3) = ray;
        let (t_min, t_max): (f32, f32) = bounds;
        let mut best_t: f32 = t_max;
        let mut best_hit: Option<(f32, Vec3, PbrMaterial)> = static_bvh
            .trace_closest_raw(origin, dir, inv_dir, t_min, t_max)
            .map(|(node_style, si): (f32, usize)| {
                let tri: &BvhTriangle = &static_bvh.get_triangles()[si];
                best_t = node_style;
                (node_style, tri.get_normal(), tri.get_material())
            });
        if instances.is_empty()
            || !dyn_bounds
                .intersect_ray_near(origin, inv_dir, t_min, best_t)
                .is_finite()
        {
            return best_hit;
        }
        for inst in instances.iter() {
            if !inst
                .world_bounds
                .intersect_ray_near(origin, inv_dir, t_min, best_t)
                .is_finite()
            {
                continue;
            }
            let Some(Some(local_bvh)) = local_bvhs.get(inst.mesh_id) else {
                continue;
            };
            let local_orig: Vec3 = inst.inv_model.mul_point3(origin);
            let local_dir: Vec3 = inst.inv_model.mul_vec3(dir);
            let local_inv: Vec3 = Ray3D::safe_inv_vec(local_dir);
            if let Some((dt, di)) =
                local_bvh.trace_closest_raw(local_orig, local_dir, local_inv, t_min, best_t)
            {
                best_t = dt;
                let hit_tri: &BvhTriangle = &local_bvh.get_triangles()[di];
                let local_n: Vec3 = hit_tri.get_normal();
                let world_n: Vec3 = Mat4::transform_normal_with_basis(local_n, inst.normal_basis);
                let hit_mat: PbrMaterial = if hit_tri.get_material_slot() == 0 {
                    inst.material
                } else {
                    hit_tri.get_material()
                };
                best_hit = Some((dt, world_n, hit_mat));
            }
        }
        best_hit
    }

    /// Traces a coherent 4-ray closest-hit packet across static BVH and object-space inverse-interpolated dynamic instances.
    ///
    /// # Arguments
    ///
    /// - `&Bvh3D` - Static world BVH4/BVH8.
    /// - `(&[DynamicRayInstance], AxisAlignedBox3D)` - Active object-space dynamic instances and their aggregate world bounds.
    /// - `&[Option<Bvh3D>]` - Local-space BVH cache indexed by `mesh_id`.
    /// - `&RayPacket4` - Coherent 4-ray reflection or GI packet.
    /// - `u8` - 4-bit mask of active rays.
    /// - `(f32, f32)` - Distance bounds `(t_min, t_max)`.
    ///
    /// # Returns
    ///
    /// - `[Option<(f32, Vec3, PbrMaterial)>; 4]` - Closest hit distance, world normal, and material per lane.
    #[inline(always)]
    #[must_use]
    pub(crate) fn trace_closest_packet4_with_instances(
        static_bvh: &Bvh3D,
        dyn_scene: (&[DynamicRayInstance], AxisAlignedBox3D),
        local_bvhs: &[Option<Bvh3D>],
        pkt: &RayPacket4,
        active_mask: u8,
        bounds: (f32, f32),
    ) -> [Option<(f32, Vec3, PbrMaterial)>; 4] {
        let (instances, dyn_bounds): (&[DynamicRayInstance], AxisAlignedBox3D) = dyn_scene;
        let (t_min, t_max): (f32, f32) = bounds;
        let mut best_t: [f32; 4] = [t_max; 4];
        let mut best_static_idx: [usize; 4] = [usize::MAX; 4];
        static_bvh.trace_closest_packet4(
            pkt,
            active_mask,
            t_min,
            &mut best_t,
            &mut best_static_idx,
        );
        let static_tris: &[BvhTriangle] = static_bvh.get_triangles().as_slice();
        let mut out: [Option<(f32, Vec3, PbrMaterial)>; 4] = [None; 4];
        let mut matrix_elems: u8 = active_mask;
        while matrix_elems != 0 {
            let red_val: usize = matrix_elems.trailing_zeros() as usize;
            matrix_elems &= matrix_elems - 1;
            let sidx: usize = best_static_idx[red_val];
            if sidx != usize::MAX {
                let tri: &BvhTriangle = &static_tris[sidx];
                out[red_val] = Some((best_t[red_val], tri.get_normal(), tri.get_material()));
            }
        }
        if instances.is_empty() {
            return out;
        }
        let neg_oi: [[f32; 4]; 3] = [
            [
                -pkt.ox[0] * pkt.ix[0],
                -pkt.ox[1] * pkt.ix[1],
                -pkt.ox[2] * pkt.ix[2],
                -pkt.ox[3] * pkt.ix[3],
            ],
            [
                -pkt.oy[0] * pkt.iy[0],
                -pkt.oy[1] * pkt.iy[1],
                -pkt.oy[2] * pkt.iy[2],
                -pkt.oy[3] * pkt.iy[3],
            ],
            [
                -pkt.oz[0] * pkt.iz[0],
                -pkt.oz[1] * pkt.iz[1],
                -pkt.oz[2] * pkt.iz[2],
                -pkt.oz[3] * pkt.iz[3],
            ],
        ];
        let dyn_min: Vec3 = dyn_bounds.get_min();
        let dyn_max: Vec3 = dyn_bounds.get_max();
        let dyn_active: u8 = Bvh4Node::intersect_bounds_packet4(
            [dyn_min.get_x(), dyn_min.get_y(), dyn_min.get_z()],
            [dyn_max.get_x(), dyn_max.get_y(), dyn_max.get_z()],
            pkt,
            &neg_oi,
            t_min,
            best_t,
        ) & active_mask;
        if dyn_active == 0 {
            return out;
        }
        for inst in instances.iter() {
            let imin: Vec3 = inst.world_bounds.get_min();
            let imax: Vec3 = inst.world_bounds.get_max();
            let hit_box_mask: u8 = Bvh4Node::intersect_bounds_packet4(
                [imin.get_x(), imin.get_y(), imin.get_z()],
                [imax.get_x(), imax.get_y(), imax.get_z()],
                pkt,
                &neg_oi,
                t_min,
                best_t,
            ) & dyn_active;
            if hit_box_mask == 0 {
                continue;
            }
            let Some(Some(local_bvh)) = local_bvhs.get(inst.mesh_id) else {
                continue;
            };
            if (hit_box_mask & (hit_box_mask - 1)) == 0 {
                let lane: usize = hit_box_mask.trailing_zeros() as usize;
                let lo: Vec3 =
                    inst.inv_model
                        .mul_point3(Vec3::new(pkt.ox[lane], pkt.oy[lane], pkt.oz[lane]));
                let ld: Vec3 =
                    inst.inv_model
                        .mul_vec3(Vec3::new(pkt.dx[lane], pkt.dy[lane], pkt.dz[lane]));
                let li: Vec3 = Ray3D::safe_inv_vec(ld);
                if let Some((dt, di)) = local_bvh.trace_closest_raw(lo, ld, li, t_min, best_t[lane])
                {
                    best_t[lane] = dt;
                    let hit_tri: &BvhTriangle = &local_bvh.get_triangles()[di];
                    let wn: Vec3 =
                        Mat4::transform_normal_with_basis(hit_tri.get_normal(), inst.normal_basis);
                    let hit_mat: PbrMaterial = if hit_tri.get_material_slot() == 0 {
                        inst.material
                    } else {
                        hit_tri.get_material()
                    };
                    out[lane] = Some((dt, wn, hit_mat));
                }
                continue;
            }
            let mut local_pkt: RayPacket4 = *pkt;
            let mut tr_mask: u8 = hit_box_mask;
            while tr_mask != 0 {
                let rect_val: usize = tr_mask.trailing_zeros() as usize;
                tr_mask &= tr_mask - 1;
                let lo: Vec3 = inst.inv_model.mul_point3(Vec3::new(
                    pkt.ox[rect_val],
                    pkt.oy[rect_val],
                    pkt.oz[rect_val],
                ));
                let ld: Vec3 = inst.inv_model.mul_vec3(Vec3::new(
                    pkt.dx[rect_val],
                    pkt.dy[rect_val],
                    pkt.dz[rect_val],
                ));
                let li: Vec3 = Ray3D::safe_inv_vec(ld);
                local_pkt.ox[rect_val] = lo.get_x();
                local_pkt.oy[rect_val] = lo.get_y();
                local_pkt.oz[rect_val] = lo.get_z();
                local_pkt.dx[rect_val] = ld.get_x();
                local_pkt.dy[rect_val] = ld.get_y();
                local_pkt.dz[rect_val] = ld.get_z();
                local_pkt.ix[rect_val] = li.get_x();
                local_pkt.iy[rect_val] = li.get_y();
                local_pkt.iz[rect_val] = li.get_z();
            }
            let mut dyn_idx: [usize; 4] = [usize::MAX; 4];
            local_bvh.trace_closest_packet4(
                &local_pkt,
                hit_box_mask,
                t_min,
                &mut best_t,
                &mut dyn_idx,
            );
            let local_tris: &[BvhTriangle] = local_bvh.get_triangles().as_slice();
            let mut upd: u8 = hit_box_mask;
            while upd != 0 {
                let row_val: usize = upd.trailing_zeros() as usize;
                upd &= upd - 1;
                let di: usize = dyn_idx[row_val];
                if di != usize::MAX {
                    let hit_tri: &BvhTriangle = &local_tris[di];
                    let wn: Vec3 =
                        Mat4::transform_normal_with_basis(hit_tri.get_normal(), inst.normal_basis);
                    let hit_mat: PbrMaterial = if hit_tri.get_material_slot() == 0 {
                        inst.material
                    } else {
                        hit_tri.get_material()
                    };
                    out[row_val] = Some((best_t[row_val], wn, hit_mat));
                }
            }
        }
        out
    }

    /// Traces a shadow ray using static BVH plus object-space inverse-interpolated dynamic instances.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `&Ray3D` - World-space shadow ray.
    /// - `f32` - Minimum hit distance.
    /// - `f32` - Maximum hit distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when occluded by static or dynamic geometry at its current/interpolated pose.
    #[must_use]
    pub fn trace_any_shadow_object_space(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        let Self {
            bvh,
            dynamic_instances,
            dynamic_instances_bounds,
            mesh_local_bvhs,
            ..
        } = self;
        let mut scale_factor: u32 = u32::MAX;
        let mut dc: u32 = u32::MAX;
        Self::trace_any_shadow_with_instances(
            bvh.as_ref(),
            (dynamic_instances.as_slice(), *dynamic_instances_bounds),
            mesh_local_bvhs.as_slice(),
            (
                ray.get_origin(),
                ray.get_direction(),
                ray.get_inv_direction(),
            ),
            (t_min, t_max),
            (&mut scale_factor, &mut dc),
        )
    }

    /// Traces a coherent 4-ray closest-hit packet against both the static BVH4 and object-space inverse-interpolated dynamic instances.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `&RayPacket4` - Coherent 4-ray query packet.
    /// - `u8` - 4-bit mask of active rays (`0..=15`).
    /// - `f32` - Minimum hit distance.
    /// - `f32` - Maximum hit distance.
    ///
    /// # Returns
    ///
    /// - `[Option<RayHit3D>; 4]` - Closest hit surface with world normal and material per active lane.
    #[must_use]
    pub fn trace_closest_packet4(
        &self,
        pkt: &RayPacket4,
        active_mask: u8,
        t_min: f32,
        t_max: f32,
    ) -> [Option<RayHit3D>; 4] {
        let Self {
            bvh,
            dynamic_instances,
            dynamic_instances_bounds,
            mesh_local_bvhs,
            ..
        } = self;
        let raw: [Option<(f32, Vec3, PbrMaterial)>; 4] = Self::trace_closest_packet4_with_instances(
            bvh.as_ref(),
            (dynamic_instances.as_slice(), *dynamic_instances_bounds),
            mesh_local_bvhs.as_slice(),
            pkt,
            active_mask,
            (t_min, t_max),
        );
        let mut out: [Option<RayHit3D>; 4] = [None; 4];
        for lane in 0..4 {
            if let Some((blend_factor, normal, material)) = raw[lane] {
                let point: Vec3 = Vec3::new(
                    pkt.ox[lane] + pkt.dx[lane] * blend_factor,
                    pkt.oy[lane] + pkt.dy[lane] * blend_factor,
                    pkt.oz[lane] + pkt.dz[lane] * blend_factor,
                );
                out[lane] = Some(RayHit3D {
                    distance: blend_factor,
                    point,
                    normal,
                    material,
                });
            }
        }
        out
    }

    /// Traces a closest-hit ray using static BVH plus object-space inverse-interpolated dynamic instances.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `&Ray3D` - World-space query ray.
    /// - `f32` - Minimum hit distance.
    /// - `f32` - Maximum hit distance.
    ///
    /// # Returns
    ///
    /// - `Option<RayHit3D>` - Closest hit surface with world-space normal and material.
    #[must_use]
    pub fn trace_closest_object_space(
        &self,
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
    ) -> Option<RayHit3D> {
        let Self {
            bvh,
            dynamic_instances,
            dynamic_instances_bounds,
            mesh_local_bvhs,
            ..
        } = self;
        let (blend_factor, normal, material): (f32, Vec3, PbrMaterial) =
            Self::trace_closest_with_instances(
                bvh.as_ref(),
                (dynamic_instances.as_slice(), *dynamic_instances_bounds),
                mesh_local_bvhs.as_slice(),
                (
                    ray.get_origin(),
                    ray.get_direction(),
                    ray.get_inv_direction(),
                ),
                (t_min, t_max),
            )?;
        Some(RayHit3D {
            distance: blend_factor,
            point: ray
                .get_origin()
                .add(ray.get_direction().scale(blend_factor)),
            normal,
            material,
        })
    }

    /// Returns the combined node count across both static and dynamic BVH acceleration trees.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Total active BVH nodes.
    #[must_use]
    pub fn total_bvh_nodes(&self) -> usize {
        self.get_bvh()
            .get_nodes()
            .len()
            .saturating_add(self.get_dynamic_bvh().get_nodes().len())
    }

    /// Traces a shadow/occlusion ray across both static and dynamic BVHs using 1-triangle occluder caches.
    ///
    /// # Arguments
    ///
    /// - `(&Bvh3D, &Bvh3D)` - `(static_bvh, dynamic_bvh)` pair.
    /// - `(Vec3, Vec3, Vec3)` - `(origin, dir, inv_dir)` ray triple.
    /// - `(f32, f32)` - `(t_min, t_max)` distance bounds.
    /// - `(&mut u32, &mut u32)` - `(static_cache, dynamic_cache)` occluder triangle hints.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if occluded by either static or dynamic geometry.
    #[must_use]
    pub fn trace_any_shadow_split(
        bvhs: (&Bvh3D, &Bvh3D),
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
        caches: (&mut u32, &mut u32),
    ) -> bool {
        let (static_bvh, dynamic_bvh): (&Bvh3D, &Bvh3D) = bvhs;
        let (origin, dir, inv_dir): (Vec3, Vec3, Vec3) = ray;
        let (t_min, t_max): (f32, f32) = bounds;
        let (static_cache, dynamic_cache): (&mut u32, &mut u32) = caches;
        if static_bvh.trace_any_shadow_cached(origin, dir, inv_dir, t_min, t_max, static_cache) {
            return true;
        }
        if !dynamic_bvh.is_empty() {
            return dynamic_bvh.trace_any_shadow_cached(
                origin,
                dir,
                inv_dir,
                t_min,
                t_max,
                dynamic_cache,
            );
        }
        false
    }

    /// Traces a reflection/GI ray across both static and dynamic BVHs and returns `(distance, is_dynamic, tri_index)`.
    ///
    /// # Arguments
    ///
    /// - `(&Bvh3D, &Bvh3D)` - `(static_bvh, dynamic_bvh)` pair.
    /// - `(Vec3, Vec3, Vec3)` - `(origin, dir, inv_dir)` ray triple.
    /// - `(f32, f32)` - `(t_min, t_max)` distance bounds.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, bool, usize)>` - Closest `(t, hit_in_dynamic_bvh, triangle_index)`.
    #[must_use]
    pub fn trace_closest_split(
        bvhs: (&Bvh3D, &Bvh3D),
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
    ) -> Option<(f32, bool, usize)> {
        let (static_bvh, dynamic_bvh): (&Bvh3D, &Bvh3D) = bvhs;
        let (origin, dir, inv_dir): (Vec3, Vec3, Vec3) = ray;
        let (t_min, t_max): (f32, f32) = bounds;
        let static_hit: Option<(f32, usize)> =
            static_bvh.trace_closest_raw(origin, dir, inv_dir, t_min, t_max);
        let dyn_limit: f32 =
            static_hit.map_or(t_max, |(blend_factor, _): (f32, usize)| blend_factor);
        let dynamic_hit: Option<(f32, usize)> = if !dynamic_bvh.is_empty() {
            dynamic_bvh.trace_closest_raw(origin, dir, inv_dir, t_min, dyn_limit)
        } else {
            None
        };
        match (static_hit, dynamic_hit) {
            (_, Some((dt, di))) => Some((dt, true, di)),
            (Some((node_style, si)), None) => Some((node_style, false, si)),
            (None, None) => None,
        }
    }

    /// Returns the optional player vehicle index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Vehicle index in `objects`.
    #[must_use]
    pub fn vehicle_index(&self) -> Option<usize> {
        let Self {
            player_vehicle_index,
            ..
        } = self;
        *player_vehicle_index
    }

    /// Evaluates the closed-loop coastal circuit spine distance `d_spine` and signed lateral offset `road_u = d_spine - CITY_LOOP_RADIUS` for any horizontal world coordinate `(world_x, world_z)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - World-space X coordinate in meters.
    /// - `f32` - World-space Z coordinate in meters.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - `(d_spine, road_u)` in meters matching the GPU road/puddle/coastal-bay shader contract.
    #[must_use]
    pub fn loop_lateral_offset(world_x: f32, world_z: f32) -> (f32, f32) {
        let spine_z: f32 = world_z.clamp(-CITY_LOOP_STRAIGHT_HALF_Z, CITY_LOOP_STRAIGHT_HALF_Z);
        let dx: f32 = world_x - CITY_LOOP_CENTER_X;
        let dz: f32 = world_z - spine_z;
        let d_spine: f32 = dx.hypot(dz);
        (d_spine, d_spine - CITY_LOOP_RADIUS)
    }

    /// Evaluates the world-space position and clockwise tangent yaw in radians along the 962m closed-loop stadium circuit at continuous arc-length `arc_s` and signed lateral lane offset `lateral_u`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous arc-length along the loop centerline in meters (wrapped modulo `CITY_LOOP_TOTAL_LENGTH`).
    /// - `f32` - Signed lateral offset from centerline in meters (`+` outward, `-` inward toward Inner Landmark Island).
    ///
    /// # Returns
    ///
    /// - `(Vec3, f32)` - `(world_position, clockwise_yaw_rad)` where car forward is `(-sin(yaw), 0, -cos(yaw))`.
    #[must_use]
    pub fn loop_pose_at(arc_s: f32, lateral_u: f32) -> (Vec3, f32) {
        let straight_len: f32 = 2.0 * CITY_LOOP_STRAIGHT_HALF_Z;
        let arc_len: f32 = PI * CITY_LOOP_RADIUS;
        let s: f32 = arc_s.rem_euclid(CITY_LOOP_TOTAL_LENGTH);
        if s < straight_len {
            let world_x: f32 = -lateral_u;
            let world_z: f32 = CITY_LOOP_STRAIGHT_HALF_Z - s;
            (Vec3::new(world_x, 0.0, world_z), 0.0)
        } else if s < straight_len + arc_len {
            let alpha: f32 = (s - straight_len) / CITY_LOOP_RADIUS;
            let radius: f32 = CITY_LOOP_RADIUS + lateral_u;
            let (sin_a, cos_a): (f32, f32) = alpha.sin_cos();
            let world_x: f32 = CITY_LOOP_CENTER_X - radius * cos_a;
            let world_z: f32 = -CITY_LOOP_STRAIGHT_HALF_Z - radius * sin_a;
            (Vec3::new(world_x, 0.0, world_z), -alpha)
        } else if s < 2.0 * straight_len + arc_len {
            let east_s: f32 = s - (straight_len + arc_len);
            let world_x: f32 = CITY_LOOP_CENTER_X * 2.0 + lateral_u;
            let world_z: f32 = -CITY_LOOP_STRAIGHT_HALF_Z + east_s;
            (Vec3::new(world_x, 0.0, world_z), PI)
        } else {
            let beta: f32 = (s - (2.0 * straight_len + arc_len)) / CITY_LOOP_RADIUS;
            let radius: f32 = CITY_LOOP_RADIUS + lateral_u;
            let (sin_b, cos_b): (f32, f32) = beta.sin_cos();
            let world_x: f32 = CITY_LOOP_CENTER_X + radius * cos_b;
            let world_z: f32 = CITY_LOOP_STRAIGHT_HALF_Z + radius * sin_b;
            (Vec3::new(world_x, 0.0, world_z), PI - beta)
        }
    }

    /// Returns the curated six-palette architectural facade PBR material library used across the metropolitan skyline.
    ///
    /// # Returns
    ///
    /// - `[PbrMaterial; 6]` - Six distinct architectural facade palettes with `SurfaceDetailMode::ArchitecturalFacade`.
    #[must_use]
    fn curated_skyline_palettes() -> [PbrMaterial; 6] {
        [
            *PbrMaterial::pbr(Color::hex(0x464B54), 0.14, 0.54, 0.24)
                .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            *PbrMaterial::pbr(Color::hex(0x161E2A), 0.72, 0.12, 0.84)
                .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            *PbrMaterial::pbr(Color::hex(0x1C2430), 0.76, 0.10, 0.86)
                .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            *PbrMaterial::pbr(Color::hex(0x524D48), 0.10, 0.62, 0.20)
                .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            *PbrMaterial::pbr(Color::hex(0x141A22), 0.68, 0.14, 0.80)
                .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            *PbrMaterial::pbr(Color::hex(0x5E646C), 0.12, 0.58, 0.22)
                .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        ]
    }

    /// Registers all six distinct sculpted architectural building archetype meshes in `World3D::mesh_library`.
    ///
    /// # Returns
    ///
    /// - `[usize; 6]` - Registered mesh indices `[art_deco, chamfered, twisted, cantilever, cylinder, boutique]`.
    fn register_building_archetypes(&mut self) -> [usize; 6] {
        let base_mat: PbrMaterial = PbrMaterial::default();
        let art_deco_lod0: Mesh3D = Mesh3D::building_art_deco_tower(CITY_MESH_ART_DECO, base_mat);
        let art_deco_lod1: Mesh3D = Mesh3D::building_archetype_lod1(0, &art_deco_lod0);
        let art_deco: usize =
            self.register_mesh(MeshLodChain::from_lod_levels(art_deco_lod0, art_deco_lod1));
        let chamfered_lod0: Mesh3D =
            Mesh3D::building_chamfered_glass_tower(CITY_MESH_CHAMFERED, base_mat);
        let chamfered_lod1: Mesh3D = Mesh3D::building_archetype_lod1(1, &chamfered_lod0);
        let chamfered: usize = self.register_mesh(MeshLodChain::from_lod_levels(
            chamfered_lod0,
            chamfered_lod1,
        ));
        let twisted_lod0: Mesh3D =
            Mesh3D::building_twisted_spire_tower(CITY_MESH_TWISTED, base_mat);
        let twisted_lod1: Mesh3D = Mesh3D::building_archetype_lod1(2, &twisted_lod0);
        let twisted: usize =
            self.register_mesh(MeshLodChain::from_lod_levels(twisted_lod0, twisted_lod1));
        let cantilever_lod0: Mesh3D =
            Mesh3D::building_cantilever_tech_tower(CITY_MESH_CANTILEVER, base_mat);
        let cantilever_lod1: Mesh3D = Mesh3D::building_archetype_lod1(3, &cantilever_lod0);
        let cantilever: usize = self.register_mesh(MeshLodChain::from_lod_levels(
            cantilever_lod0,
            cantilever_lod1,
        ));
        let cylinder_lod0: Mesh3D =
            Mesh3D::building_cylindrical_landmark(CITY_MESH_CYLINDER, base_mat);
        let cylinder_lod1: Mesh3D = Mesh3D::building_archetype_lod1(4, &cylinder_lod0);
        let cylinder: usize =
            self.register_mesh(MeshLodChain::from_lod_levels(cylinder_lod0, cylinder_lod1));
        let boutique_lod0: Mesh3D =
            Mesh3D::building_boutique_podium_block(CITY_MESH_BOUTIQUE, base_mat);
        let boutique_lod1: Mesh3D = Mesh3D::building_archetype_lod1(5, &boutique_lod0);
        let boutique: usize =
            self.register_mesh(MeshLodChain::from_lod_levels(boutique_lod0, boutique_lod1));
        [art_deco, chamfered, twisted, cantilever, cylinder, boutique]
    }

    /// Returns the signature metallic clearcoat paint material for a given `HeroVehicleStyle`.
    ///
    /// # Arguments
    ///
    /// - `HeroVehicleStyle` - Target hero supercar bodywork style.
    ///
    /// # Returns
    ///
    /// - `PbrMaterial` - Signature body clearcoat PBR material.
    #[must_use]
    pub fn hero_vehicle_material(style: HeroVehicleStyle) -> PbrMaterial {
        match style {
            HeroVehicleStyle::AventadorV12 => {
                PbrMaterial::pbr(Color::hex(0xB41216), 0.54, 0.14, 0.78)
            }
            HeroVehicleStyle::ShelbyCobra => {
                PbrMaterial::pbr(Color::hex(0x1248B8), 0.28, 0.14, 0.36)
            }
        }
    }

    /// Switches the active hero supercar live between `HeroVehicleStyle::AventadorV12` and `HeroVehicleStyle::ShelbyCobra`, seamlessly preserving live position, yaw, headlights, taillights, and solid collision OBB without reallocating or rebuilding static geometry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `HeroVehicleStyle` - Target hero vehicle bodywork archetype.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active hero vehicle mesh was updated.
    pub fn set_hero_vehicle_style(&mut self, style: HeroVehicleStyle) -> bool {
        let Some(car_idx) = self.vehicle_index() else {
            self.set_hero_vehicle_style_raw(style);
            return false;
        };
        let slot_idx: usize = match style {
            HeroVehicleStyle::AventadorV12 => 0,
            HeroVehicleStyle::ShelbyCobra => 1,
        };
        let cached_entry: Option<(usize, PbrMaterial)> = {
            let Self {
                hero_vehicle_meshes,
                ..
            } = self;
            hero_vehicle_meshes[slot_idx]
        };
        let (target_mesh_id, target_mat): (usize, PbrMaterial) = if let Some(pair) = cached_entry {
            pair
        } else {
            let sig_mat: PbrMaterial = Self::hero_vehicle_material(style);
            let built_mesh: Mesh3D = match style {
                HeroVehicleStyle::AventadorV12 => {
                    build_lamborghini_chassis_mesh(CITY_MESH_AVENTADOR, sig_mat)
                }
                HeroVehicleStyle::ShelbyCobra => {
                    build_mustang_s650_chassis_mesh(CITY_MESH_SHELBY, sig_mat)
                }
            };
            let new_mesh_id: usize = self.register_mesh(MeshLodChain::single_level(built_mesh));
            let Self {
                hero_vehicle_meshes,
                ..
            } = self;
            hero_vehicle_meshes[slot_idx] = Some((new_mesh_id, sig_mat));
            (new_mesh_id, sig_mat)
        };
        let has_cockpit: bool = {
            let Self {
                hero_cockpit_meshes,
                ..
            } = self;
            hero_cockpit_meshes[slot_idx].is_some()
        };
        if !has_cockpit {
            let cockpit_mesh: Mesh3D = match style {
                HeroVehicleStyle::AventadorV12 => build_lamborghini_cockpit_mesh(
                    &format!("{CITY_MESH_AVENTADOR}_cockpit"),
                    target_mat,
                ),
                HeroVehicleStyle::ShelbyCobra => build_mustang_s650_cockpit_mesh(
                    &format!("{CITY_MESH_SHELBY}_cockpit"),
                    target_mat,
                ),
            };
            let cockpit_id: usize = self.register_mesh(MeshLodChain::single_level(cockpit_mesh));
            let Self {
                hero_cockpit_meshes,
                ..
            } = self;
            hero_cockpit_meshes[slot_idx] = Some(cockpit_id);
        }
        let already_active: bool = self.get_hero_vehicle_style() == style
            && self
                .get_objects()
                .get(car_idx)
                .is_some_and(|obj: &SceneObject3D| obj.get_mesh_id() == target_mesh_id);
        if already_active {
            return false;
        }
        let new_local_bounds: AxisAlignedBox3D = self
            .get_mesh_library()
            .get(target_mesh_id)
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.2), Vec3::splat(1.2)));
        let mut live_car_tr: Transform3D = Transform3D::default();
        if let Some(car_obj) = self.get_mut_objects().get_mut(car_idx) {
            let live_tr: Transform3D = car_obj.get_transform();
            live_car_tr = live_tr;
            car_obj.set_mesh_id(target_mesh_id);
            car_obj.set_material(target_mat);
            car_obj.set_world_bounds(live_tr.transform_bounds(new_local_bounds));
        }
        let cached_wheel_pair: Option<(usize, PbrMaterial)> = {
            let Self {
                hero_wheel_meshes, ..
            } = self;
            hero_wheel_meshes[slot_idx]
        };
        let target_wheel_pair: (usize, PbrMaterial) = if let Some(pair) = cached_wheel_pair {
            pair
        } else {
            let built_wheel: Mesh3D = match style {
                HeroVehicleStyle::AventadorV12 => {
                    build_lamborghini_wheel_mesh(WHEEL_MESH_LAMBORGHINI)
                }
                HeroVehicleStyle::ShelbyCobra => build_mustang_s650_wheel_mesh(WHEEL_MESH_MUSTANG),
            };
            let wheel_mat: PbrMaterial = built_wheel.get_material();
            let new_wheel_id: usize = self.register_mesh(MeshLodChain::single_level(built_wheel));
            let Self {
                hero_wheel_meshes, ..
            } = self;
            hero_wheel_meshes[slot_idx] = Some((new_wheel_id, wheel_mat));
            (new_wheel_id, wheel_mat)
        };
        let player_wheels: [Option<usize>; 4] = {
            let Self {
                player_wheel_objects,
                ..
            } = self;
            *player_wheel_objects
        };
        let (w_mesh_id, w_mat): (usize, PbrMaterial) = target_wheel_pair;
        for wheel_opt in player_wheels.into_iter().flatten() {
            if let Some(wheel_obj) = self.get_mut_objects().get_mut(wheel_opt) {
                wheel_obj.set_mesh_id(w_mesh_id);
                wheel_obj.set_material(w_mat);
            }
        }
        self.set_hero_vehicle_style_raw(style);
        let (spin_now, steer_now, fold_now): (f32, f32, f32) = (
            self.player_wheel_spin_rad(),
            self.player_front_steer_rad(),
            self.player_water_fold_progress(),
        );
        let layout: VehicleWheelLayout3D = Self::hero_wheel_layout(style);
        let _: bool = self.sync_vehicle_wheel_transforms(
            player_wheels,
            (
                live_car_tr.get_position(),
                live_car_tr.get_yaw_rad(),
                live_car_tr.get_scale().get_x().max(0.5),
            ),
            layout,
            (spin_now, steer_now, fold_now),
            true,
        );
        self.set_dynamic_topology_dirty(true);
        self.set_dynamic_bvh_dirty(true);
        self.sync_dynamic_ray_instances();
        self.bump_world_revision();
        true
    }

    /// Updates the stored `hero_vehicle_style` enum tag cleanly via Lombok setter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `HeroVehicleStyle` - New active hero vehicle style.
    fn set_hero_vehicle_style_raw(&mut self, style: HeroVehicleStyle) {
        let Self {
            hero_vehicle_style, ..
        } = self;
        *hero_vehicle_style = style;
    }

    /// Constructs a fresh `OpenWorldCityTemplate3D` containing procedural meshes, BVHs, and pre-baked static GPU vertex buffers.
    ///
    /// # Returns
    ///
    /// - `OpenWorldCityTemplate3D` - Complete immutable open-world city prototype.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    fn build_open_world_city_template() -> OpenWorldCityTemplate3D {
        let world: Self = Self::build_open_world_city_uncached();
        let rev: u64 = Self::allocate_gpu_mesh_revision();
        let (gpu_mesh_buffer, gpu_mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
            world.build_gpu_mesh_buffer(rev);
        OpenWorldCityTemplate3D {
            world,
            gpu_mesh_buffer,
            gpu_mesh_ranges,
        }
    }

    /// Invokes `visitor` with a shared reference to the cached Vice Boulevard city template, constructing procedural meshes, BVHs, and static GPU vertex buffers once on first call.
    ///
    /// # Arguments
    ///
    /// - `F` - Closure consuming `&OpenWorldCityTemplate3D`.
    ///
    /// # Returns
    ///
    /// - `R` - Value returned by `visitor`.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    fn with_open_world_city_template<F, R>(visitor: F) -> R
    where
        F: FnOnce(&OpenWorldCityTemplate3D) -> R,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let tpl: &OpenWorldCityTemplate3D =
                OPEN_WORLD_CITY_TEMPLATE.get_or_init(Self::build_open_world_city_template);
            visitor(tpl)
        }
        #[cfg(target_arch = "wasm32")]
        {
            OPEN_WORLD_CITY_TEMPLATE_WASM.with(
                |slot: &RefCell<Option<OpenWorldCityTemplate3D>>| -> R {
                    if let Ok(mut guard) = slot.try_borrow_mut() {
                        if guard.is_none() {
                            *guard = Some(Self::build_open_world_city_template());
                        }
                        if let Some(tpl) = guard.as_ref() {
                            return visitor(tpl);
                        }
                    }
                    let fallback: OpenWorldCityTemplate3D = Self::build_open_world_city_template();
                    visitor(&fallback)
                },
            )
        }
    }

    /// Builds a coastal closed-loop 962m metropolitan open-world circuit featuring six sculpted architectural building archetypes, an inner landmark skyline island, an open sunlit eastern ocean waterfront promenade, dynamic rigid-body boulevard and off-road NPC traffic, and selectable Aventador SVJ / Shelby GT500 Cobra hero supercars.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated open-world 3D coastal city ready for real-time PBR + Ray Tracing.
    #[must_use]
    pub fn create_open_world_city() -> Self {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            Self::build_open_world_city_uncached()
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            Self::with_open_world_city_template(|tpl: &OpenWorldCityTemplate3D| tpl.world.clone())
        }
    }

    /// Returns `true` when the process-wide Vice Boulevard open-world city template has already finished initializing in memory.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `create_open_world_city_with_gpu_cache` can install in O(1) with zero cold build stall.
    #[must_use]
    pub fn is_open_world_city_template_ready() -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            OPEN_WORLD_CITY_TEMPLATE.get().is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            OPEN_WORLD_CITY_TEMPLATE_WASM.with(|slot: &RefCell<Option<OpenWorldCityTemplate3D>>| {
                slot.try_borrow()
                    .is_ok_and(|guard: Ref<'_, Option<OpenWorldCityTemplate3D>>| guard.is_some())
            })
        }
    }

    /// Pre-warms the process-wide Vice Boulevard open-world city template on a detached background OS thread so entering `/game3d` installs instantaneously with zero route-transition stutter.
    pub fn prewarm_open_world_city_template_async() {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if OPEN_WORLD_CITY_TEMPLATE.get().is_some() {
                return;
            }
            let _: JoinHandle<()> = spawn(|| {
                let _: &OpenWorldCityTemplate3D =
                    OPEN_WORLD_CITY_TEMPLATE.get_or_init(Self::build_open_world_city_template);
            });
        }
    }

    /// Clones the cached Vice Boulevard open-world city together with its pre-baked static GPU vertex buffer in O(1) `Arc::clone`, avoiding main-thread vertex packing stutters on `/game3d` entry.
    ///
    /// # Returns
    ///
    /// - `(Self, Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>)` - Ready-to-render 3D city plus shared static GPU mesh buffer and per-mesh vertex ranges.
    #[must_use]
    pub fn create_open_world_city_with_gpu_cache()
    -> (Self, Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let template: OpenWorldCityTemplate3D = OpenWorldCityTemplate3D {
                world: Self::build_open_world_city_uncached(),
                gpu_mesh_buffer: Arc::new(GpuWorld3dMeshBuffer::default()),
                gpu_mesh_ranges: Vec::new(),
            };
            (
                template.world,
                template.gpu_mesh_buffer,
                template.gpu_mesh_ranges,
            )
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            Self::with_open_world_city_template(|tpl: &OpenWorldCityTemplate3D| {
                (
                    tpl.world.clone(),
                    Arc::clone(&tpl.gpu_mesh_buffer),
                    tpl.gpu_mesh_ranges.clone(),
                )
            })
        }
    }

    /// Constructs the procedural Vice Boulevard 3D city from scratch with pre-sized buffers for one-time initialization into `OPEN_WORLD_CITY_TEMPLATE`.
    ///
    /// # Returns
    ///
    /// - `Self` - Freshly assembled open-world 3D city with static and dynamic BVHs built.
    #[must_use]
    fn build_open_world_city_uncached() -> Self {
        let mut world: Self = Self::default();
        world.get_mut_mesh_library().reserve(16);
        world.get_mut_objects().reserve(144);
        world.get_mut_point_lights().reserve(16);
        world.get_mut_spot_lights().reserve(4);
        {
            let Self {
                traffic_vehicles, ..
            } = &mut world;
            traffic_vehicles.reserve(8);
        }
        let ground_w: f32 = CITY_GROUND_X_MAX - CITY_GROUND_X_MIN;
        let ground_d: f32 = CITY_GROUND_Z_MAX - CITY_GROUND_Z_MIN;
        let ground_cx: f32 = (CITY_GROUND_X_MIN + CITY_GROUND_X_MAX) * 0.5;
        let ground_cz: f32 = (CITY_GROUND_Z_MIN + CITY_GROUND_Z_MAX) * 0.5;
        let mut asphalt_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x424D5C), 0.08, 0.24, 0.62);
        let _: &mut PbrMaterial = asphalt_mat.set_surface_detail(SurfaceDetailMode::RoadSurface);
        let road_mesh: usize =
            world.register_mesh(MeshLodChain::from_mesh(build_carved_city_ground_mesh(
                CITY_GROUND_MESH_NAME,
                (CITY_GROUND_X_MIN, CITY_GROUND_X_MAX),
                (CITY_GROUND_Z_MIN, CITY_GROUND_Z_MAX),
                (ground_cx, ground_cz),
                asphalt_mat,
            )));
        let road_ground_idx: usize = world.spawn_object(
            CITY_GROUND_OBJ_NAME,
            road_mesh,
            Transform3D::new(Vec3::new(ground_cx, 0.0, ground_cz), 0.0, Vec3::splat(1.0)),
            asphalt_mat,
            false,
        );
        {
            let Self {
                road_ground_object_index,
                ..
            } = &mut world;
            *road_ground_object_index = Some(road_ground_idx);
        }
        let mut ocean_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x2E808E), 0.05, 0.06, 0.86);
        let _: &mut PbrMaterial = ocean_mat.set_surface_detail(SurfaceDetailMode::OceanWater);
        let ocean_lod0: Mesh3D = Mesh3D::coastal_ocean_ring(
            CITY_OCEAN_MESH_NAME,
            CITY_OCEAN_SPAN_M,
            ground_w * 0.5,
            ground_d * 0.5,
            64,
            ocean_mat,
        );
        let ocean_lod1: Mesh3D = Mesh3D::coastal_ocean_ring(
            &format!("{CITY_OCEAN_MESH_NAME}_{MESH_LOD1_SUFFIX}"),
            CITY_OCEAN_SPAN_M,
            ground_w * 0.5,
            ground_d * 0.5,
            24,
            ocean_mat,
        );
        let ocean_mesh: usize =
            world.register_mesh(MeshLodChain::from_two_levels(ocean_lod0, ocean_lod1));
        let _: usize = world.spawn_object(
            CITY_OCEAN_MESH_NAME,
            ocean_mesh,
            Transform3D::new(
                Vec3::new(ground_cx, CITY_OCEAN_SURFACE_Y, ground_cz),
                0.0,
                Vec3::splat(1.0),
            ),
            ocean_mat,
            false,
        );
        let stud_mat: PbrMaterial = PbrMaterial::neon(Color::hex(0xD99B26), 0.85);
        let stud_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            CITY_LANE_STUD_MESH_NAME,
            0.10,
            0.018,
            0.16,
            true,
            stud_mat,
        )));
        for iz in -7..=0 {
            let _: usize = world.spawn_object(
                &format!("stripe_{iz}"),
                stud_mesh,
                Transform3D::new(
                    Vec3::new(0.0, 0.008, (iz as f32) * 14.0),
                    0.0,
                    Vec3::splat(1.0),
                ),
                stud_mat,
                false,
            );
        }
        let unit_box: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            CITY_UNIT_BOX_MESH_NAME,
            1.0,
            1.0,
            1.0,
            true,
            PbrMaterial::default(),
        )));
        let neon_unit: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            CITY_NEON_SIGN_MESH_NAME,
            1.0,
            1.0,
            1.0,
            true,
            PbrMaterial::neon(Color::hex(0xFFD8A8), 1.6),
        )));
        let archetypes: [usize; 6] = world.register_building_archetypes();
        let palettes: [PbrMaterial; 6] = Self::curated_skyline_palettes();
        let neon_colors: [Color; 4] = [
            Color::hex(0xFFD8A8),
            Color::hex(0xFFE8C8),
            Color::hex(0xFFCA82),
            Color::hex(0xFFF0D8),
        ];
        let west_pattern: [(usize, f32, f32, f32); 9] = [
            (0, 46.0, 11.2, 12.0),
            (5, 20.0, 11.6, 12.4),
            (1, 38.0, 11.0, 11.8),
            (3, 34.0, 10.6, 11.8),
            (4, 48.0, 11.4, 11.4),
            (5, 22.0, 11.4, 12.2),
            (2, 54.0, 11.2, 11.2),
            (1, 40.0, 10.8, 12.0),
            (0, 44.0, 11.0, 11.6),
        ];
        let mut idx_counter: usize = 0;
        for side in [-1.0_f32, 1.0_f32] {
            for (row_i, row_z_idx) in (-4..=4_i32).enumerate() {
                let (base_arch, base_h, width_val, depth_val): (usize, f32, f32, f32) =
                    west_pattern[(row_i + if side > 0.0 { 2 } else { 0 }) % west_pattern.len()];
                let pos_z: f32 = (row_z_idx as f32) * 28.0 - 4.0;
                let pos_x: f32 = side * (22.0 + ((idx_counter % 3) as f32) * 1.1);
                let height_val: f32 = if side > 0.0 && base_arch != 5 {
                    base_h + 4.0
                } else {
                    base_h
                };
                let mat: PbrMaterial = palettes[(idx_counter * 5 + row_i) % palettes.len()];
                let _: usize = world.spawn_object(
                    &format!("tower_{idx_counter}"),
                    archetypes[base_arch],
                    Transform3D::new(
                        Vec3::new(pos_x, 0.0, pos_z),
                        0.0,
                        Vec3::new(width_val, height_val, depth_val),
                    ),
                    mat,
                    true,
                );
                idx_counter += 1;
            }
        }
        let inner_spine_specs: [(f32, f32, f32, f32, f32, usize, usize); 19] = [
            (64.0, -158.0, 14.0, 56.0, 14.0, 4, 1),
            (64.0, -116.0, 14.5, 68.0, 14.5, 0, 0),
            (54.0, -76.0, 13.0, 62.0, 13.0, 2, 2),
            (76.0, -76.0, 13.0, 52.0, 13.0, 1, 4),
            (64.0, -34.0, 15.0, 74.0, 15.0, 2, 5),
            (52.0, 10.0, 13.5, 58.0, 13.5, 3, 3),
            (78.0, 12.0, 13.5, 64.0, 13.5, 4, 1),
            (64.0, 56.0, 14.5, 70.0, 14.5, 0, 0),
            (54.0, 98.0, 13.0, 54.0, 13.0, 1, 2),
            (76.0, 100.0, 13.0, 48.0, 13.0, 3, 4),
            (64.0, 156.0, 14.0, 58.0, 14.0, 4, 5),
            (103.5, -112.0, 11.4, 34.0, 12.4, 5, 0),
            (103.5, -78.0, 11.6, 48.0, 11.6, 4, 4),
            (103.5, -44.0, 11.4, 24.0, 12.2, 5, 3),
            (103.5, -10.0, 11.8, 44.0, 12.0, 1, 1),
            (103.5, 24.0, 11.4, 38.0, 12.0, 3, 5),
            (103.5, 58.0, 11.6, 22.0, 12.2, 5, 0),
            (103.5, 92.0, 11.8, 46.0, 11.8, 0, 2),
            (103.5, 124.0, 11.4, 40.0, 11.4, 2, 4),
        ];
        for (l_idx, &(lx, lz, lw, lh, ld, l_arch, l_pal)) in inner_spine_specs.iter().enumerate() {
            let _: usize = world.spawn_object(
                &format!("landmark_tower_{l_idx}"),
                archetypes[l_arch],
                Transform3D::new(Vec3::new(lx, 0.0, lz), 0.0, Vec3::new(lw, lh, ld)),
                palettes[l_pal],
                true,
            );
        }
        let skyline_specs: [(f32, f32, f32, f32, usize, usize); 6] = [
            (-46.0, -96.0, 13.0, 56.0, 0, 2),
            (-46.0, -64.0, 12.5, 66.0, 2, 1),
            (-46.0, -32.0, 13.0, 52.0, 4, 4),
            (-46.0, 4.0, 12.5, 62.0, 1, 5),
            (-46.0, 40.0, 12.5, 50.0, 3, 3),
            (-46.0, 76.0, 13.0, 58.0, 0, 0),
        ];
        for (sky_idx, &(sx, sz, sw, sh, s_arch, s_pal)) in skyline_specs.iter().enumerate() {
            let _: usize = world.spawn_object(
                &format!("{CITY_SKYLINE_MESH_NAME}_{sky_idx}"),
                archetypes[s_arch],
                Transform3D::new(Vec3::new(sx, 0.0, sz), 0.0, Vec3::new(sw, sh, 13.0)),
                palettes[s_pal],
                true,
            );
        }
        let mut rim_serial: usize = 0;
        let rim_angles_deg: [f32; 7] = [44.0, 64.0, 84.0, 104.0, 124.0, 144.0, 164.0];
        for (turn_idx, &turn_sign_z) in [-1.0_f32, 1.0_f32].iter().enumerate() {
            let center_z: f32 = turn_sign_z * CITY_LOOP_STRAIGHT_HALF_Z;
            for (ang_i, &deg) in rim_angles_deg.iter().enumerate() {
                let rad: f32 = deg.to_radians();
                let (sin_a, cos_a): (f32, f32) = rad.sin_cos();
                let ring_r: f32 = 99.0 + ((ang_i % 2) as f32) * 3.5;
                let rx: f32 = CITY_LOOP_CENTER_X + ring_r * cos_a;
                let rz: f32 = center_z + turn_sign_z * ring_r * sin_a;
                let yaw_rim: f32 = if turn_sign_z < 0.0 {
                    rad - FRAC_PI_2
                } else {
                    FRAC_PI_2 - rad
                };
                let arch_i: usize = (rim_serial + turn_idx * 2) % archetypes.len();
                let height_m: f32 = if arch_i == 5 {
                    24.0
                } else {
                    36.0 + ((rim_serial * 7) % 4) as f32 * 8.0
                };
                let _: usize = world.spawn_object(
                    &format!("rim_tower_{rim_serial}"),
                    archetypes[arch_i],
                    Transform3D::new(
                        Vec3::new(rx, 0.0, rz),
                        yaw_rim,
                        Vec3::new(11.5, height_m, 11.5),
                    ),
                    palettes[(rim_serial + 1) % palettes.len()],
                    true,
                );
                rim_serial += 1;
            }
        }
        let seawall_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x64788E), 0.10, 0.60, 0.20);
        let mut wall_serial: usize = 0;
        let _: usize = world.spawn_object(
            &format!("{CITY_SEAWALL_MESH_NAME}_{wall_serial}"),
            unit_box,
            Transform3D::new(
                Vec3::new(146.0, 0.0, 0.0),
                0.0,
                Vec3::new(2.4, 1.15, CITY_LOOP_STRAIGHT_HALF_Z * 2.0 + 4.0),
            ),
            seawall_mat,
            true,
        );
        wall_serial += 1;
        for &turn_sign_z in [-1.0_f32, 1.0_f32].iter() {
            let center_z: f32 = turn_sign_z * CITY_LOOP_STRAIGHT_HALF_Z;
            let seg_count: usize = 10;
            for seg_i in 0..seg_count {
                let deg: f32 = 3.0 + (seg_i as f32) * 6.0;
                let rad: f32 = deg.to_radians();
                let (sin_a, cos_a): (f32, f32) = rad.sin_cos();
                let wall_r: f32 = 79.0;
                let wx: f32 = CITY_LOOP_CENTER_X + wall_r * cos_a;
                let wz: f32 = center_z + turn_sign_z * wall_r * sin_a;
                let wall_yaw: f32 = if turn_sign_z < 0.0 { rad } else { -rad };
                let _: usize = world.spawn_object(
                    &format!("{CITY_SEAWALL_MESH_NAME}_{wall_serial}"),
                    unit_box,
                    Transform3D::new(Vec3::new(wx, 0.0, wz), wall_yaw, Vec3::new(2.2, 1.15, 8.05)),
                    seawall_mat,
                    true,
                );
                wall_serial += 1;
            }
        }
        let mut palm_chain: MeshLodChain =
            MeshLodChain::single_level(Mesh3D::palm_tree(CITY_PALM_MESH_NAME));
        palm_chain
            .get_mut_levels()
            .push(Mesh3D::palm_tree_lod1(CITY_PALM_MESH_NAME));
        let palm_mesh: usize = world.register_mesh(palm_chain);
        let mut palm_frond_mat: PbrMaterial =
            PbrMaterial::pbr(Color::hex(0x2E7432), 0.02, 0.66, 0.05);
        let _: &mut PbrMaterial =
            palm_frond_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
        let palm_z_positions: [f32; 6] = [-102.0, 94.0, 66.0, 124.0, -134.0, 146.0];
        for (palm_row, &palm_z) in palm_z_positions.iter().enumerate() {
            for side_idx in 0..2usize {
                let side_sign: f32 = if side_idx == 0 { -1.0 } else { 1.0 };
                let yaw_palm: f32 = (palm_row as f32) * 0.95
                    + (side_idx as f32) * 2.1
                    + if side_idx == 0 { 0.35 } else { -0.35 };
                let scale_palm: f32 = 0.94 + ((palm_row + side_idx) % 3) as f32 * 0.08;
                let _: usize = world.spawn_object(
                    &format!("palm_{palm_row}_{side_idx}"),
                    palm_mesh,
                    Transform3D::new(
                        Vec3::new(side_sign * 12.0, 0.0, palm_z),
                        yaw_palm,
                        Vec3::splat(scale_palm),
                    ),
                    palm_frond_mat,
                    true,
                );
            }
        }
        for coast_i in 0..10usize {
            let cz: f32 = -124.0 + (coast_i as f32) * 27.5;
            let yaw_p: f32 = (coast_i as f32) * 0.72 + 1.2;
            let scale_p: f32 = 0.96 + (coast_i % 3) as f32 * 0.07;
            let _: usize = world.spawn_object(
                &format!("waterfront_palm_{coast_i}"),
                palm_mesh,
                Transform3D::new(Vec3::new(139.8, 0.0, cz), yaw_p, Vec3::splat(scale_p)),
                palm_frond_mat,
                true,
            );
        }
        let arch_frame_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x1E2228), 0.78, 0.32, 0.48);
        for (arch_idx, &arch_z) in [-36.0_f32, 48.0_f32, 108.0_f32].iter().enumerate() {
            let arch_neon: PbrMaterial =
                PbrMaterial::neon(neon_colors[arch_idx % neon_colors.len()], 2.1);
            let _: usize = world.spawn_object(
                &format!("arch_beam_{arch_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(0.0, 13.4, arch_z),
                    0.0,
                    Vec3::new(23.0, 0.58, 0.72),
                ),
                arch_frame_mat,
                true,
            );
            let _: usize = world.spawn_object(
                &format!("arch_glow_{arch_idx}"),
                neon_unit,
                Transform3D::new(
                    Vec3::new(0.0, 13.08, arch_z),
                    0.0,
                    Vec3::new(21.2, 0.24, 0.34),
                ),
                arch_neon,
                true,
            );
            for side in [-1.0_f32, 1.0_f32] {
                let _: usize = world.spawn_object(
                    &format!("arch_pillar_{arch_idx}_{}", if side < 0.0 { 0 } else { 1 }),
                    unit_box,
                    Transform3D::new(
                        Vec3::new(side * 11.2, 0.0, arch_z),
                        0.0,
                        Vec3::new(0.58, 13.385, 0.64),
                    ),
                    arch_frame_mat,
                    true,
                );
            }
        }
        let tunnel_plinth_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x767A7E), 0.72);
        let tunnel_wall_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xB4B8BE), 0.64);
        let tunnel_cornice_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x4A4E54), 0.76);
        let tunnel_ceil_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x1E2024), 0.84);
        let tunnel_rail_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x666C74), 0.38);
        let tunnel_led_mat: PbrMaterial = PbrMaterial::neon(Color::hex(0xFFFBF2), 7.2);
        let tunnel_fan_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x6C7076), 0.42);
        let barrier_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x464B52), 0.78);
        let barrier_amber_mat: PbrMaterial = PbrMaterial::neon(Color::hex(0xF5B856), 2.8);
        let sign_light_mat: PbrMaterial = PbrMaterial::neon(Color::hex(0xE8EEF6), 1.45);
        let mut sign_slate_mat: PbrMaterial =
            PbrMaterial::pbr(Color::hex(0x283C54), 0.24, 0.28, 0.42);
        let _: &mut PbrMaterial = sign_slate_mat.set_emissive(Vec3::new(0.14, 0.22, 0.34));
        let tunnel_z_mid: f32 = -58.5;
        let tunnel_len: f32 = 36.0;
        let _: usize = world.spawn_object(
            CITY_OBJ_MINATO_TUNNEL_CEILING,
            unit_box,
            Transform3D::new(
                Vec3::new(0.0, 6.56, tunnel_z_mid),
                0.0,
                Vec3::new(23.2, 0.56, tunnel_len),
            ),
            tunnel_ceil_mat,
            true,
        );
        for (side_idx, side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
            let wall_x: f32 = side * 11.30;
            let _: usize = world.spawn_object(
                &format!("minato_tunnel_plinth_{side_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(wall_x, 0.0, tunnel_z_mid),
                    0.0,
                    Vec3::new(0.60, 1.32, tunnel_len),
                ),
                tunnel_plinth_mat,
                true,
            );
            let _: usize = world.spawn_object(
                &format!("minato_tunnel_midwall_{side_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(wall_x, 1.36, tunnel_z_mid),
                    0.0,
                    Vec3::new(0.56, 4.24, tunnel_len),
                ),
                tunnel_wall_mat,
                true,
            );
            let _: usize = world.spawn_object(
                &format!("minato_tunnel_cornice_{side_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(wall_x, 5.64, tunnel_z_mid),
                    0.0,
                    Vec3::new(0.64, 0.88, tunnel_len),
                ),
                tunnel_cornice_mat,
                true,
            );
            for (rail_idx, rail_y) in [0.82_f32, 1.48_f32].iter().enumerate() {
                let _: usize = world.spawn_object(
                    &format!("minato_tunnel_rail_{side_idx}_{rail_idx}"),
                    unit_box,
                    Transform3D::new(
                        Vec3::new(side * 10.80, *rail_y, tunnel_z_mid),
                        0.0,
                        Vec3::new(0.12, 0.14, tunnel_len),
                    ),
                    tunnel_rail_mat,
                    true,
                );
            }
            let _: usize = world.spawn_object(
                &format!("wangan_barrier_{side_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(side * 10.50, 0.0, -78.2),
                    0.0,
                    Vec3::new(0.50, 0.90, 2.2),
                ),
                barrier_mat,
                true,
            );
        }
        for bay in 0..3usize {
            let bz: f32 = -46.5 - (bay as f32) * 12.0;
            for (side_idx, side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
                let _: usize = world.spawn_object(
                    &format!("minato_tunnel_led_{bay}_{side_idx}"),
                    neon_unit,
                    Transform3D::new(
                        Vec3::new(side * 4.2, 6.38, bz),
                        0.0,
                        Vec3::new(0.42, 0.10, 4.6),
                    ),
                    tunnel_led_mat,
                    true,
                );
                let _: usize = world.spawn_object(
                    &format!("minato_tunnel_pilaster_{bay}_{side_idx}"),
                    unit_box,
                    Transform3D::new(
                        Vec3::new(side * 10.78, 1.66, bz),
                        0.0,
                        Vec3::new(0.22, 3.90, 0.38),
                    ),
                    tunnel_plinth_mat,
                    true,
                );
            }
            if bay % 2 == 1 {
                for (fan_idx, fx) in [-1.85_f32, 1.85_f32].iter().enumerate() {
                    let _: usize = world.spawn_object(
                        &format!("minato_tunnel_fan_{bay}_{fan_idx}"),
                        unit_box,
                        Transform3D::new(
                            Vec3::new(*fx, 5.72, bz + 4.5),
                            0.0,
                            Vec3::new(0.95, 0.72, 2.2),
                        ),
                        tunnel_fan_mat,
                        true,
                    );
                }
            }
        }
        for (side_idx, side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
            let _: usize = world.spawn_object(
                &format!("wangan_barrier_amber_0_{side_idx}"),
                neon_unit,
                Transform3D::new(
                    Vec3::new(side * 10.14, 0.48, -78.2),
                    0.0,
                    Vec3::new(0.08, 0.10, 1.50),
                ),
                barrier_amber_mat,
                true,
            );
        }
        for (sign_idx, sign_side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
            let plaque_mat: PbrMaterial = if sign_idx == 0 {
                sign_light_mat
            } else {
                sign_slate_mat
            };
            let _: usize = world.spawn_object(
                &format!("wangan_vertical_sign_{sign_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(sign_side * 12.6, 3.2, -41.2),
                    0.0,
                    Vec3::new(0.24, 4.2, 1.10),
                ),
                plaque_mat,
                true,
            );
        }
        let aventador_mat: PbrMaterial =
            Self::hero_vehicle_material(HeroVehicleStyle::AventadorV12);
        let shelby_mat: PbrMaterial = Self::hero_vehicle_material(HeroVehicleStyle::ShelbyCobra);
        let aventador_mesh: usize = world.register_mesh(MeshLodChain::single_level(
            build_lamborghini_chassis_mesh(CITY_MESH_AVENTADOR, aventador_mat),
        ));
        let shelby_mesh: usize = world.register_mesh(MeshLodChain::single_level(
            build_mustang_s650_chassis_mesh(CITY_MESH_SHELBY, shelby_mat),
        ));
        let aventador_cockpit_mesh: usize =
            world.register_mesh(MeshLodChain::single_level(build_lamborghini_cockpit_mesh(
                &format!("{CITY_MESH_AVENTADOR}_cockpit"),
                aventador_mat,
            )));
        let shelby_cockpit_mesh: usize = world.register_mesh(MeshLodChain::single_level(
            build_mustang_s650_cockpit_mesh(&format!("{CITY_MESH_SHELBY}_cockpit"), shelby_mat),
        ));
        let npc_default_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x3B4048), 0.48, 0.16, 0.54);
        let npc_sedan_mesh: usize =
            world.register_mesh(MeshLodChain::with_mid_lod(build_npc_chassis_mesh(
                SculptedVehicleKind::NpcSedan,
                CITY_MESH_NPC_SEDAN,
                npc_default_mat,
            )));
        let npc_coupe_mesh: usize =
            world.register_mesh(MeshLodChain::with_mid_lod(build_npc_chassis_mesh(
                SculptedVehicleKind::NpcCoupe,
                CITY_MESH_NPC_COUPE,
                npc_default_mat,
            )));
        let npc_suv_mesh: usize =
            world.register_mesh(MeshLodChain::with_mid_lod(build_npc_chassis_mesh(
                SculptedVehicleKind::NpcSuv,
                CITY_MESH_NPC_SUV,
                npc_default_mat,
            )));
        let lambo_wheel_proto: Mesh3D = build_lamborghini_wheel_mesh(WHEEL_MESH_LAMBORGHINI);
        let lambo_wheel_mat: PbrMaterial = lambo_wheel_proto.get_material();
        let lambo_wheel_mesh: usize =
            world.register_mesh(MeshLodChain::single_level(lambo_wheel_proto));
        let mustang_wheel_proto: Mesh3D = build_mustang_s650_wheel_mesh(WHEEL_MESH_MUSTANG);
        let mustang_wheel_mat: PbrMaterial = mustang_wheel_proto.get_material();
        let mustang_wheel_mesh: usize =
            world.register_mesh(MeshLodChain::single_level(mustang_wheel_proto));
        let npc_sedan_wheel_proto: Mesh3D =
            build_npc_wheel_mesh(SculptedVehicleKind::NpcSedan, WHEEL_MESH_NPC_SEDAN);
        let npc_wheel_mat: PbrMaterial = npc_sedan_wheel_proto.get_material();
        let npc_sedan_wheel_mesh: usize =
            world.register_mesh(MeshLodChain::with_mid_lod(npc_sedan_wheel_proto));
        let npc_coupe_wheel_mesh: usize = world.register_mesh(MeshLodChain::with_mid_lod(
            build_npc_wheel_mesh(SculptedVehicleKind::NpcCoupe, WHEEL_MESH_NPC_COUPE),
        ));
        let npc_suv_wheel_mesh: usize = world.register_mesh(MeshLodChain::with_mid_lod(
            build_npc_wheel_mesh(SculptedVehicleKind::NpcSuv, WHEEL_MESH_NPC_SUV),
        ));
        {
            let Self {
                hero_vehicle_meshes,
                hero_cockpit_meshes,
                hero_wheel_meshes,
                ..
            } = &mut world;
            hero_vehicle_meshes[0] = Some((aventador_mesh, aventador_mat));
            hero_vehicle_meshes[1] = Some((shelby_mesh, shelby_mat));
            hero_cockpit_meshes[0] = Some(aventador_cockpit_mesh);
            hero_cockpit_meshes[1] = Some(shelby_cockpit_mesh);
            hero_wheel_meshes[0] = Some((lambo_wheel_mesh, lambo_wheel_mat));
            hero_wheel_meshes[1] = Some((mustang_wheel_mesh, mustang_wheel_mat));
        }
        let car_idx: usize = world.spawn_object(
            CITY_OBJ_PLAYER_CAR,
            aventador_mesh,
            Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.1)),
            aventador_mat,
            true,
        );
        let _: bool = world.set_object_dynamic(car_idx, true);
        world.set_player_vehicle_index(Some(car_idx));
        let mut p_wheels: [Option<usize>; 4] = [None; 4];
        for (w_idx, slot_out) in p_wheels.iter_mut().enumerate() {
            let w_obj_id: usize = world.spawn_object(
                &format!("{PLAYER_WHEEL_OBJ_PREFIX}{w_idx}"),
                lambo_wheel_mesh,
                Transform3D::default(),
                lambo_wheel_mat,
                false,
            );
            let _: bool = world.set_object_dynamic(w_obj_id, true);
            *slot_out = Some(w_obj_id);
        }
        {
            let Self {
                player_wheel_objects,
                ..
            } = &mut world;
            *player_wheel_objects = p_wheels;
        }
        let _: bool = world.sync_vehicle_wheel_transforms(
            p_wheels,
            (Vec3::zero(), 0.0, 1.1),
            Self::hero_wheel_layout(HeroVehicleStyle::AventadorV12),
            (0.0, 0.0, 0.0),
            true,
        );
        let _: usize = world.add_point_light(PointLight3D::new(
            Vec3::new(0.0, 0.95, 2.9),
            Color::hex(0xCC1618),
            1.85,
            8.5,
        ));
        let flame_cone_mesh: usize = world.register_mesh(MeshLodChain::single_level(
            Self::build_volumetric_flame_cone_mesh(),
        ));
        let flame_init_mat: PbrMaterial = PbrMaterial::neon(Color::rgb(205, 244, 255), 4.2);
        let mut flame_slots: [Option<usize>; EXHAUST_TOTAL_FLAME_OBJECTS] =
            [None; EXHAUST_TOTAL_FLAME_OBJECTS];
        for (slot_idx, slot_entry) in flame_slots.iter_mut().enumerate() {
            let flame_obj_idx: usize = world.spawn_object(
                &format!("{EXHAUST_FLAME_OBJ_PREFIX}{slot_idx}"),
                flame_cone_mesh,
                Transform3D::new(Vec3::new(0.0, 0.5, 2.4), 0.0, Vec3::splat(0.01)),
                flame_init_mat,
                false,
            );
            let _: bool = world.set_object_dynamic(flame_obj_idx, true);
            *slot_entry = Some(flame_obj_idx);
        }
        {
            let Self {
                exhaust_flame_objects,
                exhaust_flame_visible,
                ..
            } = &mut world;
            *exhaust_flame_objects = flame_slots;
            *exhaust_flame_visible = [false; EXHAUST_TOTAL_FLAME_OBJECTS];
        }
        let traffic_specs: [(f32, f32, f32, SculptedVehicleKind, Color, f32, f32); 4] = [
            (
                156.0,
                5.6,
                -11.5,
                SculptedVehicleKind::NpcSedan,
                Color::hex(0xCFD6DF),
                0.48,
                0.18,
            ),
            (
                620.0,
                5.6,
                -11.5,
                SculptedVehicleKind::NpcCoupe,
                Color::hex(0x1C52A4),
                0.34,
                0.16,
            ),
            (
                164.0,
                -5.6,
                13.0,
                SculptedVehicleKind::NpcSuv,
                Color::hex(0x196238),
                0.28,
                0.16,
            ),
            (
                645.0,
                -5.6,
                13.0,
                SculptedVehicleKind::MustangS650,
                Color::hex(0xC42022),
                0.26,
                0.15,
            ),
        ];
        for (t_idx, &(start_s, lane_u, speed_mps, npc_kind, t_col, t_met, t_rough)) in
            traffic_specs.iter().enumerate()
        {
            let (t_pos, base_yaw): (Vec3, f32) = Self::loop_pose_at(start_s, lane_u);
            let face_yaw: f32 = if speed_mps >= 0.0 {
                base_yaw
            } else {
                base_yaw + PI
            };
            let (t_mesh, npc_wheel_mesh, npc_w_mat): (usize, usize, PbrMaterial) = match npc_kind {
                SculptedVehicleKind::LamborghiniRevuelto => {
                    (aventador_mesh, lambo_wheel_mesh, lambo_wheel_mat)
                }
                SculptedVehicleKind::MustangS650 => {
                    (shelby_mesh, mustang_wheel_mesh, mustang_wheel_mat)
                }
                SculptedVehicleKind::NpcSedan => {
                    (npc_sedan_mesh, npc_sedan_wheel_mesh, npc_wheel_mat)
                }
                SculptedVehicleKind::NpcCoupe => {
                    (npc_coupe_mesh, npc_coupe_wheel_mesh, npc_wheel_mat)
                }
                SculptedVehicleKind::NpcSuv => (npc_suv_mesh, npc_suv_wheel_mesh, npc_wheel_mat),
            };
            let tmat: PbrMaterial = PbrMaterial::pbr(t_col, t_met, t_rough, 0.54);
            let obj_id: usize = world.spawn_object(
                &format!("ai_traffic_{t_idx}"),
                t_mesh,
                Transform3D::new(t_pos, face_yaw, Vec3::splat(1.04)),
                tmat,
                true,
            );
            let _: bool = world.set_object_dynamic(obj_id, true);
            let mut npc_wheels: [Option<usize>; 4] = [None; 4];
            for (w_idx, slot_out) in npc_wheels.iter_mut().enumerate() {
                let w_obj_id: usize = world.spawn_object(
                    &format!("{NPC_WHEEL_OBJ_PREFIX}{t_idx}_{w_idx}"),
                    npc_wheel_mesh,
                    Transform3D::default(),
                    npc_w_mat,
                    false,
                );
                let _: bool = world.set_object_dynamic(w_obj_id, true);
                *slot_out = Some(w_obj_id);
            }
            let _: bool = world.sync_vehicle_wheel_transforms(
                npc_wheels,
                (t_pos, face_yaw, 1.04),
                npc_wheel_layout(npc_kind),
                (0.0, 0.0, 0.0),
                true,
            );
            let mut npc_entry: NpcVehicle3D =
                NpcVehicle3D::new_boulevard(obj_id, start_s, lane_u, speed_mps, face_yaw);
            npc_entry.set_wheel_object_indices(npc_wheels);
            npc_entry.set_vehicle_kind(npc_kind);
            let Self {
                traffic_vehicles, ..
            } = &mut world;
            traffic_vehicles.push(npc_entry);
        }
        let offroad_specs: [(Vec3, f32, u8, usize, f32, SculptedVehicleKind); 4] = [
            (
                Vec3::new(38.0, 0.0, -40.0),
                0.0,
                0,
                0,
                10.5,
                SculptedVehicleKind::NpcCoupe,
            ),
            (
                Vec3::new(91.0, 0.0, 40.0),
                PI,
                0,
                3,
                10.0,
                SculptedVehicleKind::NpcSedan,
            ),
            (
                Vec3::new(-72.0, 0.0, -30.0),
                PI,
                1,
                1,
                11.0,
                SculptedVehicleKind::NpcSuv,
            ),
            (
                Vec3::new(38.0, 0.0, 78.0),
                -FRAC_PI_2,
                2,
                1,
                9.5,
                SculptedVehicleKind::LamborghiniRevuelto,
            ),
        ];
        let offroad_finishes: [(Color, f32, f32); 4] = [
            (Color::hex(0x1E4B8E), 0.32, 0.16),
            (Color::hex(0xE8ECE8), 0.18, 0.16),
            (Color::hex(0x3A424E), 0.36, 0.15),
            (Color::hex(0xD48C18), 0.34, 0.16),
        ];
        for (o_idx, &(o_pos, o_yaw, route_id, wp_idx, o_speed, npc_kind)) in
            offroad_specs.iter().enumerate()
        {
            let (o_col, o_met, o_rough): (Color, f32, f32) = offroad_finishes[o_idx];
            let traffic_serial: usize = traffic_specs.len() + o_idx;
            let (o_mesh, npc_wheel_mesh, npc_w_mat): (usize, usize, PbrMaterial) = match npc_kind {
                SculptedVehicleKind::LamborghiniRevuelto => {
                    (aventador_mesh, lambo_wheel_mesh, lambo_wheel_mat)
                }
                SculptedVehicleKind::MustangS650 => {
                    (shelby_mesh, mustang_wheel_mesh, mustang_wheel_mat)
                }
                SculptedVehicleKind::NpcSedan => {
                    (npc_sedan_mesh, npc_sedan_wheel_mesh, npc_wheel_mat)
                }
                SculptedVehicleKind::NpcCoupe => {
                    (npc_coupe_mesh, npc_coupe_wheel_mesh, npc_wheel_mat)
                }
                SculptedVehicleKind::NpcSuv => (npc_suv_mesh, npc_suv_wheel_mesh, npc_wheel_mat),
            };
            let omat: PbrMaterial = PbrMaterial::pbr(o_col, o_met, o_rough, 0.54);
            let obj_id: usize = world.spawn_object(
                &format!("ai_traffic_{traffic_serial}"),
                o_mesh,
                Transform3D::new(o_pos, o_yaw, Vec3::splat(1.04)),
                omat,
                true,
            );
            let _: bool = world.set_object_dynamic(obj_id, true);
            let mut npc_wheels: [Option<usize>; 4] = [None; 4];
            for (w_idx, slot_out) in npc_wheels.iter_mut().enumerate() {
                let w_obj_id: usize = world.spawn_object(
                    &format!("{NPC_WHEEL_OBJ_PREFIX}{traffic_serial}_{w_idx}"),
                    npc_wheel_mesh,
                    Transform3D::default(),
                    npc_w_mat,
                    false,
                );
                let _: bool = world.set_object_dynamic(w_obj_id, true);
                *slot_out = Some(w_obj_id);
            }
            let _: bool = world.sync_vehicle_wheel_transforms(
                npc_wheels,
                (o_pos, o_yaw, 1.04),
                npc_wheel_layout(npc_kind),
                (0.0, 0.0, 0.0),
                true,
            );
            let mut npc_entry: NpcVehicle3D =
                NpcVehicle3D::new_free_roam(obj_id, route_id, wp_idx, o_speed, o_yaw);
            npc_entry.set_wheel_object_indices(npc_wheels);
            npc_entry.set_vehicle_kind(npc_kind);
            let Self {
                traffic_vehicles, ..
            } = &mut world;
            traffic_vehicles.push(npc_entry);
        }
        let lamp_palette: [Color; 4] = [
            Color::hex(0xFFD8A8),
            Color::hex(0xFFE8C8),
            Color::hex(0xFFCA82),
            Color::hex(0xFFF0D8),
        ];
        let lamp_z_rows: [f32; 4] = [-10.0, 18.0, 50.0, 74.0];
        for lamp_idx in 0..8usize {
            let side: f32 = if lamp_idx % 2 == 0 { -1.0 } else { 1.0 };
            let z_pos: f32 = lamp_z_rows[lamp_idx / 2];
            let lamp_color: Color = lamp_palette[lamp_idx % lamp_palette.len()];
            let _: usize = world.spawn_object(
                &format!("lamp_pole_{lamp_idx}"),
                unit_box,
                Transform3D::new(
                    Vec3::new(side * 10.65, 0.0, z_pos),
                    0.0,
                    Vec3::new(0.20, 6.26, 0.20),
                ),
                arch_frame_mat,
                true,
            );
            let _: usize = world.spawn_object(
                &format!("lamp_head_{lamp_idx}"),
                neon_unit,
                Transform3D::new(
                    Vec3::new(side * 10.15, 6.2, z_pos),
                    0.0,
                    Vec3::new(1.1, 0.18, 0.28),
                ),
                PbrMaterial::neon(lamp_color, 2.2),
                true,
            );
            let _: usize = world.add_point_light(PointLight3D::new(
                Vec3::new(side * 9.8, 6.2, z_pos),
                lamp_color,
                2.35,
                19.5,
            ));
        }
        let _: usize = world.add_spot_light(SpotLight3D::new(
            Vec3::new(-0.85, 0.95, -2.2),
            Vec3::new(0.0, -0.14, -1.0),
            Color::hex(0xFFF2D8),
            2.8,
            24.0,
            (14.0, 26.0),
        ));
        let _: usize = world.add_spot_light(SpotLight3D::new(
            Vec3::new(0.85, 0.95, -2.2),
            Vec3::new(0.0, -0.14, -1.0),
            Color::hex(0xFFF2D8),
            2.8,
            24.0,
            (14.0, 26.0),
        ));
        let exhaust_glow_idx: usize = world.add_point_light(PointLight3D::new(
            Vec3::new(0.0, 0.56, 2.9),
            Color::rgb(64, 210, 255),
            0.0,
            9.5,
        ));
        {
            let Self {
                exhaust_light_index,
                ..
            } = &mut world;
            *exhaust_light_index = Some(exhaust_glow_idx);
        }
        world.set_camera(Camera3D {
            position: Vec3::new(0.0, 1.85, 7.6),
            yaw: -FRAC_PI_2,
            pitch: -0.06,
            fov_deg: CAMERA_BASE_FOV_DEG,
            near: 0.3,
            far: 560.0,
        });
        populate_city_ecosystem_and_furniture(&mut world);
        world.sync_environment_lighting();
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        world.ensure_bvh();
        {
            let Self {
                dynamic_tris_scratch,
                ..
            } = &mut world;
            dynamic_tris_scratch.clear();
            dynamic_tris_scratch.shrink_to_fit();
        }
        world
    }

    /// Returns the number of autonomous rigid-body NPC vehicles registered in this world.
    ///
    /// # Returns
    ///
    /// - `usize` - Active autonomous NPC vehicle count.
    #[must_use]
    pub fn traffic_vehicle_count(&self) -> usize {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles.len()
    }

    /// Returns the scene object index for dynamic NPC vehicle `slot`.
    ///
    /// # Arguments
    ///
    /// - `usize` - NPC traffic slot index.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Owning object index in `World3D::objects`, if `slot` is valid.
    #[must_use]
    pub fn traffic_vehicle_object_index(&self, slot: usize) -> Option<usize> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles
            .get(slot)
            .map(NpcVehicle3D::get_object_index)
    }

    /// Returns the live rigid-body horizontal velocity of NPC vehicle `slot` in meters per second.
    ///
    /// # Arguments
    ///
    /// - `usize` - NPC traffic slot index.
    ///
    /// # Returns
    ///
    /// - `Option<Vec3>` - World-space velocity vector in meters per second.
    #[must_use]
    pub fn traffic_vehicle_velocity(&self, slot: usize) -> Option<Vec3> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles.get(slot).map(NpcVehicle3D::get_vel)
    }

    /// Returns the active angular spin rate of NPC vehicle `slot` in radians per second.
    ///
    /// # Arguments
    ///
    /// - `usize` - NPC traffic slot index.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Yaw spin rate in radians per second.
    #[must_use]
    pub fn traffic_vehicle_yaw_rate(&self, slot: usize) -> Option<f32> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles.get(slot).map(NpcVehicle3D::get_yaw_rate)
    }

    /// Returns whether NPC vehicle `slot` is operating in unrestricted off-road free-roam mode.
    ///
    /// # Arguments
    ///
    /// - `usize` - NPC traffic slot index.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - `true` when freely roaming off-road plazas and city grounds.
    #[must_use]
    pub fn traffic_vehicle_is_free_roam(&self, slot: usize) -> Option<bool> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles
            .get(slot)
            .map(NpcVehicle3D::get_free_roam_mode)
    }

    /// Returns the player vehicle's live world-space horizontal velocity vector in meters per second.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Player vehicle velocity `(vx, 0.0, vz)` in meters per second.
    #[must_use]
    pub fn player_velocity(&self) -> Vec3 {
        let Self { player_physics, .. } = self;
        player_physics.get_vel()
    }

    /// Returns the player vehicle's signed longitudinal velocity along its facing direction in meters per second (negative while reversing).
    ///
    /// # Returns
    ///
    /// - `f32` - Signed forward velocity in meters per second.
    #[must_use]
    pub fn player_forward_speed_mps(&self) -> f32 {
        let Some(car_idx) = self.vehicle_index() else {
            return 0.0;
        };
        let Some(car_obj) = self.get_objects().get(car_idx) else {
            return 0.0;
        };
        let yaw_rad: f32 = car_obj.get_transform().get_yaw_rad();
        let forward_dir: Vec3 = Vec3::new(-yaw_rad.sin(), 0.0, -yaw_rad.cos());
        self.player_velocity().dot(forward_dir)
    }

    /// Returns the canonical local-space sculpted wheel hub layout for hero vehicle `style`.
    ///
    /// # Arguments
    ///
    /// - `HeroVehicleStyle` - Target hero vehicle archetype.
    ///
    /// # Returns
    ///
    /// - `VehicleWheelLayout3D` - Local-space `[FL, FR, RL, RR]` wheel hub coordinates and rolling tire radius.
    #[must_use]
    pub(crate) fn hero_wheel_layout(style: HeroVehicleStyle) -> VehicleWheelLayout3D {
        match style {
            HeroVehicleStyle::AventadorV12 => lamborghini_wheel_layout(),
            HeroVehicleStyle::ShelbyCobra => mustang_s650_wheel_layout(),
        }
    }

    /// Samples the drivable ground elevation at `(world_east, world_north)`, applying carved river bathymetry only when the city river ecosystem is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `f32` - World east coordinate in meters.
    /// - `f32` - World north coordinate in meters.
    /// - `f32` - Current vehicle elevation in meters.
    ///
    /// # Returns
    ///
    /// - `f32` - Ground elevation in meters (`0.0` in flat worlds without a carved river).
    #[must_use]
    fn sample_ground_elevation(&self, world_east: f32, world_north: f32, current_elev: f32) -> f32 {
        if self
            .get_city_ecosystem()
            .get_river_water_objects()
            .is_empty()
        {
            0.0
        } else {
            city_vehicle_ground_height(world_east, world_north, current_elev)
        }
    }

    /// Evaluates 4-wheel terrain contact height, slope pitch, and slope roll for a vehicle at `(pos_east, pos_north, current_elev)` oriented by `yaw_rad`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `(f32, f32, f32)` - `(world_east, world_north, current_elev)` in meters.
    /// - `f32` - Vehicle heading yaw in radians.
    /// - `VehicleWheelLayout3D` - Four-corner wheel center layout.
    /// - `f32` - Uniform vehicle scale factor.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - `(mean_ground_elev, terrain_pitch_rad, terrain_roll_rad)`.
    #[must_use]
    fn sample_vehicle_terrain_pose(
        &self,
        pos: (f32, f32, f32),
        yaw_rad: f32,
        layout: VehicleWheelLayout3D,
        scale: f32,
    ) -> (f32, f32, f32) {
        if self
            .get_city_ecosystem()
            .get_river_water_objects()
            .is_empty()
        {
            return (0.0, 0.0, 0.0);
        }
        let (pos_east, pos_north, cur_elev): (f32, f32, f32) = pos;
        let right_east: f32 = yaw_rad.cos();
        let right_north: f32 = -yaw_rad.sin();
        let back_east: f32 = yaw_rad.sin();
        let back_north: f32 = yaw_rad.cos();
        let front_left_pos: Vec3 = layout.get_front_left();
        let front_right_pos: Vec3 = layout.get_front_right();
        let rear_left_pos: Vec3 = layout.get_rear_left();
        let rear_right_pos: Vec3 = layout.get_rear_right();
        let front_left_elev: f32 = city_vehicle_ground_height(
            pos_east
                + (right_east * front_left_pos.get_x() + back_east * front_left_pos.get_z())
                    * scale,
            pos_north
                + (right_north * front_left_pos.get_x() + back_north * front_left_pos.get_z())
                    * scale,
            cur_elev,
        );
        let front_right_elev: f32 = city_vehicle_ground_height(
            pos_east
                + (right_east * front_right_pos.get_x() + back_east * front_right_pos.get_z())
                    * scale,
            pos_north
                + (right_north * front_right_pos.get_x() + back_north * front_right_pos.get_z())
                    * scale,
            cur_elev,
        );
        let rear_left_elev: f32 = city_vehicle_ground_height(
            pos_east
                + (right_east * rear_left_pos.get_x() + back_east * rear_left_pos.get_z()) * scale,
            pos_north
                + (right_north * rear_left_pos.get_x() + back_north * rear_left_pos.get_z())
                    * scale,
            cur_elev,
        );
        let rear_right_elev: f32 = city_vehicle_ground_height(
            pos_east
                + (right_east * rear_right_pos.get_x() + back_east * rear_right_pos.get_z())
                    * scale,
            pos_north
                + (right_north * rear_right_pos.get_x() + back_north * rear_right_pos.get_z())
                    * scale,
            cur_elev,
        );
        let center_elev: f32 = city_vehicle_ground_height(pos_east, pos_north, cur_elev);
        let mean_four_wheel: f32 =
            (front_left_elev + front_right_elev + rear_left_elev + rear_right_elev) * 0.25;
        let ground_elev: f32 = mean_four_wheel.max(center_elev);
        let wheelbase: f32 =
            ((rear_left_pos.get_z() - front_left_pos.get_z()).abs() * scale).max(1.8);
        let track_width: f32 =
            ((front_right_pos.get_x() - front_left_pos.get_x()).abs() * scale).max(1.2);
        let front_elev: f32 = (front_left_elev + front_right_elev) * 0.5;
        let rear_elev: f32 = (rear_left_elev + rear_right_elev) * 0.5;
        let left_elev: f32 = (front_left_elev + rear_left_elev) * 0.5;
        let right_elev: f32 = (front_right_elev + rear_right_elev) * 0.5;
        let terrain_pitch: f32 = ((front_elev - rear_elev) / wheelbase)
            .atan()
            .clamp(-0.48, 0.48);
        let terrain_roll: f32 = ((right_elev - left_elev) / track_width)
            .atan()
            .clamp(-0.42, 0.42);
        (ground_elev, terrain_pitch, terrain_roll)
    }

    /// Synchronizes all 4 dynamic wheel `SceneObject3D` transforms for a vehicle, keeping every standalone real-meter tire planted cleanly on the ground at exact yaw-rotated chassis corners with zero wobble via `Quat::from_euler_yxz(car_yaw + steer, wheel_spin_rad, 0.0)`.
    ///
    /// # Arguments
    ///
    /// - `[Option<usize>; 4]` - Wheel object indices `[FL, FR, RL, RR]`.
    /// - `(Vec3, f32, f32)` - Vehicle `(position, yaw_rad, uniform_scale)`.
    /// - `VehicleWheelLayout3D` - Unscaled local sculpted wheel hub layout.
    /// - `(f32, f32, f32)` - Wheel `(rolling_spin_rad, front_steer_rad, water_fold_progress)` kinematics.
    /// - `bool` - Whether to bump `teleport_epoch` for discontinuous snap updates.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one wheel object transform was updated.
    fn sync_vehicle_wheel_transforms(
        &mut self,
        wheel_slots: [Option<usize>; 4],
        car_pose: (Vec3, f32, f32),
        layout: VehicleWheelLayout3D,
        wheel_kinematics: (f32, f32, f32),
        bump_teleport: bool,
    ) -> bool {
        let (car_pos, car_yaw, car_scale): (Vec3, f32, f32) = car_pose;
        let (wheel_spin_rad, front_steer_rad, water_fold_progress): (f32, f32, f32) =
            wheel_kinematics;
        let fold_clamped: f32 = water_fold_progress.clamp(0.0, 1.0);
        let fold_eased: f32 = fold_clamped * fold_clamped * (3.0 - 2.0 * fold_clamped);
        let (ground_elev, terrain_pitch, terrain_roll): (f32, f32, f32) = self
            .sample_vehicle_terrain_pose(
                (car_pos.get_x(), car_pos.get_z(), car_pos.get_y()),
                car_yaw,
                layout,
                car_scale,
            );
        let support_elev: f32 = ground_elev + (car_pos.get_y() - ground_elev) * fold_eased;
        let pitch_eff: f32 = terrain_pitch * (1.0 - fold_eased);
        let roll_eff: f32 = terrain_roll * (1.0 - fold_eased);
        let base_rot: Quat = Quat::from_euler_yxz(car_yaw, pitch_eff, roll_eff);
        let anchor_pos: Vec3 = Vec3::new(car_pos.get_x(), support_elev, car_pos.get_z());
        let corners: [Vec3; 4] = [
            layout.get_front_left(),
            layout.get_front_right(),
            layout.get_rear_left(),
            layout.get_rear_right(),
        ];
        let mut updated_any: bool = false;
        for (wheel_idx, obj_opt) in wheel_slots.into_iter().enumerate() {
            let Some(obj_idx) = obj_opt else {
                continue;
            };
            let is_front: bool = wheel_idx < 2;
            let side_sign: f32 = if wheel_idx % 2 == 0 { -1.0 } else { 1.0 };
            let raw_corner: Vec3 = corners[wheel_idx];
            let tucked_corner: Vec3 = Vec3::new(
                raw_corner.get_x() - side_sign * 0.14 * fold_eased,
                raw_corner.get_y() - 0.09 * fold_eased,
                raw_corner.get_z(),
            );
            let world_pos: Vec3 =
                anchor_pos.add(base_rot.rotate_vec3(tucked_corner.scale(car_scale)));
            let steer_angle: f32 = if is_front {
                front_steer_rad * (1.0 - fold_eased * 0.65)
            } else {
                0.0
            };
            let outward_flip: Quat = if side_sign < 0.0 {
                Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), PI)
            } else {
                Quat::identity()
            };
            let oriented_spin: f32 = if side_sign < 0.0 {
                -wheel_spin_rad
            } else {
                wheel_spin_rad
            };
            let local_wheel_rot: Quat = if fold_eased <= 1.0e-4 {
                let steer_quat: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), steer_angle);
                let spin_quat: Quat =
                    Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), oriented_spin);
                steer_quat.mul_quat(outward_flip).mul_quat(spin_quat)
            } else {
                let steer_quat: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), steer_angle);
                let fold_quat: Quat = Quat::from_axis_angle(
                    Vec3::new(0.0, 0.0, 1.0),
                    -side_sign * FRAC_PI_2 * fold_eased,
                );
                let spin_quat: Quat =
                    Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), oriented_spin);
                steer_quat
                    .mul_quat(fold_quat)
                    .mul_quat(outward_flip)
                    .mul_quat(spin_quat)
            };
            let wheel_rot: Quat = base_rot.mul_quat(local_wheel_rot);
            let width_scale: f32 = if is_front { 0.92 } else { 1.12 };
            let wheel_tr: Transform3D = Transform3D::from_trs(
                world_pos,
                wheel_rot,
                Vec3::new(car_scale * width_scale, car_scale, car_scale),
            );
            let mesh_id_opt: Option<usize> = self
                .get_objects()
                .get(obj_idx)
                .map(SceneObject3D::get_mesh_id);
            if let Some(m_id) = mesh_id_opt {
                let local_b: AxisAlignedBox3D = self.local_bounds_for_mesh(m_id);
                let world_b: AxisAlignedBox3D = wheel_tr.transform_bounds(local_b);
                if let Some(obj_mut) = self.get_mut_objects().get_mut(obj_idx) {
                    obj_mut.set_transform(wheel_tr);
                    obj_mut.set_world_bounds(world_b);
                    if bump_teleport {
                        let next_ep: u32 = obj_mut.get_teleport_epoch().wrapping_add(1);
                        obj_mut.set_teleport_epoch(next_ep);
                    }
                    updated_any = true;
                }
            }
        }
        updated_any
    }

    /// Returns the player vehicle's cumulative physical wheel rolling angle in radians around the local X axle.
    ///
    /// # Returns
    ///
    /// - `f32` - Cumulative wheel spin angle in radians (decreases driving forward, increases reversing).
    #[must_use]
    pub fn player_wheel_spin_rad(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_wheel_spin_rad()
    }

    /// Returns the player vehicle's active physical front-wheel steering yaw angle in radians.
    ///
    /// # Returns
    ///
    /// - `f32` - Front-wheel steering offset in `[-0.48, +0.48]` radians.
    #[must_use]
    pub fn player_front_steer_rad(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_front_steer_rad()
    }

    /// Returns the player vehicle's amphibious horizontal wheel fold progress in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - `0.0` on dry land, `1.0` when all four wheels are folded 90 degrees horizontally on water.
    #[must_use]
    pub fn player_water_fold_progress(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_water_fold_t()
    }

    /// Returns whether the player vehicle is currently floating in amphibious hydroplane mode over river or ocean water.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when buoyantly supported by river or ocean water.
    #[must_use]
    pub fn player_on_water(&self) -> bool {
        let Self { player_physics, .. } = self;
        player_physics.get_on_water()
    }

    /// Returns the total number of registered knockable street props and crushable flora patches in the city ecosystem.
    ///
    /// # Returns
    ///
    /// - `usize` - Total interactive prop count.
    #[must_use]
    pub fn interactive_prop_count(&self) -> usize {
        self.get_city_ecosystem().get_interactive_props().len()
    }

    /// Returns the count of interactive props currently knocked over or actively crushed under vehicles.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of disturbed interactive props.
    #[must_use]
    pub fn disturbed_interactive_prop_count(&self) -> usize {
        self.get_city_ecosystem()
            .get_interactive_props()
            .iter()
            .filter(|prop: &&InteractiveProp3D| {
                prop.get_knocked() || prop.get_crush_amount() > 0.15
            })
            .count()
    }

    /// Returns the live world-space `(oriented_box, velocity)` of traffic vehicle `slot_idx` when valid.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `usize` - Index inside `traffic_vehicles`.
    ///
    /// # Returns
    ///
    /// - `Option<(OrientedBox3D, Vec3)>` - Vehicle oriented bounding box and linear velocity in meters per second.
    #[must_use]
    pub(crate) fn traffic_vehicle_obb_kinematics(
        &self,
        slot_idx: usize,
    ) -> Option<(OrientedBox3D, Vec3)> {
        let Self {
            traffic_vehicles, ..
        } = self;
        let npc: &NpcVehicle3D = traffic_vehicles.get(slot_idx)?;
        let obj: &SceneObject3D = self.get_objects().get(npc.get_object_index())?;
        let local_bounds: AxisAlignedBox3D = self
            .get_mesh_library()
            .get(obj.get_mesh_id())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| {
                AxisAlignedBox3D::new(Vec3::new(-0.95, 0.0, -2.2), Vec3::new(0.95, 1.4, 2.2))
            });
        Some((
            obj.get_transform().to_oriented_box(local_bounds),
            npc.get_vel(),
        ))
    }

    /// Returns the active `(player_obj_idx, cockpit_mesh_id)` override when `CameraMode3D::Cockpit` is active so both GPU and CPU renderers swap in the open-windshield cockpit interior mesh.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - `(player_object_index, cockpit_mesh_id)` when cockpit mode is active and registered.
    #[must_use]
    pub(crate) fn active_cockpit_mesh_override(&self) -> Option<(usize, usize)> {
        if self.active_camera_mode() != CameraMode3D::Cockpit {
            return None;
        }
        let car_idx: usize = self.vehicle_index()?;
        let slot_idx: usize = match self.get_hero_vehicle_style() {
            HeroVehicleStyle::AventadorV12 => 0,
            HeroVehicleStyle::ShelbyCobra => 1,
        };
        let Self {
            hero_cockpit_meshes,
            ..
        } = self;
        let cockpit_id: usize = hero_cockpit_meshes[slot_idx]?;
        Some((car_idx, cockpit_id))
    }

    /// Applies subtle tactile momentum drag and camera shake feedback when the player vehicle knocks over a street prop.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `f32` - Velocity retention multiplier in `(0.0, 1.0]`.
    /// - `f32` - Minimum camera shake amplitude in `[0.0, 1.0]`.
    pub(crate) fn apply_player_prop_impact_feedback(&mut self, speed_scale: f32, shake_amp: f32) {
        let Self { player_physics, .. } = self;
        let scaled_vel: Vec3 = player_physics.get_vel().scale(speed_scale.clamp(0.85, 1.0));
        player_physics.set_vel(scaled_vel);
        let next_shake: f32 = player_physics
            .get_camera_shake()
            .max(shake_amp.clamp(0.0, 0.5));
        player_physics.set_camera_shake(next_shake);
    }

    /// Returns the four dynamic wheel `SceneObject3D` indices `[FL, FR, RL, RR]` mounted on the player vehicle.
    ///
    /// # Returns
    ///
    /// - `[Option<usize>; 4]` - Player wheel object indices.
    #[must_use]
    pub fn player_wheel_object_indices(&self) -> [Option<usize>; 4] {
        let Self {
            player_wheel_objects,
            ..
        } = self;
        *player_wheel_objects
    }

    /// Returns the cumulative physical wheel spin angle in radians for NPC traffic vehicle `slot`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based NPC vehicle slot index.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Cumulative wheel spin angle in radians if `slot` exists.
    #[must_use]
    pub fn traffic_vehicle_wheel_spin_rad(&self, slot: usize) -> Option<f32> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles
            .get(slot)
            .map(NpcVehicle3D::get_wheel_spin_rad)
    }

    /// Returns the active front-wheel steering yaw angle in radians for NPC traffic vehicle `slot`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based NPC vehicle slot index.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Front-wheel steering offset in radians if `slot` exists.
    #[must_use]
    pub fn traffic_vehicle_front_steer_rad(&self, slot: usize) -> Option<f32> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles
            .get(slot)
            .map(NpcVehicle3D::get_front_steer_rad)
    }

    /// Returns the four dynamic wheel `SceneObject3D` indices `[FL, FR, RL, RR]` mounted on NPC traffic vehicle `slot`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based NPC vehicle slot index.
    ///
    /// # Returns
    ///
    /// - `Option<[Option<usize>; 4]>` - NPC wheel object indices if `slot` exists.
    #[must_use]
    pub fn traffic_vehicle_wheel_object_indices(&self, slot: usize) -> Option<[Option<usize>; 4]> {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles
            .get(slot)
            .map(NpcVehicle3D::get_wheel_object_indices)
    }

    /// Returns the local-space exhaust pipe tip coordinates `[x, y, z]` aligned to `style`.
    ///
    /// # Arguments
    ///
    /// - `HeroVehicleStyle` - Active hero vehicle bodywork archetype.
    ///
    /// # Returns
    ///
    /// - `&'static [[f32; 3]]` - Two high central rear-deck tips for Lamborghini or four outboard low-diffuser tips for Mustang S650.
    #[must_use]
    pub fn hero_exhaust_tips_local(style: HeroVehicleStyle) -> &'static [[f32; 3]] {
        match style {
            HeroVehicleStyle::AventadorV12 => &LAMBORGHINI_EXHAUST_TIPS_LOCAL,
            HeroVehicleStyle::ShelbyCobra => &MUSTANG_S650_EXHAUST_TIPS_LOCAL,
        }
    }

    /// Builds the closed, smooth-normal, 6-ring Mach-diamond volumetric exhaust afterburner flame cone mesh extending along `+Z` from `z = -0.05` inside the tailpipe to a pointed apex at `z = 1.0`.
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Sculpted volumetric afterburner flame cone prototype mesh.
    #[must_use]
    fn build_volumetric_flame_cone_mesh() -> Mesh3D {
        let radial_segs: usize = 12;
        let profile: [(f32, f32); 6] = [
            (-0.05, 0.72),
            (0.08, 1.00),
            (0.28, 0.66),
            (0.48, 0.84),
            (0.74, 0.42),
            (1.00, 0.02),
        ];
        let mut vertices: Vec<Vertex3D> = Vec::with_capacity(profile.len() * radial_segs + 2);
        let mut indices: Vec<[u32; 3]> = Vec::with_capacity(profile.len() * radial_segs * 2);
        for (ring_idx, &(z_pos, rad)) in profile.iter().enumerate() {
            let dr_dz: f32 = if ring_idx == 0 {
                (profile[1].1 - rad) / (profile[1].0 - z_pos)
            } else if ring_idx + 1 == profile.len() {
                (rad - profile[ring_idx - 1].1) / (z_pos - profile[ring_idx - 1].0)
            } else {
                (profile[ring_idx + 1].1 - profile[ring_idx - 1].1)
                    / (profile[ring_idx + 1].0 - profile[ring_idx - 1].0)
            };
            for seg in 0..radial_segs {
                let theta: f32 = ((seg as f32) / (radial_segs as f32)) * (2.0 * PI);
                let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
                let pos: Vec3 = Vec3::new(rad * cos_t, rad * sin_t, z_pos);
                let nrm: Vec3 = Vec3::new(cos_t, sin_t, -dr_dz).normalize();
                vertices.push(Vertex3D::new(pos, nrm));
            }
        }
        let ring_count: usize = profile.len();
        for r in 0..(ring_count - 1) {
            let base0: u32 = (r * radial_segs) as u32;
            let base1: u32 = ((r + 1) * radial_segs) as u32;
            for seg in 0..radial_segs {
                let next_seg: usize = (seg + 1) % radial_segs;
                let a: u32 = base0 + (seg as u32);
                let b: u32 = base0 + (next_seg as u32);
                let c: u32 = base1 + (next_seg as u32);
                let d: u32 = base1 + (seg as u32);
                indices.push([a, b, d]);
                indices.push([b, c, d]);
            }
        }
        let base_cap_center: u32 = vertices.len() as u32;
        vertices.push(Vertex3D::new(
            Vec3::new(0.0, 0.0, profile[0].0),
            Vec3::new(0.0, 0.0, -1.0),
        ));
        let tip_cap_center: u32 = vertices.len() as u32;
        vertices.push(Vertex3D::new(
            Vec3::new(0.0, 0.0, profile[ring_count - 1].0),
            Vec3::new(0.0, 0.0, 1.0),
        ));
        let last_ring_base: u32 = ((ring_count - 1) * radial_segs) as u32;
        for seg in 0..radial_segs {
            let next_seg: usize = (seg + 1) % radial_segs;
            indices.push([base_cap_center, next_seg as u32, seg as u32]);
            indices.push([
                tip_cap_center,
                last_ring_base + (seg as u32),
                last_ring_base + (next_seg as u32),
            ]);
        }
        let mut mesh: Mesh3D = Mesh3D::from_parts(
            EXHAUST_FLAME_CONE_MESH_NAME.to_string(),
            vertices,
            indices,
            PbrMaterial::neon(Color::rgb(205, 244, 255), 4.2),
        );
        mesh.set_is_closed(false);
        mesh
    }

    /// Resets the player hero vehicle to the coastal boulevard starting grid with full nitro charge and cleared particle trails.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the player vehicle existed and was reset cleanly.
    pub fn reset_player_vehicle(&mut self) -> bool {
        let Some(car_idx) = self.vehicle_index() else {
            return false;
        };
        let spawn_transform: Transform3D =
            Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.1));
        if !self.teleport_object(car_idx, spawn_transform) {
            return false;
        }
        {
            let Self {
                player_physics,
                exhaust_flame_visible,
                exhaust_light_index,
                point_lights,
                ..
            } = self;
            *player_physics = PlayerVehiclePhysics3D::default();
            *exhaust_flame_visible = [false; EXHAUST_TOTAL_FLAME_OBJECTS];
            if let Some(light_idx) = *exhaust_light_index
                && let Some(light) = point_lights.get_mut(light_idx)
            {
                light.set_intensity(0.0);
                self.bump_lights_revision();
            }
        }
        let player_wheels: [Option<usize>; 4] = self.player_wheel_object_indices();
        let layout: VehicleWheelLayout3D = Self::hero_wheel_layout(self.get_hero_vehicle_style());
        let _: bool = self.sync_vehicle_wheel_transforms(
            player_wheels,
            (Vec3::zero(), 0.0, 1.1),
            layout,
            (0.0, 0.0, 0.0),
            true,
        );
        self.get_mut_niagara().clear();
        let mut reset_cam: Camera3D = self.get_camera();
        let (eye_pos, look_target, fov_deg, near_plane): (Vec3, Vec3, f32, f32) =
            match self.active_camera_mode() {
                CameraMode3D::Cockpit => {
                    let (eye_y, eye_z): (f32, f32) =
                        if self.get_hero_vehicle_style() == HeroVehicleStyle::ShelbyCobra {
                            (1.22, 0.14)
                        } else {
                            (1.04, -0.04)
                        };
                    (
                        Vec3::new(-0.34 * 1.1, eye_y * 1.1, eye_z * 1.1),
                        Vec3::new(-0.22 * 1.1, (eye_y - 0.10) * 1.1, -26.0),
                        CAMERA_BASE_FOV_DEG + 4.0,
                        0.08,
                    )
                }
                CameraMode3D::Hood => (
                    Vec3::new(0.0, 1.28, -1.55),
                    Vec3::new(0.0, 1.15, -24.0),
                    CAMERA_BASE_FOV_DEG,
                    0.30,
                ),
                _ => (
                    Vec3::new(0.0, 4.25, 9.8),
                    Vec3::new(0.0, 2.40, -16.0),
                    CAMERA_BASE_FOV_DEG,
                    0.30,
                ),
            };
        let look_dir: Vec3 = look_target.sub(eye_pos).normalize();
        reset_cam.set_position(eye_pos);
        reset_cam.set_yaw(look_dir.get_z().atan2(look_dir.get_x()));
        reset_cam.set_pitch(look_dir.get_y().clamp(-0.92, 0.92).asin());
        reset_cam.set_fov_deg(fov_deg);
        reset_cam.set_near(near_plane);
        self.set_camera(reset_cam);
        self.bump_world_revision();
        true
    }

    /// Returns the player vehicle's live horizontal speed in meters per second.
    ///
    /// # Returns
    ///
    /// - `f32` - Horizontal speed magnitude in meters per second.
    #[must_use]
    pub fn player_speed_mps(&self) -> f32 {
        let v: Vec3 = self.player_velocity();
        (v.get_x() * v.get_x() + v.get_z() * v.get_z()).sqrt()
    }

    /// Returns the player vehicle's live speed in kilometers per hour.
    ///
    /// # Returns
    ///
    /// - `f32` - Speed in kilometers per hour.
    #[must_use]
    pub fn player_speed_kmh(&self) -> f32 {
        self.player_speed_mps() * 3.6
    }

    /// Returns the player vehicle's active yaw angular velocity in radians per second.
    ///
    /// # Returns
    ///
    /// - `f32` - Active yaw rate in radians per second.
    #[must_use]
    pub fn player_yaw_rate(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_yaw_rate()
    }

    /// Returns `true` when Shift nitro boost is currently delivering extra thrust.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether nitro boost is active.
    #[must_use]
    pub fn player_boost_active(&self) -> bool {
        let Self { player_physics, .. } = self;
        player_physics.get_boost_active()
    }

    /// Returns the player vehicle's normalized turbo overdrive reserve gauge in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized boost gauge in `[0.0, 1.0]`.
    #[must_use]
    pub fn player_boost_charge(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_boost_charge()
    }

    /// Returns the player vehicle's smooth progressive turbocharger spool-up factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Smooth turbo spool factor in `[0.0, 1.0]`.
    #[must_use]
    pub fn player_boost_spool(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_boost_spool()
    }

    /// Returns `true` when an off-throttle lift or upshift exhaust backfire burst is currently firing.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether backfire crackle bursts are active.
    #[must_use]
    pub fn player_backfire_active(&self) -> bool {
        let Self { player_physics, .. } = self;
        player_physics.get_backfire_timer() > 0.0
    }

    /// Returns the active sequential gearbox gear index (`1..=6`) for the player supercar.
    ///
    /// # Returns
    ///
    /// - `u8` - Active gear index (`1..=6`).
    #[must_use]
    pub fn player_active_gear(&self) -> u8 {
        let Self { player_physics, .. } = self;
        player_physics.get_active_gear()
    }

    /// Returns the number of currently visible 3D volumetric exhaust flame cone layers attached to the player vehicle.
    ///
    /// # Returns
    ///
    /// - `usize` - Active volumetric exhaust flame cone count (`0..=12`).
    #[must_use]
    pub fn active_exhaust_flame_count(&self) -> usize {
        let Self {
            exhaust_flame_visible,
            ..
        } = self;
        exhaust_flame_visible
            .iter()
            .filter(|visible: &&bool| **visible)
            .count()
    }

    /// Returns the live luminous intensity of the dedicated dynamic rear exhaust afterburner glow light.
    ///
    /// # Returns
    ///
    /// - `f32` - Current exhaust point light intensity (`0.0` at idle).
    #[must_use]
    pub fn exhaust_glow_light_intensity(&self) -> f32 {
        let Self {
            exhaust_light_index,
            point_lights,
            ..
        } = self;
        exhaust_light_index
            .and_then(|idx: usize| point_lights.get(idx))
            .map_or(0.0, PointLight3D::get_intensity)
    }

    /// Returns `true` when Space handbrake powerslide drift is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether handbrake drift is active.
    #[must_use]
    pub fn player_drift_active(&self) -> bool {
        let Self { player_physics, .. } = self;
        player_physics.get_drift_active()
    }

    /// Returns the player vehicle's signed lateral slip angle in radians.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed lateral slip angle `atan2(v_lateral, |v_forward|)` in radians.
    #[must_use]
    pub fn player_drift_slip_angle_rad(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_drift_slip_angle()
    }

    /// Returns the player vehicle's visual lateral chassis body roll angle in radians.
    ///
    /// # Returns
    ///
    /// - `f32` - Body roll angle in radians.
    #[must_use]
    pub fn player_body_roll_rad(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_body_roll_rad()
    }

    /// Returns the player vehicle's visual longitudinal chassis pitch angle in radians.
    ///
    /// # Returns
    ///
    /// - `f32` - Body pitch angle in radians.
    #[must_use]
    pub fn player_body_pitch_rad(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_body_pitch_rad()
    }

    /// Returns the player chase camera's active dynamic FOV boost offset in degrees.
    ///
    /// # Returns
    ///
    /// - `f32` - Dynamic FOV boost offset in degrees.
    #[must_use]
    pub fn player_camera_fov_boost(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_camera_fov_boost()
    }

    /// Returns the player camera's active impact shake intensity in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Camera impact shake amplitude.
    #[must_use]
    pub fn player_camera_shake(&self) -> f32 {
        let Self { player_physics, .. } = self;
        player_physics.get_camera_shake()
    }

    /// Returns the active time-of-day preset cycled via the `T` shortcut.
    ///
    /// # Returns
    ///
    /// - `TimeOfDayPreset3D` - Active time-of-day lighting preset.
    #[must_use]
    pub fn time_of_day_preset(&self) -> TimeOfDayPreset3D {
        let Self {
            time_of_day_preset, ..
        } = self;
        *time_of_day_preset
    }

    /// Returns the active atmospheric weather preset cycled via the `Y` shortcut.
    ///
    /// # Returns
    ///
    /// - `WeatherPreset3D` - Active weather preset.
    #[must_use]
    pub fn weather_preset(&self) -> WeatherPreset3D {
        let Self { weather_preset, .. } = self;
        *weather_preset
    }

    /// Returns whether the active weather preset enables wet specular asphalt sheen.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` during damp mist or rainstorm conditions.
    #[must_use]
    pub fn is_wet_asphalt(&self) -> bool {
        let Self { wet_asphalt, .. } = self;
        *wet_asphalt
    }

    /// Computes the active atmospheric exponential fog density honoring both weather and `volumetric_fog`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether volumetric fog is enabled in the active quality configuration.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective exponential fog density coefficient.
    #[must_use]
    pub fn effective_fog_density(&self, volumetric_fog: bool) -> f32 {
        let Self {
            weather_fog_density,
            ..
        } = self;
        if volumetric_fog {
            *weather_fog_density
        } else {
            (*weather_fog_density * 0.35).max(0.0008)
        }
    }

    /// Clamps a camera eye position strictly above the rendered terrain triangle footprint and camera-to-car sightline so hills and ridges can never clip into the lens or near plane.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Player vehicle world position used for boom sightline sampling.
    /// - `Vec3` - Candidate camera world eye position.
    /// - `bool` - Whether a stationary/panoramic city camera is active.
    /// - `f32` - Minimum vertical clearance in meters above the highest nearby terrain sample.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Terrain-safe camera eye position.
    #[must_use]
    pub(crate) fn clamp_camera_eye_above_terrain(
        car_pos: Vec3,
        mut eye: Vec3,
        is_city_cam: bool,
        min_clearance: f32,
    ) -> Vec3 {
        let ex: f32 = eye.get_x();
        let ez: f32 = eye.get_z();
        let footprint_r: f32 = 0.75;
        let max_footprint_y: f32 = city_terrain_height(ex, ez)
            .max(city_terrain_height(ex + footprint_r, ez))
            .max(city_terrain_height(ex - footprint_r, ez))
            .max(city_terrain_height(ex, ez + footprint_r))
            .max(city_terrain_height(ex, ez - footprint_r));
        if eye.get_y() < max_footprint_y + min_clearance {
            eye.set_y(max_footprint_y + min_clearance);
        }
        if !is_city_cam {
            let anchor_y: f32 = car_pos.get_y() + 1.65;
            for frac in [0.25_f32, 0.50_f32, 0.75_f32] {
                let sample_x: f32 = car_pos.get_x() + (ex - car_pos.get_x()) * frac;
                let sample_z: f32 = car_pos.get_z() + (ez - car_pos.get_z()) * frac;
                let sample_y: f32 = anchor_y + (eye.get_y() - anchor_y) * frac;
                let sample_ground: f32 = city_terrain_height(sample_x, sample_z);
                let required_y: f32 = sample_ground + 1.15;
                if sample_y < required_y {
                    let lift: f32 = (required_y - sample_y) / frac;
                    eye.set_y(eye.get_y() + lift);
                }
            }
        }
        eye
    }

    /// Returns the human-readable display label for the currently active 3D camera mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Active camera mode label.
    #[must_use]
    pub fn camera_mode_label(&self) -> &'static str {
        self.active_camera_mode().label()
    }

    /// Returns the human-readable display label for the active time-of-day preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Active time-of-day label.
    #[must_use]
    pub fn time_of_day_label(&self) -> &'static str {
        self.time_of_day_preset().label()
    }

    /// Returns the human-readable display label for the active weather preset.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Active weather label.
    #[must_use]
    pub fn weather_label(&self) -> &'static str {
        self.weather_preset().label()
    }

    /// Recomputes directional sun elevation/color, sky zenith/horizon tint, fog density, ambient/exposure balance, wet asphalt material, streetlamp/neon emissives, and car headlight/taillight glow from the active `(TimeOfDayPreset3D, WeatherPreset3D)` pair.
    fn sync_environment_lighting(&mut self) {
        let tod: TimeOfDayPreset3D = self.time_of_day_preset();
        let weather: WeatherPreset3D = self.weather_preset();
        let (
            sun_dir,
            base_sun_col,
            base_zenith,
            base_horizon,
            hour,
            base_ambient,
            base_exposure,
            mut lamp_scale,
            mut headlight_scale,
            headlight_range,
            mut neon_scale,
        ): (Vec3, Vec3, Vec3, Vec3, f32, f32, f32, f32, f32, f32, f32) = match tod {
            TimeOfDayPreset3D::MorningSunrise => (
                Vec3::new(0.68, 0.24, -0.69).normalize(),
                Vec3::new(2.68, 1.72, 1.04),
                Vec3::new(0.055, 0.135, 0.38),
                Vec3::new(0.68, 0.44, 0.32),
                ATMOSPHERE_HOUR_SUNRISE,
                0.26,
                1.10,
                0.55,
                0.75,
                22.0,
                0.60,
            ),
            TimeOfDayPreset3D::BrightNoon => (
                Vec3::new(-0.18, 0.88, -0.44).normalize(),
                Vec3::new(2.85, 2.74, 2.54),
                Vec3::new(0.065, 0.22, 0.62),
                Vec3::new(0.48, 0.70, 0.90),
                ATMOSPHERE_HOUR_NOON,
                0.28,
                1.04,
                0.15,
                0.35,
                16.0,
                0.25,
            ),
            TimeOfDayPreset3D::GoldenSunset => (
                Vec3::new(-0.16, 0.17, -0.97).normalize(),
                Vec3::new(3.05, 1.50, 0.68),
                Vec3::new(0.032, 0.056, 0.175),
                Vec3::new(0.66, 0.30, 0.16),
                ATMOSPHERE_HOUR_SUNSET,
                0.24,
                1.14,
                1.15,
                1.15,
                26.0,
                1.10,
            ),
            TimeOfDayPreset3D::NeonMidnight => (
                Vec3::new(-0.40, 0.60, -0.69).normalize(),
                Vec3::new(0.46, 0.54, 0.74),
                Vec3::new(0.018, 0.028, 0.056),
                Vec3::new(0.054, 0.072, 0.112),
                ATMOSPHERE_HOUR_MIDNIGHT,
                0.24,
                1.14,
                2.85,
                3.40,
                52.0,
                2.55,
            ),
        };
        let sky_luma: f32 = (base_horizon.get_x() * 0.30
            + base_horizon.get_y() * 0.55
            + base_horizon.get_z() * 0.15)
            .clamp(0.16, 0.88);
        let (sun_col, sky_zenith, sky_horizon, ambient, exposure): (Vec3, Vec3, Vec3, f32, f32) =
            match weather {
                WeatherPreset3D::ClearSunny => (
                    base_sun_col,
                    base_zenith,
                    base_horizon,
                    base_ambient,
                    base_exposure,
                ),
                WeatherPreset3D::PartlyCloudy => (
                    base_sun_col.scale(0.76),
                    base_zenith.lerp(Vec3::new(0.32, 0.38, 0.46).scale(sky_luma * 0.85), 0.32),
                    base_horizon.lerp(Vec3::new(0.62, 0.68, 0.76).scale(sky_luma), 0.26),
                    base_ambient * 1.08,
                    base_exposure * 1.02,
                ),
                WeatherPreset3D::MistyFog => (
                    base_sun_col.scale(0.48),
                    base_zenith.lerp(Vec3::new(0.56, 0.64, 0.72).scale(sky_luma), 0.56),
                    base_horizon.lerp(Vec3::new(0.74, 0.80, 0.86).scale(sky_luma), 0.62),
                    base_ambient * 1.18,
                    base_exposure * 1.04,
                ),
                WeatherPreset3D::Rainstorm => {
                    lamp_scale *= 1.45;
                    headlight_scale *= 1.40;
                    neon_scale *= 1.40;
                    let is_night_rain: bool = tod == TimeOfDayPreset3D::NeonMidnight;
                    let rain_sun_scale: f32 = if is_night_rain { 0.64 } else { 0.42 };
                    let rain_zenith_target: Vec3 = if is_night_rain {
                        Vec3::new(0.022, 0.032, 0.058)
                    } else {
                        Vec3::new(0.038, 0.052, 0.082)
                    };
                    let rain_horizon_target: Vec3 = if is_night_rain {
                        Vec3::new(0.068, 0.088, 0.128)
                    } else {
                        Vec3::new(0.11, 0.14, 0.19)
                    };
                    let rain_amb_scale: f32 = if is_night_rain { 1.05 } else { 0.92 };
                    let rain_exp_scale: f32 = if is_night_rain { 1.08 } else { 1.02 };
                    (
                        base_sun_col.scale(rain_sun_scale),
                        base_zenith.lerp(rain_zenith_target, 0.55),
                        base_horizon.lerp(rain_horizon_target, 0.55),
                        base_ambient * rain_amb_scale,
                        base_exposure * rain_exp_scale,
                    )
                }
            };
        let wet_now: bool = weather.is_wet_asphalt();
        let fog_now: f32 = weather.base_fog_density();
        let effective_hour: f32 =
            if tod == TimeOfDayPreset3D::NeonMidnight && weather == WeatherPreset3D::Rainstorm {
                ATMOSPHERE_HOUR_RAINY_NIGHT
            } else {
                hour
            };
        self.set_sun(DirectionalLight3D {
            direction: sun_dir,
            color: sun_col,
            sky_zenith,
            sky_horizon,
            time_of_day: effective_hour,
        });
        {
            let Self {
                wet_asphalt,
                weather_fog_density,
                weather_ambient_strength,
                weather_exposure,
                ..
            } = self;
            *wet_asphalt = wet_now;
            *weather_fog_density = fog_now;
            *weather_ambient_strength = ambient;
            *weather_exposure = exposure;
        }
        let exhaust_light_opt: Option<usize> = {
            let Self {
                exhaust_light_index,
                ..
            } = self;
            *exhaust_light_index
        };
        for (l_idx, light_mut) in self.get_mut_point_lights().iter_mut().enumerate() {
            if Some(l_idx) == exhaust_light_opt {
                continue;
            }
            if l_idx == 0 {
                light_mut.set_intensity((2.05 * lamp_scale).clamp(0.75, 4.2));
            } else {
                light_mut.set_intensity((2.55 * lamp_scale).clamp(0.25, 5.8));
            }
        }
        for spot_mut in self.get_mut_spot_lights().iter_mut() {
            spot_mut.set_intensity((3.1 * headlight_scale).clamp(0.75, 8.4));
            spot_mut.set_range(headlight_range);
        }
        let road_idx_opt: Option<usize> = {
            let Self {
                road_ground_object_index,
                ..
            } = self;
            *road_ground_object_index
        };
        if let Some(road_idx) = road_idx_opt
            && let Some(road_obj) = self.get_mut_objects().get_mut(road_idx)
        {
            let road_mat: PbrMaterial = match weather {
                WeatherPreset3D::Rainstorm => {
                    *PbrMaterial::pbr(Color::hex(0x3E4652), 0.24, 0.09, 0.92)
                        .set_surface_detail(SurfaceDetailMode::RoadSurface)
                }
                WeatherPreset3D::MistyFog => {
                    *PbrMaterial::pbr(Color::hex(0x3C444F), 0.18, 0.15, 0.82)
                        .set_surface_detail(SurfaceDetailMode::RoadSurface)
                }
                _ => *PbrMaterial::pbr(Color::hex(0x404956), 0.10, 0.24, 0.68)
                    .set_surface_detail(SurfaceDetailMode::RoadSurface),
            };
            road_obj.set_material(road_mat);
        }
        for obj_mut in self.get_mut_objects().iter_mut() {
            let name_str: &str = obj_mut.get_name().as_str();
            if name_str.starts_with(CITY_OBJ_ARCH_GLOW_PREFIX)
                || name_str.starts_with(CITY_OBJ_LAMP_HEAD_PREFIX)
            {
                let mut mat: PbrMaterial = obj_mut.get_material();
                let base_c: Vec3 = mat.get_base_color();
                let base_gain: f32 = if name_str.starts_with(CITY_OBJ_ARCH_GLOW_PREFIX) {
                    2.1
                } else {
                    2.2
                };
                mat.set_emissive(base_c.scale(base_gain * neon_scale));
                obj_mut.set_material(mat);
            }
        }
        let (base_cloud_rgb, base_cloud_em, base_river_rgb): (Vec3, Vec3, Vec3) = match tod {
            TimeOfDayPreset3D::MorningSunrise => (
                Vec3::new(0.99, 0.89, 0.82),
                Vec3::new(0.18, 0.11, 0.07),
                Vec3::new(0.10, 0.42, 0.56),
            ),
            TimeOfDayPreset3D::BrightNoon => (
                Vec3::new(0.97, 0.98, 0.99),
                Vec3::new(0.14, 0.15, 0.17),
                Vec3::new(0.06, 0.46, 0.57),
            ),
            TimeOfDayPreset3D::GoldenSunset => (
                Vec3::new(0.97, 0.77, 0.63),
                Vec3::new(0.22, 0.10, 0.06),
                Vec3::new(0.16, 0.34, 0.45),
            ),
            TimeOfDayPreset3D::NeonMidnight => (
                Vec3::new(0.048, 0.062, 0.096),
                Vec3::new(0.014, 0.019, 0.030),
                Vec3::new(0.05, 0.16, 0.28),
            ),
        };
        let storm_cloud_target: Vec3 = if tod == TimeOfDayPreset3D::NeonMidnight {
            Vec3::new(0.038, 0.052, 0.082)
        } else {
            Vec3::new(0.16, 0.21, 0.29)
        };
        let (cloud_rgb, cloud_em, river_rgb, river_rough): (Vec3, Vec3, Vec3, f32) = match weather {
            WeatherPreset3D::ClearSunny => (base_cloud_rgb, base_cloud_em, base_river_rgb, 0.08),
            WeatherPreset3D::PartlyCloudy => (
                base_cloud_rgb.lerp(Vec3::new(0.76, 0.81, 0.87), 0.28),
                base_cloud_em.scale(0.72),
                base_river_rgb.lerp(Vec3::new(0.10, 0.36, 0.48), 0.22),
                0.10,
            ),
            WeatherPreset3D::MistyFog => (
                base_cloud_rgb.lerp(Vec3::new(0.72, 0.78, 0.84), 0.48),
                base_cloud_em.scale(0.45),
                base_river_rgb.lerp(Vec3::new(0.14, 0.32, 0.40), 0.38),
                0.07,
            ),
            WeatherPreset3D::Rainstorm => (
                base_cloud_rgb.lerp(storm_cloud_target, 0.66),
                base_cloud_em.scale(0.22),
                base_river_rgb.lerp(Vec3::new(0.04, 0.14, 0.22), 0.58),
                0.045,
            ),
        };
        let mut cloud_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xDDDAD4), 0.92);
        let _: &mut PbrMaterial = cloud_mat.set_surface_detail(SurfaceDetailMode::VolumetricCloud);
        cloud_mat.set_base_color(cloud_rgb);
        cloud_mat.set_emissive(cloud_em);
        let mut river_mat: PbrMaterial =
            PbrMaterial::pbr(Color::hex(0x40AEBE), 0.08, river_rough, 0.86);
        let _: &mut PbrMaterial = river_mat.set_surface_detail(SurfaceDetailMode::RiverWater);
        river_mat.set_base_color(river_rgb);
        {
            let Self {
                city_ecosystem,
                objects,
                ..
            } = self;
            for cloud in city_ecosystem.get_clouds().iter() {
                if let Some(cloud_obj) = objects.get_mut(cloud.get_object_index()) {
                    cloud_obj.set_material(cloud_mat);
                }
            }
            for &river_idx in city_ecosystem.get_river_water_objects().iter() {
                if let Some(river_obj) = objects.get_mut(river_idx) {
                    river_obj.set_material(river_mat);
                }
            }
        }
        if weather == WeatherPreset3D::Rainstorm
            && self.get_niagara().get_active_count() < RAINY_NIGHT_MAX_PARTICLES
        {
            let roofs: Arc<Vec<AxisAlignedBox3D>> = self.ensure_rain_roof_cache();
            let cam_pos: Vec3 = self.get_camera().get_position();
            let cam_fwd: Vec3 = self.get_camera().forward();
            let spawn_origin: Vec3 = cam_pos
                .add(cam_fwd.scale(14.0))
                .add(Vec3::new(0.0, 6.5, 0.0));
            let spawn_ground_probe: Vec3 =
                Vec3::new(spawn_origin.get_x(), cam_pos.get_y(), spawn_origin.get_z());
            if !Self::is_point_under_rain_roof(spawn_origin, roofs.as_slice())
                && !Self::is_point_under_rain_roof(spawn_ground_probe, roofs.as_slice())
            {
                let mut rain_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                rain_cfg.set_origin(spawn_origin);
                rain_cfg.set_base_velocity(Vec3::new(-3.2, -21.0, 1.6));
                rain_cfg.set_velocity_spread(3.8);
                rain_cfg.set_start_color(Color::rgba(92, 122, 162, 68));
                rain_cfg.set_end_color(Color::rgba(48, 72, 110, 18));
                rain_cfg.set_start_size_m(0.024);
                rain_cfg.set_end_size_m(0.012);
                rain_cfg.set_min_lifetime(0.45);
                rain_cfg.set_max_lifetime(0.85);
                rain_cfg.set_emissive_boost(0.18);
                self.get_mut_niagara().emit_burst(12, &rain_cfg);
            }
        }
        self.bump_world_revision();
    }

    /// Collects world-space AABBs of overhead tunnels, bus shelters, canopies, bridge decks, arches, and buildings that occlude falling rain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `Vec<AxisAlignedBox3D>` - Overhead rain occluder bounding boxes.
    #[must_use]
    pub fn collect_rain_roof_occluders(&self) -> Vec<AxisAlignedBox3D> {
        let mut roofs: Vec<AxisAlignedBox3D> = Vec::new();
        for obj in self.get_objects().iter() {
            let name: &str = obj.get_name().as_str();
            let is_named_shelter: bool = name.starts_with(CITY_OBJ_MINATO_TUNNEL_CEILING)
                || name.starts_with(ECO_PREFIX_BUS_SHELTER)
                || name.starts_with(ECO_PREFIX_BRIDGE_DECK)
                || name.starts_with(CITY_OBJ_ARCH_BEAM_PREFIX)
                || name.starts_with(ECO_PREFIX_PERIMETER_BLDG)
                || name.starts_with(CITY_OBJ_TOWER_PREFIX)
                || name.starts_with(DENSE_TOWER_MESH_NAME);
            if !is_named_shelter {
                continue;
            }
            let bounds: AxisAlignedBox3D = obj.get_world_bounds();
            let bmin: Vec3 = bounds.get_min();
            let bmax: Vec3 = bounds.get_max();
            let span_x: f32 = bmax.get_x() - bmin.get_x();
            let span_z: f32 = bmax.get_z() - bmin.get_z();
            if bmax.get_y() >= 1.8 && span_x >= 1.0 && span_z >= 1.0 {
                roofs.push(bounds);
            }
        }
        roofs
    }

    /// Returns `true` when `point` lies horizontally inside and vertically beneath any overhead rain occluder AABB.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Candidate world-space raindrop position.
    /// - `&[AxisAlignedBox3D]` - Overhead roof/canopy occluder boxes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when sheltered beneath a roof or canopy.
    #[must_use]
    pub fn is_point_under_rain_roof(point: Vec3, roofs: &[AxisAlignedBox3D]) -> bool {
        let px: f32 = point.get_x();
        let py: f32 = point.get_y();
        let pz: f32 = point.get_z();
        roofs.iter().any(|roof: &AxisAlignedBox3D| {
            let rmin: Vec3 = roof.get_min();
            let rmax: Vec3 = roof.get_max();
            px >= rmin.get_x()
                && px <= rmax.get_x()
                && pz >= rmin.get_z()
                && pz <= rmax.get_z()
                && py <= rmax.get_y()
        })
    }

    /// Applies an explicit `TimeOfDayPreset3D`, updating sun direction, sky gradients, shadows, streetlamps, and car lights.
    ///
    /// # Arguments
    ///
    /// - `TimeOfDayPreset3D` - Desired time-of-day preset.
    ///
    /// # Returns
    ///
    /// - `f32` - Corresponding time-of-day hour in `[0.0, 24.0]`.
    pub fn set_time_of_day_preset(&mut self, preset: TimeOfDayPreset3D) -> f32 {
        {
            let Self {
                time_of_day_preset, ..
            } = self;
            *time_of_day_preset = preset;
        }
        self.sync_environment_lighting();
        self.get_sun().get_time_of_day()
    }

    /// Cycles the active time-of-day lighting preset (`Morning Sunrise` -> `Bright Noon` -> `Golden Sunset` -> `Neon Midnight`).
    ///
    /// # Returns
    ///
    /// - `TimeOfDayPreset3D` - Newly activated time-of-day preset.
    pub fn cycle_time_of_day_preset(&mut self) -> TimeOfDayPreset3D {
        let next: TimeOfDayPreset3D = self.time_of_day_preset().next();
        let _: f32 = self.set_time_of_day_preset(next);
        next
    }

    /// Applies an explicit `WeatherPreset3D`, updating atmospheric fog, sky cloud darkness, wet-asphalt sheen, and rain streaks.
    ///
    /// # Arguments
    ///
    /// - `WeatherPreset3D` - Desired weather preset.
    pub fn set_weather_preset(&mut self, preset: WeatherPreset3D) {
        {
            let Self { weather_preset, .. } = self;
            *weather_preset = preset;
        }
        self.sync_environment_lighting();
    }

    /// Cycles the active weather preset (`Clear Sunny` -> `Partly Cloudy` -> `Misty Fog` -> `Rainstorm`).
    ///
    /// # Returns
    ///
    /// - `WeatherPreset3D` - Newly activated weather preset.
    pub fn cycle_weather_preset(&mut self) -> WeatherPreset3D {
        let next: WeatherPreset3D = self.weather_preset().next();
        self.set_weather_preset(next);
        next
    }

    /// Applies an atmospheric mood preset (`0=Sunset, 1=RainyNight, 2=Noon, 3=Midnight`), updating sun lighting, weather, and ambient Niagara rain streaks.
    ///
    /// # Arguments
    ///
    /// - `u8` - Atmosphere preset index (`0..=3`).
    ///
    /// # Returns
    ///
    /// - `f32` - Corresponding time-of-day hour in `[0.0, 24.0]`.
    pub fn apply_atmosphere_preset(&mut self, preset: u8) -> f32 {
        let clamped: u8 = preset.min(3);
        self.set_atmosphere_preset(clamped);
        let (tod, weather): (TimeOfDayPreset3D, WeatherPreset3D) = match clamped {
            1 => (TimeOfDayPreset3D::NeonMidnight, WeatherPreset3D::Rainstorm),
            2 => (TimeOfDayPreset3D::BrightNoon, WeatherPreset3D::ClearSunny),
            3 => (TimeOfDayPreset3D::NeonMidnight, WeatherPreset3D::ClearSunny),
            _ => (TimeOfDayPreset3D::GoldenSunset, WeatherPreset3D::ClearSunny),
        };
        {
            let Self {
                time_of_day_preset,
                weather_preset,
                ..
            } = self;
            *time_of_day_preset = tod;
            *weather_preset = weather;
        }
        self.sync_environment_lighting();
        self.get_sun().get_time_of_day()
    }

    /// Registers a dynamic `PointLight3D` into this world for UE5 Clustered Deferred Lighting and returns its index.
    ///
    /// # Arguments
    ///
    /// - `PointLight3D` - World-space point light descriptor.
    ///
    /// # Returns
    ///
    /// - `usize` - Assigned point light index.
    pub fn add_point_light(&mut self, light: PointLight3D) -> usize {
        let light_idx: usize = self.get_point_lights().len();
        self.get_mut_point_lights().push(light);
        self.bump_world_revision();
        light_idx
    }

    /// Registers a dynamic `SpotLight3D` into this world for UE5 Clustered Deferred Lighting and returns its index.
    ///
    /// # Arguments
    ///
    /// - `SpotLight3D` - World-space spotlight descriptor.
    ///
    /// # Returns
    ///
    /// - `usize` - Assigned spotlight index.
    pub fn add_spot_light(&mut self, light: SpotLight3D) -> usize {
        let light_idx: usize = self.get_spot_lights().len();
        self.get_mut_spot_lights().push(light);
        self.bump_world_revision();
        light_idx
    }

    /// Clears all dynamic local point and spot lights from this world.
    pub fn clear_local_lights(&mut self) {
        self.get_mut_point_lights().clear();
        self.get_mut_spot_lights().clear();
        self.bump_world_revision();
    }

    /// Emits `count` 3D particles into the world's `NiagaraSystem3D` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&NiagaraEmitterConfig3D` - Emitter properties.
    /// - `usize` - Number of particles to emit.
    ///
    /// # Returns
    ///
    /// - `usize` - Active particle count after emission.
    pub fn emit_particles_3d(&mut self, config: &NiagaraEmitterConfig3D, count: usize) -> usize {
        self.get_mut_niagara().emit_burst(count, config);
        let active: usize = self.get_niagara().get_active_count();
        if count > 0 {
            self.bump_world_revision();
        }
        active
    }

    /// Builds a dense UE5-scale multi-block cyberpunk metropolis with hundreds of occluding towers, local neon lights, and dynamic vehicles for scalability and occlusion benchmarking.
    ///
    /// # Arguments
    ///
    /// - `i32` - City block half-radius (`1..=5`, producing `(2r+1)x(2r+1)` multi-tower blocks).
    ///
    /// # Returns
    ///
    /// - `Self` - Populated dense 3D open-world metropolis with built static/dynamic BVHs.
    #[must_use]
    pub fn create_dense_open_world_city(blocks_radius: i32) -> Self {
        let radius: i32 = blocks_radius.clamp(1, 5);
        let mut world: Self = Self::create_open_world_city();
        let dense_occluder: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            DENSE_TOWER_MESH_NAME,
            1.0,
            1.0,
            1.0,
            true,
            PbrMaterial::default(),
        )));
        let archetypes: [usize; 6] = world.register_building_archetypes();
        let facades: [PbrMaterial; 6] = Self::curated_skyline_palettes();
        let neon_palette: [Color; 4] = [
            Color::hex(0xFFD8A8),
            Color::hex(0xFFE8C8),
            Color::hex(0xFFCA82),
            Color::hex(0xFFF0D8),
        ];
        let mut occupied_footprints: Vec<(f32, f32, f32, f32)> = Vec::new();
        for existing in world.get_objects().iter() {
            let name: &str = existing.get_name();
            let is_building: bool = name.starts_with("tower_")
                || name.starts_with("landmark_tower_")
                || name.starts_with("skyline_")
                || name.starts_with("rim_tower_")
                || name.starts_with("eco_perimeter_bldg_");
            if is_building {
                let wb: AxisAlignedBox3D = existing.get_world_bounds();
                occupied_footprints.push((
                    wb.get_min().get_x(),
                    wb.get_max().get_x(),
                    wb.get_min().get_z(),
                    wb.get_max().get_z(),
                ));
            }
        }
        let mut serial: usize = 0;
        for bx in -radius..=radius {
            for bz in -radius..=radius {
                if bx == 0 && (-3..=3).contains(&bz) {
                    continue;
                }
                let center_x: f32 = (bx as f32) * 26.0;
                let center_z: f32 = (bz as f32) * 24.0 - 16.0;
                for sub in 0..4usize {
                    let off_x: f32 = if (sub & 1) == 0 { -5.5 } else { 5.5 };
                    let off_z: f32 = if (sub & 2) == 0 { -5.5 } else { 5.5 };
                    let px: f32 = center_x + off_x;
                    let pz: f32 = center_z + off_z;
                    let (d_spine, _): (f32, f32) = Self::loop_lateral_offset(px, pz);
                    if (49.0..=79.0).contains(&d_spine) || px > 134.0 {
                        continue;
                    }
                    let height_m: f32 = 16.0 + (((serial * 11 + sub * 7) % 6) as f32) * 8.0;
                    let width_m: f32 = 8.0 + ((serial % 3) as f32) * 1.4;
                    let cand_min_x: f32 = px - width_m * 0.5;
                    let cand_max_x: f32 = px + width_m * 0.5;
                    let cand_min_z: f32 = pz - 4.5;
                    let cand_max_z: f32 = pz + 4.5;
                    let overlaps_existing: bool = occupied_footprints.iter().any(
                        |&(min_x, max_x, min_z, max_z): &(f32, f32, f32, f32)| {
                            cand_max_x + 0.25 > min_x
                                && max_x + 0.25 > cand_min_x
                                && cand_max_z + 0.25 > min_z
                                && max_z + 0.25 > cand_min_z
                        },
                    );
                    if overlaps_existing {
                        continue;
                    }
                    occupied_footprints.push((cand_min_x, cand_max_x, cand_min_z, cand_max_z));
                    let mat: PbrMaterial = facades[serial % facades.len()];
                    let mesh_id: usize = if sub % 2 == 0 {
                        dense_occluder
                    } else {
                        archetypes[(serial + sub) % archetypes.len()]
                    };
                    let _: usize = world.spawn_object(
                        &format!("dense_bldg_{serial}"),
                        mesh_id,
                        Transform3D::new(
                            Vec3::new(px, 0.0, pz),
                            0.0,
                            Vec3::new(width_m, height_m, 9.0),
                        ),
                        mat,
                        true,
                    );
                    serial += 1;
                }
                if (bx + bz).abs() <= 2 && world.get_point_lights().len() < 32 {
                    let _: usize = world.add_point_light(PointLight3D::new(
                        Vec3::new(center_x, 7.0, center_z),
                        neon_palette[serial % neon_palette.len()],
                        4.5,
                        22.0,
                    ));
                }
            }
        }
        world.ensure_bvh();
        world
    }

    /// Cycles the active car camera perspective (`Chase Dynamic` -> `Close Low Hood` -> `Cockpit Driver` -> `Cinematic Orbit` -> `Overhead Helicopter`) for the `C` shortcut.
    ///
    /// # Returns
    ///
    /// - `CameraMode3D` - Newly activated car camera mode.
    pub fn cycle_car_camera_mode(&mut self) -> CameraMode3D {
        let cur_mode: CameraMode3D = self.active_camera_mode();
        let next_mode: CameraMode3D = if cur_mode.is_city_camera() {
            let Self {
                last_car_camera_mode,
                ..
            } = self;
            *last_car_camera_mode
        } else {
            let cur_pos: Option<usize> = CAR_CAMERA_CYCLE
                .iter()
                .position(|m: &CameraMode3D| *m == cur_mode);
            let next_idx: usize =
                cur_pos.map_or(0, |idx: usize| (idx + 1) % CAR_CAMERA_CYCLE.len());
            CAR_CAMERA_CYCLE[next_idx]
        };
        {
            let Self {
                last_car_camera_mode,
                ..
            } = self;
            *last_car_camera_mode = next_mode;
        }
        self.set_camera_mode(next_mode.as_u8());
        self.bump_world_revision();
        next_mode
    }

    /// Cycles the active city/world camera viewpoint (`City Skyline` -> `Riverfront Bridge` -> `Downtown Street` -> `Aerial Drone Orbit` -> `Back to Car Camera`) for the `K` shortcut.
    ///
    /// # Returns
    ///
    /// - `CameraMode3D` - Newly activated city or restored car camera mode.
    pub fn cycle_city_camera_mode(&mut self) -> CameraMode3D {
        let cur_mode: CameraMode3D = self.active_camera_mode();
        let next_mode: CameraMode3D = if !cur_mode.is_city_camera() {
            {
                let Self {
                    last_car_camera_mode,
                    ..
                } = self;
                *last_car_camera_mode = cur_mode;
            }
            CITY_CAMERA_CYCLE[0]
        } else {
            let cur_pos: Option<usize> = CITY_CAMERA_CYCLE
                .iter()
                .position(|m: &CameraMode3D| *m == cur_mode);
            match cur_pos {
                Some(idx) if idx + 1 < CITY_CAMERA_CYCLE.len() => CITY_CAMERA_CYCLE[idx + 1],
                _ => {
                    let Self {
                        last_car_camera_mode,
                        ..
                    } = self;
                    *last_car_camera_mode
                }
            }
        };
        self.set_camera_mode(next_mode.as_u8());
        self.bump_world_revision();
        next_mode
    }

    /// Cycles the active 3D car camera perspective (`Chase` -> `Hood` -> `Cockpit` -> `Orbit` -> `Aerial`) safely without clipping.
    ///
    /// # Returns
    ///
    /// - `u8` - New active camera mode index.
    pub fn cycle_camera_mode(&mut self) -> u8 {
        self.cycle_car_camera_mode().as_u8()
    }

    /// Computes horizontal playable world bounds from non-solid ground meshes when present, preventing hardcoded invisible walls.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32, f32, f32)>` - `(min_x, max_x, min_z, max_z)` horizontal ground limits.
    #[must_use]
    pub fn ground_play_bounds(&self) -> Option<(f32, f32, f32, f32)> {
        let cur_sig: (u64, usize) = (self.get_static_bvh_rebuilds(), self.get_objects().len());
        if !self.get_bvh_dirty() {
            let Self {
                ground_play_bounds_cache,
                ground_play_bounds_sig,
                ..
            } = self;
            if *ground_play_bounds_sig == cur_sig {
                return *ground_play_bounds_cache;
            }
        }
        let mut found: bool = false;
        let mut min_x: f32 = f32::INFINITY;
        let mut max_x: f32 = f32::NEG_INFINITY;
        let mut min_z: f32 = f32::INFINITY;
        let mut max_z: f32 = f32::NEG_INFINITY;
        for obj in self.get_objects().iter() {
            if obj.get_ray_trace_caster()
                || obj.get_material().get_surface_detail() == SurfaceDetailMode::OceanWater
            {
                continue;
            }
            let blue_val: AxisAlignedBox3D = obj.get_world_bounds();
            let span_x: f32 = blue_val.get_max().get_x() - blue_val.get_min().get_x();
            let span_z: f32 = blue_val.get_max().get_z() - blue_val.get_min().get_z();
            if span_x >= 16.0 && span_z >= 16.0 {
                min_x = min_x.min(blue_val.get_min().get_x());
                max_x = max_x.max(blue_val.get_max().get_x());
                min_z = min_z.min(blue_val.get_min().get_z());
                max_z = max_z.max(blue_val.get_max().get_z());
                found = true;
            }
        }
        if found {
            Some((min_x, max_x, min_z, max_z))
        } else {
            None
        }
    }

    /// Returns cached playable ground bounds, refreshing `ground_play_bounds_cache` when static world topology changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32, f32, f32)>` - Cached `(min_x, max_x, min_z, max_z)` horizontal ground limits.
    #[must_use]
    pub(crate) fn ensure_ground_play_bounds(&mut self) -> Option<(f32, f32, f32, f32)> {
        let cur_sig: (u64, usize) = (self.get_static_bvh_rebuilds(), self.get_objects().len());
        let clean_static: bool = !self.get_bvh_dirty();
        if clean_static {
            let Self {
                ground_play_bounds_cache,
                ground_play_bounds_sig,
                ..
            } = self;
            if *ground_play_bounds_sig == cur_sig {
                return *ground_play_bounds_cache;
            }
        }
        let computed: Option<(f32, f32, f32, f32)> = self.ground_play_bounds();
        if clean_static {
            let Self {
                ground_play_bounds_cache,
                ground_play_bounds_sig,
                ..
            } = self;
            *ground_play_bounds_cache = computed;
            *ground_play_bounds_sig = cur_sig;
        }
        computed
    }

    /// Evaluates narrow-phase mesh/OBB collision against one candidate object index `idx`, updating `deepest` in place.
    ///
    /// # Arguments
    ///
    /// - `&[SceneObject3D]` - World object slice.
    /// - `&[MeshLodChain]` - Registered mesh library slice.
    /// - `usize` - Candidate obstacle object index.
    /// - `(OrientedBox3D, AxisAlignedBox3D)` - Query OBB and its world AABB.
    /// - `&mut Option<MeshCollisionHit3D>` - Accumulator for the deepest penetration contact.
    fn test_object_obb_collision(
        objects: &[SceneObject3D],
        mesh_lib: &[MeshLodChain],
        idx: usize,
        query: (OrientedBox3D, AxisAlignedBox3D),
        deepest: &mut Option<MeshCollisionHit3D>,
    ) {
        let (candidate, query_bounds): (OrientedBox3D, AxisAlignedBox3D) = query;
        let Some(obj) = objects.get(idx) else {
            return;
        };
        if !(obj.get_solid_collider() || obj.get_ray_trace_caster()) {
            return;
        }
        let obj_bounds: AxisAlignedBox3D = obj.get_world_bounds();
        if !Self::boxes_overlap(query_bounds, obj_bounds) {
            return;
        }
        let Some(chain) = mesh_lib.get(obj.get_mesh_id()) else {
            return;
        };
        let levels: &[Mesh3D] = chain.get_levels().as_slice();
        let Some(lod0) = levels.first() else {
            return;
        };
        let mesh: &Mesh3D = if !obj.get_is_dynamic()
            && lod0.get_indices().len() > 384
            && let Some(lod1) = levels.get(1)
            && lod1.get_indices().len() > 16
            && lod1.get_indices().len() < lod0.get_indices().len()
        {
            lod1
        } else {
            lod0
        };
        let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
        let obj_tr: Transform3D = obj.get_transform();
        let model_mat: Mat4 = obj_tr.to_mat4();
        let meshlets: &[Meshlet3D] = mesh.get_meshlets().as_slice();
        let mut hit_this_obj: bool = false;
        if meshlets.is_empty() {
            for tri in indices.iter() {
                let (idx_first, idx_second, idx_third): (usize, usize, usize) =
                    (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                if idx_first < verts.len() && idx_second < verts.len() && idx_third < verts.len() {
                    let world_first: Vec3 = model_mat.mul_point3(verts[idx_first].get_position());
                    let world_second: Vec3 = model_mat.mul_point3(verts[idx_second].get_position());
                    let world_third: Vec3 = model_mat.mul_point3(verts[idx_third].get_position());
                    if let Some((normal, pen, contact)) =
                        candidate.intersect_triangle_world(world_first, world_second, world_third)
                    {
                        hit_this_obj = true;
                        let replace: bool = deepest
                            .map(|delta_val: MeshCollisionHit3D| pen > delta_val.get_penetration())
                            .unwrap_or(true);
                        if replace {
                            *deepest = Some(MeshCollisionHit3D::new(idx, normal, pen, contact));
                        }
                    }
                }
            }
        } else {
            for meshlet in meshlets.iter() {
                let meshlet_bounds: AxisAlignedBox3D =
                    model_mat.transform_bounds(meshlet.get_bounds());
                if !Self::boxes_overlap(query_bounds, meshlet_bounds) {
                    continue;
                }
                let start: usize = meshlet.get_first_tri() as usize;
                let end: usize = start
                    .saturating_add(meshlet.get_tri_count() as usize)
                    .min(indices.len());
                for tri in indices[start..end].iter() {
                    let (idx_first, idx_second, idx_third): (usize, usize, usize) =
                        (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    if idx_first < verts.len()
                        && idx_second < verts.len()
                        && idx_third < verts.len()
                    {
                        let world_first: Vec3 =
                            model_mat.mul_point3(verts[idx_first].get_position());
                        let world_second: Vec3 =
                            model_mat.mul_point3(verts[idx_second].get_position());
                        let world_third: Vec3 =
                            model_mat.mul_point3(verts[idx_third].get_position());
                        if let Some((normal, pen, contact)) = candidate.intersect_triangle_world(
                            world_first,
                            world_second,
                            world_third,
                        ) {
                            hit_this_obj = true;
                            let replace: bool = deepest
                                .map(|distance_val: MeshCollisionHit3D| {
                                    pen > distance_val.get_penetration()
                                })
                                .unwrap_or(true);
                            if replace {
                                *deepest = Some(MeshCollisionHit3D::new(idx, normal, pen, contact));
                            }
                        }
                    }
                }
            }
        }
        if !hit_this_obj
            && mesh.get_is_closed()
            && Self::point_in_bounds(candidate.get_center(), obj_bounds)
            && let Some(inside_hit) =
                Self::point_inside_closed_mesh_mtv(idx, candidate, verts, indices, model_mat)
        {
            let replace: bool = deepest
                .map(|prev_hit: MeshCollisionHit3D| {
                    inside_hit.get_penetration() > prev_hit.get_penetration()
                })
                .unwrap_or(true);
            if replace {
                *deepest = Some(inside_hit);
            }
        }
    }

    /// Tests a world-space `OrientedBox3D` against every solid (`solid_collider || ray_trace_caster`) model's real mesh triangles and closed solid interiors (excluding `ignore_idx`), returning the deepest penetration hit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `Option<usize>` - Optional scene object index to exclude (self).
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Deepest real-mesh triangle or closed-volume collision contact, or `None` when clear.
    #[must_use]
    pub fn mesh_oriented_box_collision(
        &self,
        candidate: OrientedBox3D,
        ignore_idx: Option<usize>,
    ) -> Option<MeshCollisionHit3D> {
        self.mesh_oriented_box_collision_filtered(candidate, ignore_idx, false)
    }

    /// Evaluates O(1) spatial-grid-accelerated `OrientedBox3D` collision against either all solid colliders or strictly static obstacles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `Option<usize>` - Optional scene object index to exclude.
    /// - `bool` - When `true`, skips all dynamic (`is_dynamic == true`) objects.
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Deepest real-mesh triangle or closed-volume collision contact, or `None` when clear.
    #[must_use]
    fn mesh_oriented_box_collision_filtered(
        &self,
        candidate: OrientedBox3D,
        ignore_idx: Option<usize>,
        static_only: bool,
    ) -> Option<MeshCollisionHit3D> {
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let mesh_lib: &[MeshLodChain] = self.get_mesh_library().as_slice();
        let Self {
            static_collider_grid,
            ..
        } = self;
        Self::query_obb_collision_from_parts(
            objects,
            mesh_lib,
            static_collider_grid.as_ref(),
            self.get_bvh_dirty(),
            candidate,
            ignore_idx,
            static_only,
        )
    }

    /// Evaluates O(1) spatial-grid-accelerated `OrientedBox3D` collision directly from borrowed world slices without requiring `&World3D`.
    ///
    /// # Arguments
    ///
    /// - `&[SceneObject3D]` - World object slice.
    /// - `&[MeshLodChain]` - Registered mesh library slice.
    /// - `&StaticColliderGrid3D` - Prebuilt static collider spatial hash grid.
    /// - `bool` - Whether the static BVH/grid is currently dirty.
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `Option<usize>` - Optional scene object index to exclude.
    /// - `bool` - When `true`, skips all dynamic (`is_dynamic == true`) objects.
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Deepest real-mesh triangle or closed-volume collision contact, or `None` when clear.
    #[must_use]
    pub(crate) fn query_obb_collision_from_parts(
        objects: &[SceneObject3D],
        mesh_lib: &[MeshLodChain],
        grid: &StaticColliderGrid3D,
        bvh_dirty: bool,
        candidate: OrientedBox3D,
        ignore_idx: Option<usize>,
        static_only: bool,
    ) -> Option<MeshCollisionHit3D> {
        let query_bounds: AxisAlignedBox3D = candidate.to_world_bounds();
        let mut deepest: Option<MeshCollisionHit3D> = None;
        if !bvh_dirty && grid.object_count == objects.len() && grid.cols > 0 && grid.rows > 0 {
            let inv_cell: f32 = 1.0 / grid.cell_size;
            let raw_col_min: i32 = (query_bounds.get_min().get_x() * inv_cell).floor() as i32;
            let raw_col_max: i32 = (query_bounds.get_max().get_x() * inv_cell).floor() as i32;
            let raw_row_min: i32 = (query_bounds.get_min().get_z() * inv_cell).floor() as i32;
            let raw_row_max: i32 = (query_bounds.get_max().get_z() * inv_cell).floor() as i32;
            let max_col: i32 = grid.min_cell_col + (grid.cols as i32) - 1;
            let max_row: i32 = grid.min_cell_row + (grid.rows as i32) - 1;
            let col_start: i32 = raw_col_min.max(grid.min_cell_col);
            let col_end: i32 = raw_col_max.min(max_col);
            let row_start: i32 = raw_row_min.max(grid.min_cell_row);
            let row_end: i32 = raw_row_max.min(max_row);
            let mut visited: [u32; 64] = [u32::MAX; 64];
            let mut vis_len: usize = 0;
            let mut overflowed: bool = false;
            if col_start <= col_end && row_start <= row_end {
                let mut cell_row: i32 = row_start;
                while cell_row <= row_end && !overflowed {
                    let row_off: usize =
                        ((cell_row - grid.min_cell_row) as usize).saturating_mul(grid.cols);
                    let mut cell_col: i32 = col_start;
                    while cell_col <= col_end && !overflowed {
                        let cell_idx: usize =
                            row_off.saturating_add((cell_col - grid.min_cell_col) as usize);
                        let start: usize = grid.cell_offsets[cell_idx] as usize;
                        let end: usize = grid.cell_offsets[cell_idx + 1] as usize;
                        for &obj_id_raw in &grid.cell_objects[start..end] {
                            let idx: usize = obj_id_raw as usize;
                            if ignore_idx == Some(idx) {
                                continue;
                            }
                            if static_only
                                && objects.get(idx).is_some_and(SceneObject3D::get_is_dynamic)
                            {
                                continue;
                            }
                            let mut seen: bool = false;
                            let mut visit_idx: usize = 0;
                            while visit_idx < vis_len {
                                if visited[visit_idx] == obj_id_raw {
                                    seen = true;
                                    break;
                                }
                                visit_idx += 1;
                            }
                            if seen {
                                continue;
                            }
                            if vis_len < visited.len() {
                                visited[vis_len] = obj_id_raw;
                                vis_len += 1;
                            } else {
                                overflowed = true;
                                break;
                            }
                            Self::test_object_obb_collision(
                                objects,
                                mesh_lib,
                                idx,
                                (candidate, query_bounds),
                                &mut deepest,
                            );
                        }
                        cell_col += 1;
                    }
                    cell_row += 1;
                }
            }
            if !overflowed {
                for &dyn_id_raw in grid.dynamic_objects.iter() {
                    let idx: usize = dyn_id_raw as usize;
                    if ignore_idx == Some(idx) {
                        continue;
                    }
                    if static_only && objects.get(idx).is_some_and(SceneObject3D::get_is_dynamic) {
                        continue;
                    }
                    Self::test_object_obb_collision(
                        objects,
                        mesh_lib,
                        idx,
                        (candidate, query_bounds),
                        &mut deepest,
                    );
                }
                return deepest;
            }
            deepest = None;
        }
        for idx in 0..objects.len() {
            if ignore_idx == Some(idx) {
                continue;
            }
            if static_only && objects[idx].get_is_dynamic() {
                continue;
            }
            Self::test_object_obb_collision(
                objects,
                mesh_lib,
                idx,
                (candidate, query_bounds),
                &mut deepest,
            );
        }
        deepest
    }

    /// Tests whether a world-space point lies strictly inside an axis-aligned bounding box.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Query point in world space.
    /// - `AxisAlignedBox3D` - World-space axis-aligned bounding box.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the point lies inside the bounding box on all three axes.
    #[inline]
    #[must_use]
    fn point_in_bounds(point: Vec3, bounds: AxisAlignedBox3D) -> bool {
        let bmin: Vec3 = bounds.get_min();
        let bmax: Vec3 = bounds.get_max();
        point.get_x() >= bmin.get_x()
            && point.get_x() <= bmax.get_x()
            && point.get_y() >= bmin.get_y()
            && point.get_y() <= bmax.get_y()
            && point.get_z() >= bmin.get_z()
            && point.get_z() <= bmax.get_z()
    }

    /// Computes the exact closest point on a 3D triangle `(v0, v1, v2)` to query point `point`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Query point in world space.
    /// - `Vec3` - Triangle vertex 0.
    /// - `Vec3` - Triangle vertex 1.
    /// - `Vec3` - Triangle vertex 2.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Closest point lying on or inside the triangle.
    #[inline]
    #[must_use]
    fn closest_point_on_triangle(point: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
        let ab: Vec3 = v1.sub(v0);
        let ac: Vec3 = v2.sub(v0);
        let ap: Vec3 = point.sub(v0);
        let d1: f32 = ab.dot(ap);
        let d2: f32 = ac.dot(ap);
        if d1 <= 0.0 && d2 <= 0.0 {
            return v0;
        }
        let bp: Vec3 = point.sub(v1);
        let d3: f32 = ab.dot(bp);
        let d4: f32 = ac.dot(bp);
        if d3 >= 0.0 && d4 <= d3 {
            return v1;
        }
        let vc: f32 = d1 * d4 - d3 * d2;
        if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            let weight_v: f32 = d1 / (d1 - d3).max(1.0e-7);
            return v0.add(ab.scale(weight_v));
        }
        let cp: Vec3 = point.sub(v2);
        let d5: f32 = ab.dot(cp);
        let d6: f32 = ac.dot(cp);
        if d6 >= 0.0 && d5 <= d6 {
            return v2;
        }
        let vb: f32 = d5 * d2 - d1 * d6;
        if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            let weight_w: f32 = d2 / (d2 - d6).max(1.0e-7);
            return v0.add(ac.scale(weight_w));
        }
        let va: f32 = d3 * d6 - d5 * d4;
        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
            let denom_bc: f32 = ((d4 - d3) + (d5 - d6)).max(1.0e-7);
            let weight_w: f32 = (d4 - d3) / denom_bc;
            return v1.add(v2.sub(v1).scale(weight_w));
        }
        let denom: f32 = (va + vb + vc).max(1.0e-7);
        let weight_v: f32 = vb / denom;
        let weight_w: f32 = vc / denom;
        v0.add(ab.scale(weight_v)).add(ac.scale(weight_w))
    }

    /// Detects whether an `OrientedBox3D` lies strictly inside a closed solid triangle mesh using odd-even ray parity and returns an outward MTV pushing the box out through the nearest exterior wall.
    ///
    /// # Arguments
    ///
    /// - `usize` - Solid scene object index in `World3D::objects`.
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `&[Vertex3D]` - Local mesh vertex buffer.
    /// - `&[[u32; 3]]` - Local mesh triangle index buffer.
    /// - `Mat4` - World model transform matrix of the solid mesh.
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Outward minimum-translation-vector hit when strictly inside the closed solid, or `None` when outside (e.g. open archway tunnels).
    #[must_use]
    fn point_inside_closed_mesh_mtv(
        obj_idx: usize,
        candidate: OrientedBox3D,
        verts: &[Vertex3D],
        indices: &[[u32; 3]],
        model_mat: Mat4,
    ) -> Option<MeshCollisionHit3D> {
        let center: Vec3 = candidate.get_center();
        let parity_dir: Vec3 = Vec3::new(1.0, 1.37e-4, 2.71e-4).normalize();
        let mut crossings: u32 = 0;
        let mut best_horiz_dist_sq: f32 = f32::INFINITY;
        let mut best_horiz_cp: Vec3 = center;
        let mut best_horiz_n: Vec3 = Vec3::new(1.0, 0.0, 0.0);
        let mut best_any_dist_sq: f32 = f32::INFINITY;
        let mut best_any_cp: Vec3 = center;
        let mut best_any_n: Vec3 = Vec3::new(1.0, 0.0, 0.0);
        for tri in indices.iter() {
            let (i0, i1, i2): (usize, usize, usize) =
                (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
                continue;
            }
            let w0: Vec3 = model_mat.mul_point3(verts[i0].get_position());
            let w1: Vec3 = model_mat.mul_point3(verts[i1].get_position());
            let w2: Vec3 = model_mat.mul_point3(verts[i2].get_position());
            if Self::ray_intersect_triangle(center, parity_dir, w0, w1, w2, 1.0e-5, f32::INFINITY)
                .is_some()
            {
                crossings = crossings.wrapping_add(1);
            }
            let cp: Vec3 = Self::closest_point_on_triangle(center, w0, w1, w2);
            let delta: Vec3 = cp.sub(center);
            let dist_sq: f32 = delta.length_sq();
            let raw_face_n: Vec3 = w1.sub(w0).cross(w2.sub(w0));
            let face_n: Vec3 = if raw_face_n.length_sq() > 1.0e-10 {
                raw_face_n.normalize()
            } else {
                Vec3::new(1.0, 0.0, 0.0)
            };
            if dist_sq < best_any_dist_sq {
                best_any_dist_sq = dist_sq;
                best_any_cp = cp;
                best_any_n = face_n;
            }
            let horiz_mag_sq: f32 =
                face_n.get_x() * face_n.get_x() + face_n.get_z() * face_n.get_z();
            if horiz_mag_sq > 0.25 && dist_sq < best_horiz_dist_sq {
                best_horiz_dist_sq = dist_sq;
                best_horiz_cp = cp;
                best_horiz_n = Vec3::new(face_n.get_x(), 0.0, face_n.get_z()).normalize();
            }
        }
        if (crossings & 1) == 0 {
            return None;
        }
        let (target_cp, fallback_n, target_dist_sq): (Vec3, Vec3, f32) =
            if best_horiz_dist_sq.is_finite() {
                (best_horiz_cp, best_horiz_n, best_horiz_dist_sq)
            } else if best_any_dist_sq.is_finite() {
                (best_any_cp, best_any_n, best_any_dist_sq)
            } else {
                return None;
            };
        let push_raw: Vec3 = target_cp.sub(center);
        let push_n: Vec3 = if push_raw.length_sq() > 1.0e-8 {
            push_raw.normalize()
        } else {
            fallback_n
        };
        let axes: [Vec3; 3] = candidate.get_axes();
        let half_extents: Vec3 = candidate.get_half_extents();
        let obb_proj: f32 = axes[0].dot(push_n).abs() * half_extents.get_x()
            + axes[1].dot(push_n).abs() * half_extents.get_y()
            + axes[2].dot(push_n).abs() * half_extents.get_z();
        let total_pen: f32 = target_dist_sq.sqrt() + obb_proj;
        Some(MeshCollisionHit3D::new(
            obj_idx, push_n, total_pen, target_cp,
        ))
    }

    /// Resolves a unit horizontal separation normal against `obj_idx` so wall sliding and MTV push-out stay smooth even when contacting low curbs or seawalls whose top caps overlap vertically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `usize` - Colliding solid scene object index.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit horizontal outward separation normal in the XZ plane, or `Vec3::zero()` if degenerate.
    #[must_use]
    fn horizontal_collision_normal(&self, candidate: OrientedBox3D, obj_idx: usize) -> Vec3 {
        let Some(obj) = self.get_objects().get(obj_idx) else {
            return Vec3::zero();
        };
        if let Some(mesh) = self
            .get_mesh_library()
            .get(obj.get_mesh_id())
            .and_then(|chain_item: &MeshLodChain| chain_item.get_levels().first())
        {
            let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
            let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
            let model_mat: Mat4 = obj.get_transform().to_mat4();
            let mut best_pen: f32 = f32::INFINITY;
            let mut best_hn: Vec3 = Vec3::zero();
            for tri in indices.iter() {
                let (i0, i1, i2): (usize, usize, usize) =
                    (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                if i0 < verts.len() && i1 < verts.len() && i2 < verts.len() {
                    let w0: Vec3 = model_mat.mul_point3(verts[i0].get_position());
                    let w1: Vec3 = model_mat.mul_point3(verts[i1].get_position());
                    let w2: Vec3 = model_mat.mul_point3(verts[i2].get_position());
                    if let Some((normal, pen, _)) = candidate.intersect_triangle_world(w0, w1, w2) {
                        let hn: Vec3 = Vec3::new(normal.get_x(), 0.0, normal.get_z());
                        if hn.length_sq() > 0.25 && pen < best_pen {
                            best_pen = pen;
                            best_hn = hn.normalize();
                        }
                    }
                }
            }
            if best_hn.length_sq() > 1.0e-6 {
                return best_hn;
            }
        }
        let bounds: AxisAlignedBox3D = obj.get_world_bounds();
        let bcenter: Vec3 = bounds.get_min().add(bounds.get_max()).scale(0.5);
        let diff: Vec3 = candidate.get_center().sub(bcenter);
        let horiz: Vec3 = Vec3::new(diff.get_x(), 0.0, diff.get_z());
        if horiz.length_sq() > 1.0e-6 {
            horiz.normalize()
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        }
    }

    /// Clamps a horizontal world position to playable island ground limits when present.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Candidate world position.
    /// - `Option<(f32, f32, f32, f32)>` - Optional playable horizontal `(min_x, max_x, min_z, max_z)` bounds.
    /// - `f32` - Vehicle horizontal margin in meters.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Ground-clamped world position.
    #[inline]
    #[must_use]
    fn clamp_horizontal_to_ground(
        mut pos: Vec3,
        ground_limits: Option<(f32, f32, f32, f32)>,
        ground_margin: f32,
    ) -> Vec3 {
        if let Some((gx0, gx1, gz0, gz1)) = ground_limits {
            let lo_x: f32 = (gx0 + ground_margin).min(gx1);
            let hi_x: f32 = (gx1 - ground_margin).max(lo_x);
            let lo_z: f32 = (gz0 + ground_margin).min(gz1);
            let hi_z: f32 = (gz1 - ground_margin).max(lo_z);
            pos.set_x(pos.get_x().clamp(lo_x, hi_x));
            pos.set_z(pos.get_z().clamp(lo_z, hi_z));
        }
        pos
    }

    /// Iteratively pushes a penetrating vehicle horizontally out of solid obstacles along the minimum-translation-vector normal until collision-free.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `&mut Transform3D` - Candidate vehicle transform adjusted in place when penetrating.
    /// - `AxisAlignedBox3D` - Vehicle local mesh bounds.
    /// - `usize` - Vehicle object index to ignore during self-test.
    /// - `Option<(f32, f32, f32, f32)>` - Optional playable ground bounds.
    /// - `f32` - Horizontal ground margin in meters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the transform was moved to resolve penetration.
    fn depenetrate_vehicle_horizontally(
        &self,
        transform_val: &mut Transform3D,
        mesh_bounds: AxisAlignedBox3D,
        vehicle_idx: usize,
        ground_limits: Option<(f32, f32, f32, f32)>,
        ground_margin: f32,
    ) -> bool {
        let mut adjusted: bool = false;
        for _ in 0..COLLISION_MTV_MAX_ITERS {
            let Some(hit) = self.collides_with_obstacles(*transform_val, mesh_bounds, vehicle_idx)
            else {
                break;
            };
            let raw_hn: Vec3 = Vec3::new(hit.get_normal().get_x(), 0.0, hit.get_normal().get_z());
            let hn: Vec3 = if raw_hn.length_sq() > 1.0e-4 {
                raw_hn.normalize()
            } else {
                self.horizontal_collision_normal(
                    transform_val.to_oriented_box(mesh_bounds),
                    hit.get_object_index(),
                )
            };
            if hn.length_sq() <= 1.0e-6 {
                break;
            }
            let push_dist: f32 = hit.get_penetration() + COLLISION_MTV_PUSH_EPS;
            let cur_pos: Vec3 = transform_val.get_position();
            let pushed_pos: Vec3 = Self::clamp_horizontal_to_ground(
                Vec3::new(
                    cur_pos.get_x() + hn.get_x() * push_dist,
                    cur_pos.get_y(),
                    cur_pos.get_z() + hn.get_z() * push_dist,
                ),
                ground_limits,
                ground_margin,
            );
            transform_val.set_position(pushed_pos);
            adjusted = true;
        }
        adjusted
    }

    /// Casts a world-space ray against every solid (`ray_trace_caster == true`) model's real mesh triangles (excluding `ignore_idx`) up to `max_dist`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `Vec3` - Ray origin in world space.
    /// - `Vec3` - Unit ray direction in world space.
    /// - `f32` - Maximum ray distance.
    /// - `Option<usize>` - Optional scene object index to exclude.
    ///
    /// # Returns
    ///
    /// - `Option<RayHit3D>` - Closest real-mesh triangle intersection within `(1e-4, max_dist]`.
    #[must_use]
    pub fn raycast_solid_meshes(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_dist: f32,
        ignore_idx: Option<usize>,
    ) -> Option<RayHit3D> {
        let dir: Vec3 = direction.normalize();
        let inv_dir: Vec3 = Ray3D::safe_inv_vec(dir);
        let t_min: f32 = 1e-4;
        let mut best_t: f32 = max_dist;
        let mut best_hit: Option<RayHit3D> = None;
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let mesh_lib: &[MeshLodChain] = self.get_mesh_library().as_slice();
        let ignore_is_static_caster: bool = ignore_idx
            .and_then(|idx: usize| objects.get(idx))
            .is_some_and(|obj: &SceneObject3D| obj.get_ray_trace_caster() && !obj.get_is_dynamic());
        let use_static_bvh: bool =
            !self.get_bvh_dirty() && !self.get_bvh().is_empty() && !ignore_is_static_caster;
        if use_static_bvh
            && let Some((hit_dist, tri_idx)) = self
                .get_bvh()
                .trace_closest_raw(origin, dir, inv_dir, t_min, best_t)
        {
            let bvh_tris: &[BvhTriangle] = self.get_bvh().get_triangles().as_slice();
            if let Some(hit_tri) = bvh_tris.get(tri_idx) {
                let raw_normal: Vec3 = hit_tri.get_normal();
                let oriented_normal: Vec3 = if raw_normal.dot(dir) > 0.0 {
                    raw_normal.scale(-1.0)
                } else {
                    raw_normal
                };
                best_t = hit_dist;
                best_hit = Some(RayHit3D {
                    distance: hit_dist,
                    point: origin.add(dir.scale(hit_dist)),
                    normal: oriented_normal,
                    material: hit_tri.get_material(),
                });
            }
        }
        for (idx, obj) in objects.iter().enumerate() {
            if ignore_idx == Some(idx) || !(obj.get_solid_collider() || obj.get_ray_trace_caster())
            {
                continue;
            }
            if use_static_bvh && obj.get_ray_trace_caster() && !obj.get_is_dynamic() {
                continue;
            }
            if !obj
                .get_world_bounds()
                .intersect_ray_near(origin, inv_dir, t_min, best_t)
                .is_finite()
            {
                continue;
            }
            let Some(mesh) = mesh_lib
                .get(obj.get_mesh_id())
                .and_then(|char_item: &MeshLodChain| char_item.get_levels().first())
            else {
                continue;
            };
            let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
            let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
            let model_mat: Mat4 = obj.get_transform().to_mat4();
            let mat: PbrMaterial = obj.get_material();
            for tri in indices.iter() {
                let (i0, i1, i2): (usize, usize, usize) =
                    (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                if i0 < verts.len() && i1 < verts.len() && i2 < verts.len() {
                    let w0: Vec3 = model_mat.mul_point3(verts[i0].get_position());
                    let w1: Vec3 = model_mat.mul_point3(verts[i1].get_position());
                    let w2: Vec3 = model_mat.mul_point3(verts[i2].get_position());
                    if let Some((blend_factor, normal)) =
                        Self::ray_intersect_triangle(origin, dir, w0, w1, w2, t_min, best_t)
                    {
                        best_t = blend_factor;
                        best_hit = Some(RayHit3D {
                            distance: blend_factor,
                            point: origin.add(dir.scale(blend_factor)),
                            normal,
                            material: mat,
                        });
                    }
                }
            }
        }
        best_hit
    }

    /// Tests whether two world-space `AxisAlignedBox3D` boxes overlap strictly.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - First bounding box.
    /// - `AxisAlignedBox3D` - Second bounding box.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both axis-aligned bounding boxes overlap on all three axes.
    #[inline]
    #[must_use]
    fn boxes_overlap(alpha_val: AxisAlignedBox3D, blue_val: AxisAlignedBox3D) -> bool {
        let ox: bool = alpha_val.get_min().get_x() < blue_val.get_max().get_x()
            && alpha_val.get_max().get_x() > blue_val.get_min().get_x();
        let oy: bool = alpha_val.get_min().get_y() < blue_val.get_max().get_y()
            && alpha_val.get_max().get_y() > blue_val.get_min().get_y();
        let oz: bool = alpha_val.get_min().get_z() < blue_val.get_max().get_z()
            && alpha_val.get_max().get_z() > blue_val.get_min().get_z();
        ox && oy && oz
    }

    /// Double-sided Möller-Trumbore ray-triangle intersection returning `(t, outward_unit_normal)`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Unit ray direction.
    /// - `Vec3` - Triangle vertex 0.
    /// - `Vec3` - Triangle vertex 1.
    /// - `Vec3` - Triangle vertex 2.
    /// - `f32` - Minimum ray parameter `t`.
    /// - `f32` - Maximum ray parameter `t`.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, Vec3)>` - Hit distance and facing unit normal.
    #[inline]
    #[must_use]
    fn ray_intersect_triangle(
        origin: Vec3,
        dir: Vec3,
        v0: Vec3,
        v1: Vec3,
        v2: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> Option<(f32, Vec3)> {
        let e1: Vec3 = v1.sub(v0);
        let e2: Vec3 = v2.sub(v0);
        let pvec: Vec3 = dir.cross(e2);
        let det: f32 = e1.dot(pvec);
        if det.abs() < 1e-7 {
            return None;
        }
        let inv_det: f32 = 1.0 / det;
        let tvec: Vec3 = origin.sub(v0);
        let tex_u: f32 = tvec.dot(pvec) * inv_det;
        if !(0.0..=1.0).contains(&tex_u) {
            return None;
        }
        let qvec: Vec3 = tvec.cross(e1);
        let item_val: f32 = dir.dot(qvec) * inv_det;
        if item_val < 0.0 || tex_u + item_val > 1.0 {
            return None;
        }
        let blend_factor: f32 = e2.dot(qvec) * inv_det;
        if blend_factor <= t_min || blend_factor > t_max {
            return None;
        }
        let raw_n: Vec3 = e1.cross(e2).normalize();
        let normal: Vec3 = if raw_n.dot(dir) > 0.0 {
            raw_n.scale(-1.0)
        } else {
            raw_n
        };
        Some((blend_factor, normal))
    }

    /// Tests whether a candidate transformed mesh collides with any solid obstacle's real triangles excluding `ignore_idx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `Transform3D` - Candidate object transform.
    /// - `AxisAlignedBox3D` - Candidate local mesh bounds.
    /// - `usize` - Self object index to skip.
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Deepest real-mesh collision hit, or `None` when clear.
    #[must_use]
    fn collides_with_obstacles(
        &self,
        candidate_tr: Transform3D,
        local_bounds: AxisAlignedBox3D,
        ignore_idx: usize,
    ) -> Option<MeshCollisionHit3D> {
        let oriented_box: OrientedBox3D = candidate_tr.to_oriented_box(local_bounds);
        self.mesh_oriented_box_collision(oriented_box, Some(ignore_idx))
    }

    /// Tests a world-space `OrientedBox3D` against every static solid (`!is_dynamic && (solid_collider || ray_trace_caster)`) obstacle mesh, returning the deepest penetration contact.
    ///
    /// # Arguments
    ///
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `Option<usize>` - Optional scene object index to exclude.
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Deepest static-world collision hit, or `None` when clear.
    #[must_use]
    fn mesh_oriented_box_static_collision(
        &self,
        candidate: OrientedBox3D,
        ignore_idx: Option<usize>,
    ) -> Option<MeshCollisionHit3D> {
        self.mesh_oriented_box_collision_filtered(candidate, ignore_idx, true)
    }

    /// Iteratively pushes a penetrating vehicle horizontally out of static world obstacles along the minimum-translation-vector normal.
    ///
    /// # Arguments
    ///
    /// - `&mut Transform3D` - Candidate vehicle transform adjusted in place when penetrating.
    /// - `AxisAlignedBox3D` - Vehicle local mesh bounds.
    /// - `usize` - Vehicle object index to ignore.
    /// - `Option<(f32, f32, f32, f32)>` - Optional playable horizontal ground bounds.
    /// - `f32` - Horizontal ground margin in meters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the transform was moved to clear static penetration.
    fn depenetrate_vehicle_static_horizontally(
        &self,
        transform_val: &mut Transform3D,
        mesh_bounds: AxisAlignedBox3D,
        vehicle_idx: usize,
        ground_limits: Option<(f32, f32, f32, f32)>,
        ground_margin: f32,
    ) -> bool {
        let mut adjusted: bool = false;
        for _ in 0..COLLISION_MTV_MAX_ITERS {
            let Some(hit) = self.mesh_oriented_box_static_collision(
                transform_val.to_oriented_box(mesh_bounds),
                Some(vehicle_idx),
            ) else {
                break;
            };
            let raw_hn: Vec3 = Vec3::new(hit.get_normal().get_x(), 0.0, hit.get_normal().get_z());
            let hn: Vec3 = if raw_hn.length_sq() > 1.0e-4 {
                raw_hn.normalize()
            } else {
                self.horizontal_collision_normal(
                    transform_val.to_oriented_box(mesh_bounds),
                    hit.get_object_index(),
                )
            };
            if hn.length_sq() <= 1.0e-6 {
                break;
            }
            let push_dist: f32 = hit.get_penetration() + COLLISION_MTV_PUSH_EPS;
            let cur_pos: Vec3 = transform_val.get_position();
            let pushed_pos: Vec3 = Self::clamp_horizontal_to_ground(
                Vec3::new(
                    cur_pos.get_x() + hn.get_x() * push_dist,
                    cur_pos.get_y(),
                    cur_pos.get_z() + hn.get_z() * push_dist,
                ),
                ground_limits,
                ground_margin,
            );
            transform_val.set_position(pushed_pos);
            adjusted = true;
        }
        adjusted
    }

    /// Wraps an angle in radians into `(-PI, PI]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Unwrapped angle in radians.
    ///
    /// # Returns
    ///
    /// - `f32` - Shortest signed equivalent angle in `(-PI, PI]`.
    #[inline]
    #[must_use]
    fn wrap_angle_rad(angle: f32) -> f32 {
        let two_pi: f32 = 2.0 * PI;
        let wrapped: f32 = (angle + PI).rem_euclid(two_pi) - PI;
        if wrapped <= -PI {
            wrapped + two_pi
        } else {
            wrapped
        }
    }

    /// Returns the local mesh bounding box for `mesh_id`, falling back to a unit vehicle box.
    ///
    /// # Arguments
    ///
    /// - `usize` - Mesh identifier inside `World3D::mesh_library`.
    ///
    /// # Returns
    ///
    /// - `AxisAlignedBox3D` - Local mesh bounds.
    #[must_use]
    fn local_bounds_for_mesh(&self, mesh_id: usize) -> AxisAlignedBox3D {
        self.get_mesh_library()
            .get(mesh_id)
            .and_then(|chain_item: &MeshLodChain| chain_item.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)))
    }

    /// Computes the true physical XZ contact point between a vehicle OBB and a static obstacle face so head-on wall impacts resolve cleanly at bumper center while angled hits and off-center corner clips preserve their exact rotational lever arm.
    ///
    /// # Arguments
    ///
    /// - `OrientedBox3D` - Colliding vehicle oriented bounding box.
    /// - `Vec3` - Unit outward horizontal wall normal pointing from obstacle into vehicle.
    /// - `AxisAlignedBox3D` - World-space bounding box of the colliding static obstacle.
    /// - `Vec3` - Fallback triangle contact point.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Physical world-space contact point on the colliding bumper or corner.
    #[must_use]
    fn compute_static_contact_point(
        obb: OrientedBox3D,
        hn: Vec3,
        obstacle_bounds: AxisAlignedBox3D,
        fallback_contact: Vec3,
    ) -> Vec3 {
        let axes: [Vec3; 3] = obb.get_axes();
        let half: Vec3 = obb.get_half_extents();
        let center: Vec3 = obb.get_center();
        let ux: f32 = axes[0].get_x() * half.get_x();
        let uz: f32 = axes[0].get_z() * half.get_x();
        let vx: f32 = axes[2].get_x() * half.get_z();
        let vz: f32 = axes[2].get_z() * half.get_z();
        let cx: f32 = center.get_x();
        let cz: f32 = center.get_z();
        let corners: [(f32, f32); 4] = [
            (cx + ux + vx, cz + uz + vz),
            (cx + ux - vx, cz + uz - vz),
            (cx - ux + vx, cz - uz + vz),
            (cx - ux - vx, cz - uz - vz),
        ];
        let bmin: Vec3 = obstacle_bounds.get_min();
        let bmax: Vec3 = obstacle_bounds.get_max();
        let pad: f32 = 0.15;
        let in_obstacle: fn(f32, f32, Vec3, Vec3, f32) -> bool =
            |px: f32, pz: f32, lo: Vec3, hi: Vec3, margin: f32| -> bool {
                px >= lo.get_x() - margin
                    && px <= hi.get_x() + margin
                    && pz >= lo.get_z() - margin
                    && pz <= hi.get_z() + margin
            };
        let mut best_in_proj: f32 = f32::NEG_INFINITY;
        let mut any_in: bool = false;
        let mut best_all_proj: f32 = f32::NEG_INFINITY;
        for &(px, pz) in corners.iter() {
            let proj: f32 = -(px * hn.get_x() + pz * hn.get_z());
            if proj > best_all_proj {
                best_all_proj = proj;
            }
            if in_obstacle(px, pz, bmin, bmax, pad) {
                any_in = true;
                if proj > best_in_proj {
                    best_in_proj = proj;
                }
            }
        }
        let target_proj: f32 = if any_in { best_in_proj } else { best_all_proj };
        let mut sum_x: f32 = 0.0;
        let mut sum_z: f32 = 0.0;
        let mut cnt: f32 = 0.0;
        for &(px, pz) in corners.iter() {
            if any_in && !in_obstacle(px, pz, bmin, bmax, pad) {
                continue;
            }
            let proj: f32 = -(px * hn.get_x() + pz * hn.get_z());
            if proj >= target_proj - 0.16 {
                sum_x += px;
                sum_z += pz;
                cnt += 1.0;
            }
        }
        if cnt > 0.0 {
            Vec3::new(sum_x / cnt, fallback_contact.get_y().max(0.45), sum_z / cnt)
        } else {
            fallback_contact
        }
    }

    /// Applies a physically based rigid-body restitution, Coulomb wall-scrape friction, and off-center corner spin torque impulse against an immovable static wall.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Vehicle center position in world space.
    /// - `&mut Vec3` - Mutable vehicle horizontal velocity updated in place.
    /// - `&mut f32` - Mutable vehicle yaw angular velocity updated in place.
    /// - `(f32, f32)` - `(inv_mass, inv_inertia_yaw)` rigid-body inertial properties.
    /// - `Vec3` - Unit horizontal outward wall normal pointing into the vehicle.
    /// - `Vec3` - World-space contact point on the colliding wall surface.
    ///
    /// # Returns
    ///
    /// - `f32` - Positive normal impact approach speed in meters per second (`0.0` when separating).
    fn apply_static_wall_impulse(
        car_pos: Vec3,
        vel: &mut Vec3,
        yaw_rate: &mut f32,
        inertia_pair: (f32, f32),
        hn: Vec3,
        contact_point: Vec3,
    ) -> f32 {
        let (inv_m, inv_i): (f32, f32) = inertia_pair;
        let raw_rx: f32 = contact_point.get_x() - car_pos.get_x();
        let raw_rz: f32 = contact_point.get_z() - car_pos.get_z();
        let r_len: f32 = (raw_rx * raw_rx + raw_rz * raw_rz).sqrt();
        let (rx, rz): (f32, f32) = if r_len > 2.6 {
            let scale_r: f32 = 2.6 / r_len;
            (raw_rx * scale_r, raw_rz * scale_r)
        } else {
            (raw_rx, raw_rz)
        };
        let v_pt_x: f32 = vel.get_x() + (*yaw_rate) * rz;
        let v_pt_z: f32 = vel.get_z() - (*yaw_rate) * rx;
        let v_n: f32 = v_pt_x * hn.get_x() + v_pt_z * hn.get_z();
        if v_n >= 0.0 {
            return 0.0;
        }
        let approach_speed: f32 = -v_n;
        let restitution: f32 = if approach_speed > 1.2 {
            COLLISION_WALL_RESTITUTION
        } else {
            0.0
        };
        let r_cross_n: f32 = rz * hn.get_x() - rx * hn.get_z();
        let denom_n: f32 = inv_m + (r_cross_n * r_cross_n) * inv_i;
        let j_n: f32 = (-(1.0 + restitution) * v_n / denom_n.max(1.0e-6)).max(0.0);
        vel.set_x(vel.get_x() + hn.get_x() * j_n * inv_m);
        vel.set_z(vel.get_z() + hn.get_z() * j_n * inv_m);
        *yaw_rate = (*yaw_rate + r_cross_n * j_n * inv_i)
            .clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
        let vt_x: f32 = v_pt_x - hn.get_x() * v_n;
        let vt_z: f32 = v_pt_z - hn.get_z() * v_n;
        let vt_len: f32 = (vt_x * vt_x + vt_z * vt_z).sqrt();
        if vt_len > 1.0e-4 && j_n > 0.0 {
            let tx: f32 = vt_x / vt_len;
            let tz: f32 = vt_z / vt_len;
            let r_cross_t: f32 = rz * tx - rx * tz;
            let denom_t: f32 = inv_m + (r_cross_t * r_cross_t) * inv_i;
            let max_jt: f32 = COLLISION_WALL_FRICTION * j_n;
            let j_t: f32 = (-vt_len / denom_t.max(1.0e-6)).clamp(-max_jt, max_jt);
            vel.set_x(vel.get_x() + tx * j_t * inv_m);
            vel.set_z(vel.get_z() + tz * j_t * inv_m);
            *yaw_rate = (*yaw_rate + r_cross_t * j_t * inv_i)
                .clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
        }
        approach_speed
    }

    /// Integrates a rigid-body vehicle over `sub_dt` with substepped continuous static-world collision detection, realistic bounce/scrape/spin impulses, and zero-penetration enforcement.
    ///
    /// # Arguments
    ///
    /// - `&mut Transform3D` - Flat horizontal vehicle transform updated in place.
    /// - `&mut Vec3` - Mutable horizontal vehicle velocity updated on wall impacts.
    /// - `&mut f32` - Mutable yaw spin rate updated on off-center impacts.
    /// - `(f32, f32)` - `(inv_mass, inv_inertia_yaw)` inertial properties.
    /// - `(usize, AxisAlignedBox3D)` - `(vehicle_obj_idx, local_mesh_bounds)`.
    /// - `VehicleCcdStepCtx3D` - Substep duration, optional playable ground bounds, and vehicle margin.
    ///
    /// # Returns
    ///
    /// - `(bool, f32, Vec3, Vec3)` - `(moved, peak_impact_mps, impact_contact, impact_normal)`.
    fn step_rigid_vehicle_static_ccd(
        &self,
        tr: &mut Transform3D,
        vel: &mut Vec3,
        yaw_rate: &mut f32,
        inertia_pair: (f32, f32),
        vehicle_spec: (usize, AxisAlignedBox3D),
        step_ctx: VehicleCcdStepCtx3D,
    ) -> (bool, f32, Vec3, Vec3) {
        let (vehicle_idx, mesh_bounds): (usize, AxisAlignedBox3D) = vehicle_spec;
        let VehicleCcdStepCtx3D {
            sub_dt,
            ground_limits,
            ground_margin,
        } = step_ctx;
        let mut moved: bool = self.depenetrate_vehicle_static_horizontally(
            tr,
            mesh_bounds,
            vehicle_idx,
            ground_limits,
            ground_margin,
        );
        let mut peak_impact: f32 = 0.0;
        let mut peak_contact: Vec3 = tr.get_position();
        let mut peak_normal: Vec3 = Vec3::new(0.0, 0.0, 1.0);
        let speed: f32 = (vel.get_x() * vel.get_x() + vel.get_z() * vel.get_z()).sqrt();
        let linear_dist: f32 = speed * sub_dt;
        let angular_dist: f32 = yaw_rate.abs() * sub_dt;
        if linear_dist <= 1.0e-6 && angular_dist <= 1.0e-6 {
            return (moved, peak_impact, peak_contact, peak_normal);
        }
        let obb_now: OrientedBox3D = tr.to_oriented_box(mesh_bounds);
        let min_half: f32 = obb_now
            .get_half_extents()
            .get_x()
            .min(obb_now.get_half_extents().get_z())
            .max(0.25);
        let max_lin_step: f32 = (min_half * 0.25).min(COLLISION_CCD_MAX_STEP_M);
        let lin_steps: usize =
            ((linear_dist / max_lin_step).ceil() as usize).clamp(1, COLLISION_CCD_MAX_SUBSTEPS);
        let rot_steps: usize = ((angular_dist / COLLISION_ROT_MAX_STEP_RAD).ceil() as usize)
            .clamp(1, COLLISION_ROT_MAX_SUBSTEPS);
        let substeps: usize = lin_steps.max(rot_steps);
        let step_dt: f32 = sub_dt / (substeps as f32);
        for _ in 0..substeps {
            let d_yaw: f32 = (*yaw_rate) * step_dt;
            if d_yaw.abs() > 1.0e-6 {
                let mut rotated: Transform3D = *tr;
                rotated.set_yaw_rad(tr.get_yaw_rad() + d_yaw);
                if let Some(rot_hit) = self.mesh_oriented_box_static_collision(
                    rotated.to_oriented_box(mesh_bounds),
                    Some(vehicle_idx),
                ) {
                    if rot_hit.get_penetration() <= COLLISION_ROT_MAX_PUSH_M {
                        let mut pushed_rot: Transform3D = rotated;
                        let _: bool = self.depenetrate_vehicle_static_horizontally(
                            &mut pushed_rot,
                            mesh_bounds,
                            vehicle_idx,
                            ground_limits,
                            ground_margin,
                        );
                        let shift_m: f32 = pushed_rot
                            .get_position()
                            .sub(rotated.get_position())
                            .length();
                        if shift_m <= COLLISION_ROT_MAX_PUSH_M
                            && self
                                .mesh_oriented_box_static_collision(
                                    pushed_rot.to_oriented_box(mesh_bounds),
                                    Some(vehicle_idx),
                                )
                                .is_none()
                        {
                            *tr = pushed_rot;
                            moved = true;
                        } else {
                            *yaw_rate *= -0.2;
                        }
                    } else {
                        *yaw_rate *= -0.2;
                    }
                } else {
                    *tr = rotated;
                    moved = true;
                }
            }
            let step_dx: f32 = vel.get_x() * step_dt;
            let step_dz: f32 = vel.get_z() * step_dt;
            if step_dx * step_dx + step_dz * step_dz <= 1.0e-12 {
                continue;
            }
            let cur_pos: Vec3 = tr.get_position();
            let raw_next: Vec3 = Vec3::new(
                cur_pos.get_x() + step_dx,
                cur_pos.get_y(),
                cur_pos.get_z() + step_dz,
            );
            let mut next_pos: Vec3 =
                Self::clamp_horizontal_to_ground(raw_next, ground_limits, ground_margin);
            next_pos.set_y(self.sample_ground_elevation(
                next_pos.get_x(),
                next_pos.get_z(),
                cur_pos.get_y(),
            ));
            if (next_pos.get_x() - raw_next.get_x()).abs() > 1.0e-4 {
                vel.set_x(-vel.get_x() * COLLISION_WALL_RESTITUTION);
            }
            if (next_pos.get_z() - raw_next.get_z()).abs() > 1.0e-4 {
                vel.set_z(-vel.get_z() * COLLISION_WALL_RESTITUTION);
            }
            let mut cand: Transform3D = *tr;
            cand.set_position(next_pos);
            if let Some(hit) = self.mesh_oriented_box_static_collision(
                cand.to_oriented_box(mesh_bounds),
                Some(vehicle_idx),
            ) {
                let raw_hn: Vec3 =
                    Vec3::new(hit.get_normal().get_x(), 0.0, hit.get_normal().get_z());
                let hn: Vec3 = if raw_hn.length_sq() > 1.0e-4 {
                    raw_hn.normalize()
                } else {
                    self.horizontal_collision_normal(
                        cand.to_oriented_box(mesh_bounds),
                        hit.get_object_index(),
                    )
                };
                if hn.length_sq() > 1.0e-6 {
                    let obs_bounds: AxisAlignedBox3D = self
                        .get_objects()
                        .get(hit.get_object_index())
                        .map(SceneObject3D::get_world_bounds)
                        .unwrap_or_else(|| {
                            AxisAlignedBox3D::new(
                                hit.get_contact_point().sub(Vec3::splat(0.5)),
                                hit.get_contact_point().add(Vec3::splat(0.5)),
                            )
                        });
                    let phys_contact: Vec3 = Self::compute_static_contact_point(
                        cand.to_oriented_box(mesh_bounds),
                        hn,
                        obs_bounds,
                        hit.get_contact_point(),
                    );
                    let impact_v: f32 = Self::apply_static_wall_impulse(
                        cur_pos,
                        vel,
                        yaw_rate,
                        inertia_pair,
                        hn,
                        phys_contact,
                    );
                    if impact_v > peak_impact {
                        peak_impact = impact_v;
                        peak_contact = phys_contact;
                        peak_normal = hn;
                    }
                    let slide_dx: f32 = vel.get_x() * step_dt;
                    let slide_dz: f32 = vel.get_z() * step_dt;
                    let push_eps: f32 = COLLISION_MTV_PUSH_EPS;
                    let slide_pos: Vec3 = Self::clamp_horizontal_to_ground(
                        Vec3::new(
                            cur_pos.get_x() + slide_dx + hn.get_x() * push_eps,
                            cur_pos.get_y(),
                            cur_pos.get_z() + slide_dz + hn.get_z() * push_eps,
                        ),
                        ground_limits,
                        ground_margin,
                    );
                    let mut slide_tr: Transform3D = *tr;
                    slide_tr.set_position(slide_pos);
                    if self
                        .mesh_oriented_box_static_collision(
                            slide_tr.to_oriented_box(mesh_bounds),
                            Some(vehicle_idx),
                        )
                        .is_none()
                    {
                        *tr = slide_tr;
                        moved = true;
                        continue;
                    }
                }
                break;
            }
            *tr = cand;
            moved = true;
        }
        if self.depenetrate_vehicle_static_horizontally(
            tr,
            mesh_bounds,
            vehicle_idx,
            ground_limits,
            ground_margin,
        ) {
            moved = true;
        }
        (moved, peak_impact, peak_contact, peak_normal)
    }

    /// Emits bright metallic collision sparks via `World3D::niagara` at a rigid-body impact point.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space contact point.
    /// - `Vec3` - Outward impact normal.
    /// - `f32` - Normalized impact intensity in `[0.0, 1.0]`.
    fn emit_collision_sparks(&mut self, contact: Vec3, normal: Vec3, intensity: f32) {
        if self.get_niagara().get_active_count() >= 56 {
            return;
        }
        let burst: usize = ((3.0 + intensity * 6.0).round() as usize).clamp(2, 9);
        let mut cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
        cfg.set_origin(Vec3::new(
            contact.get_x(),
            contact.get_y().max(0.45),
            contact.get_z(),
        ));
        cfg.set_base_velocity(normal.scale(4.5 + intensity * 7.5).add(Vec3::new(
            0.0,
            2.8 + intensity * 2.5,
            0.0,
        )));
        cfg.set_velocity_spread(3.8 + intensity * 2.5);
        cfg.set_start_color(Color::rgba(255, 196, 36, 255));
        cfg.set_end_color(Color::rgba(255, 72, 0, 80));
        cfg.set_start_size_m(0.12);
        cfg.set_end_size_m(0.03);
        cfg.set_min_lifetime(0.22);
        cfg.set_max_lifetime(0.55);
        cfg.set_emissive_boost(1.75);
        self.get_mut_niagara().emit_burst(burst, &cfg);
    }

    /// Emits natural multi-puff billowing rear-wheel tire smoke clouds via `World3D::niagara` while powersliding (rendered as soft volumetric FBM billboards, zero ground triangles).
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Player vehicle world position.
    /// - `Vec3` - Unit forward heading vector.
    /// - `Vec3` - Unit right lateral vector.
    /// - `f32` - Absolute slip angle in radians.
    fn emit_drift_smoke(
        &mut self,
        car_origin: Vec3,
        car_fwd: Vec3,
        car_right: Vec3,
        slip_abs: f32,
    ) {
        if self.get_niagara().get_active_count() >= 220 {
            return;
        }
        let intensity: f32 = ((slip_abs - 0.10) / 0.45).clamp(0.28, 1.0);
        let rear_center: Vec3 = car_origin
            .sub(car_fwd.scale(1.82))
            .add(Vec3::new(0.0, 0.24, 0.0));
        for side in [-0.90_f32, 0.90_f32] {
            let wheel_pos: Vec3 = rear_center.add(car_right.scale(side));
            let mut smoke_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
            smoke_cfg.set_origin(wheel_pos);
            smoke_cfg.set_base_velocity(
                car_fwd
                    .scale(-1.9 - intensity * 0.8)
                    .add(car_right.scale(side * 0.65))
                    .add(Vec3::new(0.0, 1.05 + intensity * 0.72, 0.0)),
            );
            smoke_cfg.set_velocity_spread(1.35);
            smoke_cfg.set_start_color(Color::rgba(236, 240, 246, (125.0 + intensity * 55.0) as u8));
            smoke_cfg.set_end_color(Color::rgba(184, 194, 208, 0));
            smoke_cfg.set_start_size_m(0.32 + intensity * 0.16);
            smoke_cfg.set_end_size_m(1.35 + intensity * 0.55);
            smoke_cfg.set_min_lifetime(0.75);
            smoke_cfg.set_max_lifetime(1.45);
            smoke_cfg.set_drag(2.35);
            smoke_cfg.set_turbulence(2.15);
            smoke_cfg.set_emissive_boost(0.22);
            self.get_mut_niagara().emit_burst(2, &smoke_cfg);
        }
    }

    /// Emits natural foaming water-splash mist and spray clouds from the vehicle's wheels when driving through the carved river channel.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Player vehicle world position.
    /// - `Vec3` - Unit forward heading vector.
    /// - `Vec3` - Unit right lateral vector.
    /// - `f32` - Vehicle horizontal speed in meters per second.
    /// - `f32` - Local water surface elevation in meters.
    fn emit_river_water_splash(
        &mut self,
        car_origin: Vec3,
        car_fwd: Vec3,
        car_right: Vec3,
        speed_mps: f32,
        water_surface_elev: f32,
    ) {
        if self.get_niagara().get_active_count() >= 240 || speed_mps < 1.2 {
            return;
        }
        let intensity: f32 = ((speed_mps - 1.0) / 18.0).clamp(0.22, 1.0);
        for axle_offset in [-1.55_f32, 1.55_f32] {
            for side in [-0.96_f32, 0.96_f32] {
                let wheel_pt: Vec3 = car_origin
                    .add(car_fwd.scale(axle_offset))
                    .add(car_right.scale(side));
                let splash_pos: Vec3 = Vec3::new(
                    wheel_pt.get_x(),
                    water_surface_elev + 0.12,
                    wheel_pt.get_z(),
                );
                let mut splash_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                splash_cfg.set_origin(splash_pos);
                splash_cfg.set_base_velocity(
                    car_right
                        .scale(side * (2.2 + intensity * 2.8))
                        .sub(car_fwd.scale(0.9 + intensity * 1.4))
                        .add(Vec3::new(0.0, 2.2 + intensity * 2.4, 0.0)),
                );
                splash_cfg.set_velocity_spread(1.45);
                splash_cfg.set_start_color(Color::rgba(
                    232,
                    246,
                    255,
                    (140.0 + intensity * 65.0) as u8,
                ));
                splash_cfg.set_end_color(Color::rgba(196, 224, 240, 0));
                splash_cfg.set_start_size_m(0.24 + intensity * 0.16);
                splash_cfg.set_end_size_m(0.95 + intensity * 0.45);
                splash_cfg.set_min_lifetime(0.45);
                splash_cfg.set_max_lifetime(0.92);
                splash_cfg.set_drag(1.85);
                splash_cfg.set_turbulence(1.9);
                splash_cfg.set_emissive_boost(0.28);
                self.get_mut_niagara().emit_burst(1, &splash_cfg);
            }
        }
    }

    /// Updates the multi-layer 3D volumetric exhaust flame cones, dedicated rear afterburner glow point light, and multi-stage `NiagaraSystem3D` exhaust plumes (idle vapor, high-RPM/boost sparks + embers + hot smoke, and off-throttle/upshift backfire pops) locked directly to the active hero vehicle's physical tailpipes.
    ///
    /// # Arguments
    ///
    /// - `Transform3D` - Live world-space transform of the player hero vehicle.
    /// - `Vec3` - Live world-space velocity vector of the player vehicle in meters per second.
    /// - `PlayerVehiclePhysics3D` - Active player vehicle physics snapshot including boost spool, RPM, and backfire timer.
    /// - `f32` - Active forward/reverse throttle command in `[-1.0, 1.0]`.
    /// - `u64` - Monotonic simulation tick counter for deterministic cadence.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any volumetric exhaust flame cone object updated its visibility or world transform.
    fn update_volumetric_exhaust_fx(
        &mut self,
        car_tr: Transform3D,
        car_vel: Vec3,
        phys: PlayerVehiclePhysics3D,
        throttle: f32,
        sim_tick: u64,
    ) -> bool {
        let style: HeroVehicleStyle = self.get_hero_vehicle_style();
        let tips_local: &[[f32; 3]] = Self::hero_exhaust_tips_local(style);
        let pipe_count: usize = tips_local.len().min(EXHAUST_MAX_PIPES);
        let car_rot: Quat = car_tr.get_rotation();
        let car_scale: f32 = car_tr.get_scale().get_x().max(0.5);
        let exhaust_dir: Vec3 = car_tr.rotate_vec(Vec3::new(0.0, 0.0, 1.0)).normalize();
        let speed_mps: f32 =
            (car_vel.get_x() * car_vel.get_x() + car_vel.get_z() * car_vel.get_z()).sqrt();
        let speed_ratio: f32 = (speed_mps / VEHICLE_BOOST_TOP_SPEED_MPS).clamp(0.0, 1.0);
        let boost_active: bool = phys.get_boost_active();
        let spool: f32 = phys.get_boost_spool().clamp(0.0, 1.0);
        let backfire_t: f32 = phys.get_backfire_timer().max(0.0);
        let backfire_env: f32 = (backfire_t / VEHICLE_BACKFIRE_DURATION_SECS).clamp(0.0, 1.0);
        let rpm_norm: f32 = phys.get_engine_rpm_norm().clamp(0.0, 1.0);
        let t_secs: f32 = self.get_world_time_secs();
        let high_rpm_lick: f32 = if !boost_active && throttle > 0.72 && rpm_norm > 0.84 {
            ((rpm_norm - 0.84) / 0.16).clamp(0.0, 1.0) * 0.28
        } else {
            0.0
        };
        let boost_intensity: f32 = if boost_active {
            (0.46 + 0.54 * spool).clamp(0.0, 1.0)
        } else {
            spool * 0.40
        };
        let backfire_pulse: f32 = backfire_env * (0.62 + 0.38 * (t_secs * 62.0).sin().abs());
        let flame_intensity: f32 = boost_intensity.max(backfire_pulse).max(high_rpm_lick);
        let is_backfire_dominant: bool = !boost_active && backfire_pulse > 0.12;
        let show_cones: bool = flame_intensity > 0.04;
        let mut any_cone_updated: bool = false;
        let flame_slots: [Option<usize>; EXHAUST_TOTAL_FLAME_OBJECTS] = {
            let Self {
                exhaust_flame_objects,
                ..
            } = self;
            *exhaust_flame_objects
        };
        let mut prev_vis: [bool; EXHAUST_TOTAL_FLAME_OBJECTS] = {
            let Self {
                exhaust_flame_visible,
                ..
            } = self;
            *exhaust_flame_visible
        };
        let mut next_vis: [bool; EXHAUST_TOTAL_FLAME_OBJECTS] =
            [false; EXHAUST_TOTAL_FLAME_OBJECTS];
        for (slot_idx, obj_opt) in flame_slots.iter().enumerate() {
            let Some(obj_idx) = *obj_opt else {
                continue;
            };
            let pipe_idx: usize = slot_idx / EXHAUST_LAYERS_PER_PIPE;
            let layer_idx: usize = slot_idx % EXHAUST_LAYERS_PER_PIPE;
            let active_slot: bool = show_cones && pipe_idx < pipe_count;
            next_vis[slot_idx] = active_slot;
            if active_slot {
                let tip: [f32; 3] = tips_local[pipe_idx];
                let world_tip: Vec3 = car_tr.transform_point(Vec3::new(tip[0], tip[1], tip[2]));
                let phase_base: f32 =
                    t_secs * 44.0 + (pipe_idx as f32) * 1.93 + (layer_idx as f32) * 1.31;
                let turb_a: f32 = (phase_base).sin();
                let turb_b: f32 = (phase_base * 1.63 + 0.7).cos();
                let turb_c: f32 = (phase_base * 2.41 - 0.5).sin();
                let (base_rad, base_len, stage_z_off, mat): (f32, f32, f32, PbrMaterial) =
                    match layer_idx {
                        0 => {
                            let rad: f32 = 0.078 * car_scale * (0.90 + 0.14 * turb_a);
                            let len: f32 = (0.42 + 0.34 * speed_ratio)
                                * car_scale
                                * flame_intensity
                                * (0.90 + 0.16 * turb_b);
                            let m: PbrMaterial = PbrMaterial::neon(Color::rgb(225, 248, 255), 5.6);
                            (rad, len, 0.0, m)
                        }
                        1 => {
                            let rad: f32 = 0.064 * car_scale * (0.86 + 0.18 * turb_b);
                            let len: f32 = (0.56 + 0.48 * speed_ratio)
                                * car_scale
                                * flame_intensity
                                * (0.86 + 0.20 * turb_c);
                            let m: PbrMaterial = if is_backfire_dominant {
                                PbrMaterial::neon(Color::rgb(255, 174, 44), 4.4)
                            } else {
                                PbrMaterial::neon(Color::rgb(52, 214, 255), 4.2)
                            };
                            (rad, len, 0.26 * car_scale * flame_intensity, m)
                        }
                        _ => {
                            let rad: f32 = 0.048 * car_scale * (0.82 + 0.24 * turb_c);
                            let len: f32 = (0.64 + 0.56 * speed_ratio)
                                * car_scale
                                * flame_intensity
                                * (0.82 + 0.26 * turb_a);
                            let m: PbrMaterial = PbrMaterial::neon(Color::rgb(255, 118, 22), 3.6);
                            (rad, len, 0.58 * car_scale * flame_intensity, m)
                        }
                    };
                let flick_yaw: f32 = turb_a * (0.045 + (layer_idx as f32) * 0.025);
                let flick_pitch: f32 = turb_b * (0.040 + (layer_idx as f32) * 0.022);
                let spin_roll: f32 = (t_secs * (12.0 + (layer_idx as f32) * 7.0)
                    + (pipe_idx as f32) * 1.5)
                    .rem_euclid(2.0 * PI);
                let flick_rot: Quat = Quat::from_euler_yxz(flick_yaw, flick_pitch, spin_roll);
                let stage_tip: Vec3 =
                    world_tip.add(car_rot.rotate_vec3(Vec3::new(0.0, 0.0, stage_z_off)));
                let cone_tr: Transform3D = Transform3D::from_trs(
                    stage_tip,
                    car_rot.mul_quat(flick_rot),
                    Vec3::new(base_rad, base_rad, base_len.max(0.08)),
                );
                let mesh_id_opt: Option<usize> = self
                    .get_objects()
                    .get(obj_idx)
                    .map(SceneObject3D::get_mesh_id);
                if let Some(m_id) = mesh_id_opt {
                    let local_b: AxisAlignedBox3D = self.local_bounds_for_mesh(m_id);
                    let world_b: AxisAlignedBox3D = cone_tr.transform_bounds(local_b);
                    if let Some(obj_mut) = self.get_mut_objects().get_mut(obj_idx) {
                        obj_mut.set_transform(cone_tr);
                        obj_mut.set_material(mat);
                        obj_mut.set_world_bounds(world_b);
                        if !prev_vis[slot_idx] {
                            let next_ep: u32 = obj_mut.get_teleport_epoch().wrapping_add(1);
                            obj_mut.set_teleport_epoch(next_ep);
                        }
                    }
                    any_cone_updated = true;
                }
            } else if prev_vis[slot_idx] {
                any_cone_updated = true;
            }
            prev_vis[slot_idx] = active_slot;
        }
        {
            let Self {
                exhaust_flame_visible,
                ..
            } = self;
            *exhaust_flame_visible = next_vis;
        }
        let exhaust_light_opt: Option<usize> = {
            let Self {
                exhaust_light_index,
                ..
            } = self;
            *exhaust_light_index
        };
        if let Some(light_idx) = exhaust_light_opt {
            let avg_tip_y: f32 = tips_local[0][1];
            let avg_tip_z: f32 = tips_local[0][2];
            let glow_pos: Vec3 = car_tr
                .transform_point(Vec3::new(0.0, avg_tip_y, avg_tip_z))
                .add(exhaust_dir.scale(0.55));
            let flicker: f32 = 0.84 + 0.16 * (t_secs * 58.0).sin() * (t_secs * 37.0).cos();
            let (glow_color, glow_intensity, glow_radius): (Vec3, f32, f32) = if boost_active {
                let mix_amber: f32 = (0.35 + 0.30 * (t_secs * 29.0).sin().abs()).clamp(0.0, 1.0);
                let col: Vec3 =
                    Vec3::new(0.38, 0.84, 1.0).lerp(Vec3::new(1.0, 0.56, 0.16), mix_amber);
                (col, (3.4 + 3.2 * spool) * flicker, 8.5 + 4.0 * spool)
            } else if backfire_pulse > 0.08 {
                (
                    Vec3::new(1.0, 0.48, 0.14),
                    4.8 * backfire_pulse * flicker,
                    9.2,
                )
            } else if high_rpm_lick > 0.05 {
                (Vec3::new(1.0, 0.58, 0.22), 1.2 * high_rpm_lick, 5.5)
            } else {
                (Vec3::new(0.38, 0.84, 1.0), 0.0, 6.0)
            };
            if let Some(light_mut) = self.get_mut_point_lights().get_mut(light_idx) {
                light_mut.set_position(glow_pos);
                light_mut.set_color(glow_color);
                light_mut.set_intensity(glow_intensity);
                light_mut.set_radius(glow_radius);
            }
        }
        let active_particles: usize = self.get_niagara().get_active_count();
        if boost_active {
            if active_particles < EXHAUST_BOOST_MAX_PARTICLES {
                let core_jet_vel: Vec3 = car_vel
                    .scale(0.84)
                    .add(exhaust_dir.scale(10.5 + 4.5 * spool))
                    .add(Vec3::new(0.0, 0.20, 0.0));
                let ember_vel: Vec3 = car_vel
                    .scale(0.72)
                    .add(exhaust_dir.scale(8.5 + 3.0 * spool))
                    .add(Vec3::new(0.0, 0.45, 0.0));
                let smoke_vel: Vec3 = car_vel
                    .scale(0.45)
                    .add(exhaust_dir.scale(4.2))
                    .add(Vec3::new(0.0, 0.72, 0.0));
                let core_per_pipe: usize = if pipe_count <= 2 { 2 } else { 1 };
                for (p_idx, tip) in tips_local.iter().take(pipe_count).enumerate() {
                    let world_tip: Vec3 = car_tr.transform_point(Vec3::new(tip[0], tip[1], tip[2]));
                    let mut core_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                    core_cfg.set_origin(world_tip.add(exhaust_dir.scale(0.24)));
                    core_cfg.set_base_velocity(core_jet_vel);
                    core_cfg.set_velocity_spread(0.65);
                    core_cfg.set_start_color(Color::rgba(198, 246, 255, 255));
                    core_cfg.set_end_color(Color::rgba(48, 204, 255, 95));
                    core_cfg.set_start_size_m(0.14);
                    core_cfg.set_end_size_m(0.045);
                    core_cfg.set_min_lifetime(0.08);
                    core_cfg.set_max_lifetime(0.17);
                    core_cfg.set_drag(1.6);
                    core_cfg.set_turbulence(1.1);
                    core_cfg.set_emissive_boost(3.15);
                    self.get_mut_niagara().emit_burst(core_per_pipe, &core_cfg);
                    if ((sim_tick as usize + p_idx) & 1) == 0 {
                        let mut ember_cfg: NiagaraEmitterConfig3D =
                            NiagaraEmitterConfig3D::default();
                        ember_cfg.set_origin(world_tip.add(exhaust_dir.scale(0.55)));
                        ember_cfg.set_base_velocity(ember_vel);
                        ember_cfg.set_velocity_spread(1.65);
                        ember_cfg.set_start_color(Color::rgba(255, 202, 64, 250));
                        ember_cfg.set_end_color(Color::rgba(255, 68, 12, 30));
                        ember_cfg.set_start_size_m(0.095);
                        ember_cfg.set_end_size_m(0.025);
                        ember_cfg.set_min_lifetime(0.18);
                        ember_cfg.set_max_lifetime(0.42);
                        ember_cfg.set_drag(2.2);
                        ember_cfg.set_turbulence(2.6);
                        ember_cfg.set_emissive_boost(2.65);
                        self.get_mut_niagara().emit_burst(1, &ember_cfg);
                    }
                    if (sim_tick as usize + p_idx).is_multiple_of(3) {
                        let mut shimmer_cfg: NiagaraEmitterConfig3D =
                            NiagaraEmitterConfig3D::default();
                        shimmer_cfg.set_origin(world_tip.add(exhaust_dir.scale(0.85)));
                        shimmer_cfg.set_base_velocity(smoke_vel);
                        shimmer_cfg.set_velocity_spread(1.15);
                        shimmer_cfg.set_start_color(Color::rgba(232, 214, 196, 125));
                        shimmer_cfg.set_end_color(Color::rgba(136, 146, 160, 0));
                        shimmer_cfg.set_start_size_m(0.16);
                        shimmer_cfg.set_end_size_m(0.52);
                        shimmer_cfg.set_min_lifetime(0.32);
                        shimmer_cfg.set_max_lifetime(0.65);
                        shimmer_cfg.set_drag(2.4);
                        shimmer_cfg.set_turbulence(2.8);
                        shimmer_cfg.set_emissive_boost(0.24);
                        self.get_mut_niagara().emit_burst(1, &shimmer_cfg);
                    }
                }
            }
        } else if backfire_pulse > 0.12 {
            if active_particles < EXHAUST_BOOST_MAX_PARTICLES && (sim_tick & 1) == 0 {
                let pop_vel: Vec3 = car_vel
                    .scale(0.65)
                    .add(exhaust_dir.scale(11.0))
                    .add(Vec3::new(0.0, 0.35, 0.0));
                for tip in tips_local.iter().take(pipe_count) {
                    let world_tip: Vec3 = car_tr.transform_point(Vec3::new(tip[0], tip[1], tip[2]));
                    let mut pop_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                    pop_cfg.set_origin(world_tip.add(exhaust_dir.scale(0.18)));
                    pop_cfg.set_base_velocity(pop_vel);
                    pop_cfg.set_velocity_spread(2.1);
                    pop_cfg.set_start_color(Color::rgba(110, 224, 255, 255));
                    pop_cfg.set_end_color(Color::rgba(255, 112, 20, 40));
                    pop_cfg.set_start_size_m(0.15);
                    pop_cfg.set_end_size_m(0.04);
                    pop_cfg.set_min_lifetime(0.10);
                    pop_cfg.set_max_lifetime(0.24);
                    pop_cfg.set_drag(2.6);
                    pop_cfg.set_turbulence(2.2);
                    pop_cfg.set_emissive_boost(3.0);
                    self.get_mut_niagara().emit_burst(2, &pop_cfg);
                }
            }
        } else if active_particles < EXHAUST_VAPOR_MAX_PARTICLES {
            let vapor_cadence: u64 = if throttle.abs() > 0.25 { 4 } else { 10 };
            if sim_tick.is_multiple_of(vapor_cadence) {
                let pipe_pick: usize = ((sim_tick / vapor_cadence) as usize) % pipe_count.max(1);
                let tip: [f32; 3] = tips_local[pipe_pick];
                let world_tip: Vec3 = car_tr.transform_point(Vec3::new(tip[0], tip[1], tip[2]));
                let vapor_push: f32 = 1.6 + throttle.abs() * 2.8 + speed_ratio * 2.2;
                let mut vapor_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                vapor_cfg.set_origin(world_tip.add(exhaust_dir.scale(0.08)));
                vapor_cfg.set_base_velocity(
                    car_vel
                        .scale(0.35)
                        .add(exhaust_dir.scale(vapor_push))
                        .add(Vec3::new(0.0, 0.55, 0.0)),
                );
                vapor_cfg.set_velocity_spread(0.42);
                vapor_cfg.set_start_color(Color::rgba(220, 228, 238, 102));
                vapor_cfg.set_end_color(Color::rgba(176, 188, 202, 0));
                vapor_cfg.set_start_size_m(0.085);
                vapor_cfg.set_end_size_m(0.28);
                vapor_cfg.set_min_lifetime(0.42);
                vapor_cfg.set_max_lifetime(0.82);
                vapor_cfg.set_drag(2.2);
                vapor_cfg.set_turbulence(1.1);
                vapor_cfg.set_emissive_boost(0.12);
                self.get_mut_niagara().emit_burst(1, &vapor_cfg);
            }
        }
        any_cone_updated
    }

    /// Probes whether placing an NPC at distance `probe_dist` along `heading_yaw` (plus an intermediate midpoint check for long probes) is free of static obstacles, map borders, and the East coastal bay.
    ///
    /// # Arguments
    ///
    /// - `(usize, Vec3, Vec3, AxisAlignedBox3D)` - Querying NPC `(object_index, position, scale, local_bounds)`.
    /// - `f32` - Candidate heading yaw in radians.
    /// - `f32` - Forward probe distance in meters.
    /// - `(Option<(f32, f32, f32, f32)>, f32)` - Playable `(ground_limits, vehicle_margin_m)`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the probed corridor is completely obstacle-free and inside playable limits.
    #[must_use]
    fn npc_probe_heading_clear(
        &self,
        npc_geo: (usize, Vec3, Vec3, AxisAlignedBox3D),
        heading_yaw: f32,
        probe_dist: f32,
        bounds_ctx: (Option<(f32, f32, f32, f32)>, f32),
    ) -> bool {
        let (npc_idx, pos, scale, local_bounds): (usize, Vec3, Vec3, AxisAlignedBox3D) = npc_geo;
        let (ground_limits, margin): (Option<(f32, f32, f32, f32)>, f32) = bounds_ctx;
        let dir: Vec3 = Vec3::new(-heading_yaw.sin(), 0.0, -heading_yaw.cos());
        let check_dists: [f32; 2] = if probe_dist > 5.0 {
            [probe_dist * 0.52, probe_dist]
        } else {
            [probe_dist, probe_dist]
        };
        let check_len: usize = if probe_dist > 5.0 { 2 } else { 1 };
        for dist_m in check_dists.into_iter().take(check_len) {
            let probe_pos: Vec3 = pos.add(dir.scale(dist_m));
            if let Some((min_x, max_x, min_z, max_z)) = ground_limits {
                let bound_pad: f32 = margin + 2.0;
                let east_limit: f32 = (max_x - bound_pad).min(CITY_EAST_OCEAN_MIN_X - 3.5);
                if probe_pos.get_x() < min_x + bound_pad
                    || probe_pos.get_x() > east_limit
                    || probe_pos.get_z() < min_z + bound_pad
                    || probe_pos.get_z() > max_z - bound_pad
                {
                    return false;
                }
            }
            let probe_tr: Transform3D = Transform3D::new(probe_pos, heading_yaw, scale);
            if self
                .mesh_oriented_box_static_collision(
                    probe_tr.to_oriented_box(local_bounds),
                    Some(npc_idx),
                )
                .is_some()
            {
                return false;
            }
        }
        true
    }

    /// Evaluates the 5-ray multi-range obstacle feeler fan (`-55°, -25°, 0°, +25°, +55°` at near `3.5m` and far `9.5m`) for any NPC vehicle, returning an avoidance steering override, speed multiplier, and left/right overtake clearance flags.
    ///
    /// # Arguments
    ///
    /// - `(usize, Vec3, Vec3, AxisAlignedBox3D)` - Querying NPC `(object_index, position, scale, local_bounds)`.
    /// - `f32` - Current NPC yaw in radians.
    /// - `f32` - Unmodified desired heading error in radians.
    /// - `(Option<(f32, f32, f32, f32)>, f32)` - Playable `(ground_limits, vehicle_margin_m)`.
    ///
    /// # Returns
    ///
    /// - `(Option<f32>, f32, bool, bool)` - `(avoid_yaw_override, speed_scale, left_open, right_open)`.
    #[must_use]
    fn npc_evaluate_5ray_feelers(
        &self,
        npc_geo: (usize, Vec3, Vec3, AxisAlignedBox3D),
        yaw: f32,
        desired_yaw_err: f32,
        bounds_ctx: (Option<(f32, f32, f32, f32)>, f32),
    ) -> (Option<f32>, f32, bool, bool) {
        let center_near: bool =
            self.npc_probe_heading_clear(npc_geo, yaw, NPC_FEELER_NEAR_M, bounds_ctx);
        let center_far: bool =
            center_near && self.npc_probe_heading_clear(npc_geo, yaw, NPC_FEELER_FAR_M, bounds_ctx);
        let inner_right_near: bool = self.npc_probe_heading_clear(
            npc_geo,
            yaw + NPC_FEELER_ANGLES_RAD[1],
            NPC_FEELER_NEAR_M,
            bounds_ctx,
        );
        let inner_left_near: bool = self.npc_probe_heading_clear(
            npc_geo,
            yaw + NPC_FEELER_ANGLES_RAD[3],
            NPC_FEELER_NEAR_M,
            bounds_ctx,
        );
        if center_far {
            let left_open: bool = inner_left_near
                || self.npc_probe_heading_clear(
                    npc_geo,
                    yaw + NPC_FEELER_ANGLES_RAD[4],
                    NPC_FEELER_NEAR_M,
                    bounds_ctx,
                );
            let right_open: bool = inner_right_near
                || self.npc_probe_heading_clear(
                    npc_geo,
                    yaw + NPC_FEELER_ANGLES_RAD[0],
                    NPC_FEELER_NEAR_M,
                    bounds_ctx,
                );
            return (None, 1.0, left_open, right_open);
        }
        let mut best_angle: f32 = 0.0;
        let mut best_score: f32 = -1.0e6;
        let mut any_near_clear: bool = false;
        let mut left_open: bool = inner_left_near;
        let mut right_open: bool = inner_right_near;
        for (ray_idx, &ang_off) in NPC_FEELER_ANGLES_RAD.iter().enumerate() {
            let near_ok: bool = match ray_idx {
                1 => inner_right_near,
                2 => center_near,
                3 => inner_left_near,
                _ => self.npc_probe_heading_clear(
                    npc_geo,
                    yaw + ang_off,
                    NPC_FEELER_NEAR_M,
                    bounds_ctx,
                ),
            };
            let far_ok: bool = if !near_ok {
                false
            } else if ray_idx == 2 {
                center_far
            } else {
                self.npc_probe_heading_clear(npc_geo, yaw + ang_off, NPC_FEELER_FAR_M, bounds_ctx)
            };
            if ray_idx == 0 && near_ok {
                right_open = true;
            }
            if ray_idx == 4 && near_ok {
                left_open = true;
            }
            if near_ok {
                any_near_clear = true;
                let align_bonus: f32 = if ang_off * desired_yaw_err >= 0.0 {
                    0.35
                } else {
                    0.0
                };
                let score: f32 =
                    2.0 + if far_ok { 3.0 } else { 0.0 } - ang_off.abs() * 0.55 + align_bonus;
                if score > best_score {
                    best_score = score;
                    best_angle = ang_off;
                }
            }
        }
        if !any_near_clear {
            let fallback_steer: f32 = if desired_yaw_err >= 0.0 { 1.15 } else { -1.15 };
            return (Some(fallback_steer), 0.22, left_open, right_open);
        }
        let speed_scale: f32 = if center_near { 0.72 } else { 0.48 };
        (Some(best_angle), speed_scale, left_open, right_open)
    }

    /// Scans 8 candidate forward escape headings (`±35°, ±70°, ±105°, ±140°`) plus straight-ahead and full turnaround after a reverse unstick maneuver to lock onto a verified obstacle-free escape route.
    ///
    /// # Arguments
    ///
    /// - `(usize, Vec3, Vec3, AxisAlignedBox3D)` - Querying NPC `(object_index, position, scale, local_bounds)`.
    /// - `f32` - Current NPC yaw in radians.
    /// - `Vec3` - Last recorded outward wall normal to steer away from.
    /// - `(Option<(f32, f32, f32, f32)>, f32)` - Playable `(ground_limits, vehicle_margin_m)`.
    ///
    /// # Returns
    ///
    /// - `f32` - Verified obstacle-free world escape heading in radians.
    #[must_use]
    fn npc_scan_escape_heading(
        &self,
        npc_geo: (usize, Vec3, Vec3, AxisAlignedBox3D),
        yaw: f32,
        last_wall_n: Vec3,
        bounds_ctx: (Option<(f32, f32, f32, f32)>, f32),
    ) -> f32 {
        let mut best_yaw: f32 = Self::wrap_angle_rad(yaw + PI);
        let mut best_score: f32 = -1.0e6;
        let has_wall_n: bool = last_wall_n.length_sq() > 0.1;
        let candidates: [f32; 10] = [
            0.0,
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[0],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[1],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[2],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[3],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[4],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[5],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[6],
            NPC_ESCAPE_CANDIDATE_ANGLES_RAD[7],
            PI,
        ];
        for &offset in candidates.iter() {
            let cand_yaw: f32 = Self::wrap_angle_rad(yaw + offset);
            let near_ok: bool =
                self.npc_probe_heading_clear(npc_geo, cand_yaw, NPC_FEELER_NEAR_M, bounds_ctx);
            if !near_ok {
                continue;
            }
            let far_ok: bool =
                self.npc_probe_heading_clear(npc_geo, cand_yaw, NPC_FEELER_FAR_M, bounds_ctx);
            let cand_fwd: Vec3 = Vec3::new(-cand_yaw.sin(), 0.0, -cand_yaw.cos());
            let away_wall: f32 = if has_wall_n {
                cand_fwd.dot(last_wall_n) * 1.4
            } else {
                0.0
            };
            let turn_cost: f32 = offset.abs() * 0.22;
            let score: f32 = 3.0 + if far_ok { 5.0 } else { 0.0 } + away_wall - turn_cost;
            if score > best_score {
                best_score = score;
                best_yaw = cand_yaw;
            }
        }
        best_yaw
    }

    /// Evaluates nearby dynamic vehicles ahead of `npc_idx`, separating stationary-player cautious waiting from oncoming reciprocal right-hand passing (zero mutual deadlock) and same-direction smooth overtaking.
    ///
    /// # Arguments
    ///
    /// - `usize` - Querying NPC scene object index.
    /// - `Vec3` - NPC world center position.
    /// - `Vec3` - Unit forward direction of the NPC.
    /// - `Vec3` - Unit right vector of the NPC.
    /// - `f32` - Current forward speed of the NPC in meters per second.
    /// - `(bool, bool)` - `(left_open, right_open)` lateral obstacle clearance flags from the 5-ray feelers.
    ///
    /// # Returns
    ///
    /// - `(Option<f32>, f32, f32)` - `(stationary_player_gap, traffic_steer_bias_rad, traffic_speed_scale)`.
    #[must_use]
    fn npc_sense_traffic(
        &self,
        npc_idx: usize,
        pos: Vec3,
        fwd: Vec3,
        right: Vec3,
        npc_fwd_speed: f32,
        side_open: (bool, bool),
    ) -> (Option<f32>, f32, f32) {
        let (left_open, right_open): (bool, bool) = side_open;
        let mut stationary_player_gap: Option<f32> = None;
        let mut steer_bias: f32 = 0.0;
        let mut speed_scale: f32 = 1.0;
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let player_opt: Option<usize> = self.vehicle_index();
        let player_vel: Vec3 = self.player_velocity();
        let Self {
            traffic_vehicles, ..
        } = self;
        /// Evaluates collision and overtaking avoidance for one candidate obstacle relative to `npc_idx`.
        ///
        /// # Arguments
        ///
        /// - `&[SceneObject3D]` - Scene object slice containing vehicle transforms.
        /// - `usize` - Current NPC vehicle index.
        /// - `(Vec3, Vec3, Vec3)` - NPC `(position, forward, right)` world basis.
        /// - `f32` - NPC forward speed in meters per second.
        /// - `(bool, bool)` - Free-lane flags `(left_open, right_open)`.
        /// - `(usize, bool, Vec3)` - Target `(object_index, is_player, velocity)`.
        /// - `(&mut Option<f32>, &mut f32, &mut f32)` - Mutable `(stationary_gap, steer, speed_scale)` accumulators.
        fn eval_target(
            objects: &[SceneObject3D],
            npc_idx: usize,
            npc_frame: (Vec3, Vec3, Vec3),
            npc_fwd_speed: f32,
            side_open: (bool, bool),
            other_spec: (usize, bool, Vec3),
            out_state: (&mut Option<f32>, &mut f32, &mut f32),
        ) {
            let (pos, fwd, right): (Vec3, Vec3, Vec3) = npc_frame;
            let (left_open, right_open): (bool, bool) = side_open;
            let (other_idx, is_player, other_vel): (usize, bool, Vec3) = other_spec;
            let (stationary_gap, steer, spd_scale): (&mut Option<f32>, &mut f32, &mut f32) =
                out_state;
            if other_idx == npc_idx {
                return;
            }
            let Some(other_obj) = objects.get(other_idx) else {
                return;
            };
            let other_tr: Transform3D = other_obj.get_transform();
            let other_pos: Vec3 = other_tr.get_position();
            let dx: f32 = other_pos.get_x() - pos.get_x();
            let dz: f32 = other_pos.get_z() - pos.get_z();
            if dx.abs() > 18.5 || dz.abs() > 18.5 {
                return;
            }
            let diff: Vec3 = Vec3::new(dx, 0.0, dz);
            let fwd_d: f32 = diff.dot(fwd);
            if fwd_d <= 0.35 || fwd_d >= 18.0 {
                return;
            }
            let lat_signed: f32 = diff.dot(right);
            let lat_abs: f32 = lat_signed.abs();
            if lat_abs > 3.6 {
                return;
            }
            let other_speed: f32 = (other_vel.get_x() * other_vel.get_x()
                + other_vel.get_z() * other_vel.get_z())
            .sqrt();
            if is_player && other_speed < 0.8 && fwd_d < 16.0 && lat_abs <= 2.75 {
                *stationary_gap = Some(
                    (*stationary_gap)
                        .map(|prev: f32| prev.min(fwd_d))
                        .unwrap_or(fwd_d),
                );
                return;
            }
            let other_yaw: f32 = other_tr.get_yaw_rad();
            let other_fwd: Vec3 = Vec3::new(-other_yaw.sin(), 0.0, -other_yaw.cos());
            let heading_dot: f32 = fwd.dot(other_fwd);
            let urgency: f32 = ((18.0 - fwd_d) / 14.0).clamp(0.25, 1.0);
            if heading_dot < -0.30 {
                let avoid_sign: f32 = if !right_open && left_open {
                    1.0
                } else if !left_open && right_open {
                    -1.0
                } else if lat_signed > 0.65 {
                    1.0
                } else {
                    let steer_right: bool = lat_signed < -0.65 || right_open;
                    if steer_right || npc_idx < other_idx {
                        -1.0
                    } else {
                        1.0
                    }
                };
                *steer += avoid_sign * (0.55 + 0.65 * urgency);
                *spd_scale = (*spd_scale).min(0.76 - 0.16 * urgency);
            } else if fwd_d < 15.0 && lat_abs < 2.85 {
                let other_fwd_speed: f32 = other_vel.dot(fwd);
                if other_fwd_speed < npc_fwd_speed - 0.5 || other_speed < 1.8 {
                    let pass_sign: f32 = if left_open && !right_open {
                        1.0
                    } else if right_open && !left_open {
                        -1.0
                    } else if left_open && right_open {
                        if lat_signed >= 0.0 { 1.0 } else { -1.0 }
                    } else {
                        0.0
                    };
                    if pass_sign != 0.0 {
                        *steer += pass_sign * (0.48 + 0.52 * urgency);
                        *spd_scale = (*spd_scale).min(0.84 - 0.18 * urgency);
                    } else if fwd_d < 7.0 {
                        *spd_scale = (*spd_scale).min(((fwd_d - 4.0) / 3.0).clamp(0.18, 0.70));
                    } else {
                        *spd_scale = (*spd_scale).min(0.65);
                    }
                }
            }
        }
        if let Some(p_idx) = player_opt {
            eval_target(
                objects,
                npc_idx,
                (pos, fwd, right),
                npc_fwd_speed,
                (left_open, right_open),
                (p_idx, true, player_vel),
                (
                    &mut stationary_player_gap,
                    &mut steer_bias,
                    &mut speed_scale,
                ),
            );
        }
        for npc_car in traffic_vehicles.iter() {
            let other_idx: usize = npc_car.get_object_index();
            if player_opt == Some(other_idx) {
                continue;
            }
            eval_target(
                objects,
                npc_idx,
                (pos, fwd, right),
                npc_fwd_speed,
                (left_open, right_open),
                (other_idx, false, npc_car.get_vel()),
                (
                    &mut stationary_player_gap,
                    &mut steer_bias,
                    &mut speed_scale,
                ),
            );
        }
        (
            stationary_player_gap,
            steer_bias.clamp(-1.35, 1.35),
            speed_scale.clamp(0.18, 1.0),
        )
    }

    /// Resolves all dynamic vehicle-vs-vehicle rigid-body OBB SAT collisions (Player-vs-NPC and NPC-vs-NPC) with positional separation, momentum transfer, spin torque, off-road knockback, and collision sparks.
    ///
    /// # Arguments
    ///
    /// - `Option<(f32, f32, f32, f32)>` - Optional playable horizontal ground bounds.
    ///
    /// # Returns
    ///
    /// - `(bool, f32, Vec3, Vec3)` - `(any_moved, player_impact_mps, impact_contact, impact_normal)`.
    fn resolve_dynamic_vehicle_collisions(
        &mut self,
        ground_limits: Option<(f32, f32, f32, f32)>,
    ) -> (bool, f32, Vec3, Vec3) {
        let player_opt: Option<usize> = self.vehicle_index();
        let npc_count: usize = self.traffic_vehicle_count();
        let total_bodies: usize = npc_count + usize::from(player_opt.is_some());
        if total_bodies < 2 {
            return (false, 0.0, Vec3::zero(), Vec3::new(0.0, 0.0, 1.0));
        }
        let mut any_moved: bool = false;
        let mut player_peak_impact: f32 = 0.0;
        let mut player_peak_contact: Vec3 = Vec3::zero();
        let mut player_peak_normal: Vec3 = Vec3::new(0.0, 0.0, 1.0);
        let player_offset: usize = usize::from(player_opt.is_some());
        let mut sap_stack: [(f32, f32, f32, f32, usize, usize); 64] =
            [(0.0, 0.0, 0.0, 0.0, 0, 0); 64];
        let mut sap_heap: Vec<(f32, f32, f32, f32, usize, usize)> = Vec::new();
        let mut pair_stack: [(usize, usize); 128] = [(0, 0); 128];
        let mut pair_heap: Vec<(usize, usize)> = Vec::new();
        for _ in 0..2_usize {
            let mut sap_len: usize = 0;
            sap_heap.clear();
            let use_sap_heap: bool = total_bodies > 64;
            for body_slot in 0..total_bodies {
                let obj_idx: usize = if player_opt.is_some() && body_slot == 0 {
                    match player_opt {
                        Some(p_idx) => p_idx,
                        None => continue,
                    }
                } else {
                    match self.traffic_vehicle_object_index(body_slot - player_offset) {
                        Some(n_idx) => n_idx,
                        None => continue,
                    }
                };
                if let Some(obj) = self.get_objects().get(obj_idx) {
                    let wb: AxisAlignedBox3D = obj.get_world_bounds();
                    let entry: (f32, f32, f32, f32, usize, usize) = (
                        wb.get_min().get_x() - 0.35,
                        wb.get_max().get_x() + 0.35,
                        wb.get_min().get_z() - 0.35,
                        wb.get_max().get_z() + 0.35,
                        body_slot,
                        obj_idx,
                    );
                    if use_sap_heap {
                        sap_heap.push(entry);
                    } else {
                        sap_stack[sap_len] = entry;
                        sap_len += 1;
                    }
                }
            }
            let sap_slice: &mut [(f32, f32, f32, f32, usize, usize)] = if use_sap_heap {
                sap_heap.as_mut_slice()
            } else {
                &mut sap_stack[..sap_len]
            };
            sap_slice.sort_unstable_by(
                |lhs: &(f32, f32, f32, f32, usize, usize),
                 rhs: &(f32, f32, f32, f32, usize, usize)| {
                    lhs.0.total_cmp(&rhs.0)
                },
            );
            let mut pair_stack_len: usize = 0;
            pair_heap.clear();
            let active_sap_len: usize = sap_slice.len();
            for i in 0..active_sap_len {
                let (_, max_x_i, min_z_i, max_z_i, slot_i, _): (f32, f32, f32, f32, usize, usize) =
                    sap_slice[i];
                for &(min_x_j, _, min_z_j, max_z_j, slot_j, _) in
                    sap_slice.iter().take(active_sap_len).skip(i + 1)
                {
                    if min_x_j > max_x_i {
                        break;
                    }
                    if max_z_i < min_z_j || max_z_j < min_z_i {
                        continue;
                    }
                    let pair: (usize, usize) = if slot_i < slot_j {
                        (slot_i, slot_j)
                    } else {
                        (slot_j, slot_i)
                    };
                    if pair_stack_len < 128 && pair_heap.is_empty() {
                        pair_stack[pair_stack_len] = pair;
                        pair_stack_len += 1;
                    } else {
                        if pair_heap.is_empty() {
                            pair_heap.extend_from_slice(&pair_stack[..pair_stack_len]);
                        }
                        pair_heap.push(pair);
                    }
                }
            }
            let pairs_slice: &[(usize, usize)] = if pair_heap.is_empty() {
                &pair_stack[..pair_stack_len]
            } else {
                pair_heap.as_slice()
            };
            for &(idx_a, idx_b) in pairs_slice.iter() {
                {
                    let is_a_player: bool = player_opt.is_some() && idx_a == 0;
                    let obj_a: usize = if is_a_player {
                        match player_opt {
                            Some(p_idx) => p_idx,
                            None => continue,
                        }
                    } else {
                        match self.traffic_vehicle_object_index(idx_a - player_offset) {
                            Some(n_idx) => n_idx,
                            None => continue,
                        }
                    };
                    let npc_slot_b: usize = idx_b - player_offset;
                    let Some(obj_b) = self.traffic_vehicle_object_index(npc_slot_b) else {
                        continue;
                    };
                    let Some((mut tr_a, mesh_a)) = self
                        .get_objects()
                        .get(obj_a)
                        .map(|o: &SceneObject3D| (o.get_transform(), o.get_mesh_id()))
                    else {
                        continue;
                    };
                    let Some((mut tr_b, mesh_b)) = self
                        .get_objects()
                        .get(obj_b)
                        .map(|o: &SceneObject3D| (o.get_transform(), o.get_mesh_id()))
                    else {
                        continue;
                    };
                    let bounds_a: AxisAlignedBox3D = self.local_bounds_for_mesh(mesh_a);
                    let bounds_b: AxisAlignedBox3D = self.local_bounds_for_mesh(mesh_b);
                    let obb_a: OrientedBox3D = tr_a.to_oriented_box(bounds_a);
                    let obb_b: OrientedBox3D = tr_b.to_oriented_box(bounds_b);
                    let Some((normal_ba, pen, contact)) = obb_a.intersect_oriented_box_xz(&obb_b)
                    else {
                        continue;
                    };
                    let (mut vel_a, mut omega_a, mass_a, inv_i_a): (Vec3, f32, f32, f32) =
                        if is_a_player {
                            (
                                self.player_velocity(),
                                self.player_yaw_rate(),
                                VEHICLE_PLAYER_MASS_KG,
                                1.0 / VEHICLE_PLAYER_INERTIA_YAW,
                            )
                        } else {
                            let Self {
                                traffic_vehicles, ..
                            } = self;
                            let npc_a: NpcVehicle3D = traffic_vehicles[idx_a - player_offset];
                            (
                                npc_a.get_vel(),
                                npc_a.get_yaw_rate(),
                                npc_a.get_mass(),
                                1.0 / VEHICLE_NPC_INERTIA_YAW,
                            )
                        };
                    let (mut vel_b, mut omega_b, mass_b, inv_i_b): (Vec3, f32, f32, f32) = {
                        let Self {
                            traffic_vehicles, ..
                        } = self;
                        let npc_b: NpcVehicle3D = traffic_vehicles[npc_slot_b];
                        (
                            npc_b.get_vel(),
                            npc_b.get_yaw_rate(),
                            npc_b.get_mass(),
                            1.0 / VEHICLE_NPC_INERTIA_YAW,
                        )
                    };
                    let inv_m_a: f32 = 1.0 / mass_a.max(100.0);
                    let inv_m_b: f32 = 1.0 / mass_b.max(100.0);
                    let inv_m_sum: f32 = inv_m_a + inv_m_b;
                    let total_push: f32 = pen + COLLISION_MTV_PUSH_EPS;
                    let share_a: f32 = total_push * (inv_m_a / inv_m_sum);
                    let share_b: f32 = total_push * (inv_m_b / inv_m_sum);
                    let margin_a: f32 = obb_a
                        .get_half_extents()
                        .get_x()
                        .max(obb_a.get_half_extents().get_z());
                    let margin_b: f32 = obb_b
                        .get_half_extents()
                        .get_x()
                        .max(obb_b.get_half_extents().get_z());
                    let cand_pos_a: Vec3 = Self::clamp_horizontal_to_ground(
                        tr_a.get_position().add(normal_ba.scale(share_a)),
                        ground_limits,
                        margin_a,
                    );
                    let cand_pos_b: Vec3 = Self::clamp_horizontal_to_ground(
                        tr_b.get_position().sub(normal_ba.scale(share_b)),
                        ground_limits,
                        margin_b,
                    );
                    let mut cand_tr_a: Transform3D = tr_a;
                    cand_tr_a.set_position(cand_pos_a);
                    let mut cand_tr_b: Transform3D = tr_b;
                    cand_tr_b.set_position(cand_pos_b);
                    let a_static_ok: bool = self
                        .mesh_oriented_box_static_collision(
                            cand_tr_a.to_oriented_box(bounds_a),
                            Some(obj_a),
                        )
                        .is_none();
                    let b_static_ok: bool = self
                        .mesh_oriented_box_static_collision(
                            cand_tr_b.to_oriented_box(bounds_b),
                            Some(obj_b),
                        )
                        .is_none();
                    if a_static_ok && b_static_ok {
                        tr_a = cand_tr_a;
                        tr_b = cand_tr_b;
                    } else if b_static_ok {
                        let full_b: Vec3 = Self::clamp_horizontal_to_ground(
                            tr_b.get_position().sub(normal_ba.scale(total_push)),
                            ground_limits,
                            margin_b,
                        );
                        tr_b.set_position(full_b);
                    } else if a_static_ok {
                        let full_a: Vec3 = Self::clamp_horizontal_to_ground(
                            tr_a.get_position().add(normal_ba.scale(total_push)),
                            ground_limits,
                            margin_a,
                        );
                        tr_a.set_position(full_a);
                    } else {
                        tr_a = cand_tr_a;
                        tr_b = cand_tr_b;
                        let _: bool = self.depenetrate_vehicle_static_horizontally(
                            &mut tr_a,
                            bounds_a,
                            obj_a,
                            ground_limits,
                            margin_a,
                        );
                        let _: bool = self.depenetrate_vehicle_static_horizontally(
                            &mut tr_b,
                            bounds_b,
                            obj_b,
                            ground_limits,
                            margin_b,
                        );
                    }
                    let pos_a: Vec3 = tr_a.get_position();
                    let pos_b: Vec3 = tr_b.get_position();
                    let ra_x: f32 = (contact.get_x() - pos_a.get_x()).clamp(-2.6, 2.6);
                    let ra_z: f32 = (contact.get_z() - pos_a.get_z()).clamp(-2.6, 2.6);
                    let rb_x: f32 = (contact.get_x() - pos_b.get_x()).clamp(-2.6, 2.6);
                    let rb_z: f32 = (contact.get_z() - pos_b.get_z()).clamp(-2.6, 2.6);
                    let va_pt_x: f32 = vel_a.get_x() + omega_a * ra_z;
                    let va_pt_z: f32 = vel_a.get_z() - omega_a * ra_x;
                    let vb_pt_x: f32 = vel_b.get_x() + omega_b * rb_z;
                    let vb_pt_z: f32 = vel_b.get_z() - omega_b * rb_x;
                    let vrel_x: f32 = va_pt_x - vb_pt_x;
                    let vrel_z: f32 = va_pt_z - vb_pt_z;
                    let vrel_n: f32 = vrel_x * normal_ba.get_x() + vrel_z * normal_ba.get_z();
                    let mut impact_dv_a: f32 = 0.0;
                    let mut impact_dv_b: f32 = 0.0;
                    if vrel_n < 0.0 {
                        let ra_cross_n: f32 = ra_z * normal_ba.get_x() - ra_x * normal_ba.get_z();
                        let rb_cross_n: f32 = rb_z * normal_ba.get_x() - rb_x * normal_ba.get_z();
                        let denom_n: f32 = inv_m_a
                            + inv_m_b
                            + (ra_cross_n * ra_cross_n) * inv_i_a
                            + (rb_cross_n * rb_cross_n) * inv_i_b;
                        let restitution: f32 = if -vrel_n > 1.5 {
                            COLLISION_CAR_RESTITUTION
                        } else {
                            0.05
                        };
                        let j_n: f32 =
                            (-(1.0 + restitution) * vrel_n / denom_n.max(1.0e-6)).max(0.0);
                        vel_a.set_x(vel_a.get_x() + normal_ba.get_x() * j_n * inv_m_a);
                        vel_a.set_z(vel_a.get_z() + normal_ba.get_z() * j_n * inv_m_a);
                        omega_a = (omega_a + ra_cross_n * j_n * inv_i_a)
                            .clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
                        vel_b.set_x(vel_b.get_x() - normal_ba.get_x() * j_n * inv_m_b);
                        vel_b.set_z(vel_b.get_z() - normal_ba.get_z() * j_n * inv_m_b);
                        omega_b = (omega_b - rb_cross_n * j_n * inv_i_b)
                            .clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
                        impact_dv_a = j_n * inv_m_a;
                        impact_dv_b = j_n * inv_m_b;
                        let vt_x: f32 = vrel_x - normal_ba.get_x() * vrel_n;
                        let vt_z: f32 = vrel_z - normal_ba.get_z() * vrel_n;
                        let vt_len: f32 = (vt_x * vt_x + vt_z * vt_z).sqrt();
                        if vt_len > 1.0e-4 && j_n > 0.0 {
                            let tx: f32 = vt_x / vt_len;
                            let tz: f32 = vt_z / vt_len;
                            let ra_cross_t: f32 = ra_z * tx - ra_x * tz;
                            let rb_cross_t: f32 = rb_z * tx - rb_x * tz;
                            let denom_t: f32 = inv_m_a
                                + inv_m_b
                                + (ra_cross_t * ra_cross_t) * inv_i_a
                                + (rb_cross_t * rb_cross_t) * inv_i_b;
                            let max_jt: f32 = COLLISION_CAR_FRICTION * j_n;
                            let j_t: f32 = (-vt_len / denom_t.max(1.0e-6)).clamp(-max_jt, max_jt);
                            vel_a.set_x(vel_a.get_x() + tx * j_t * inv_m_a);
                            vel_a.set_z(vel_a.get_z() + tz * j_t * inv_m_a);
                            omega_a = (omega_a + ra_cross_t * j_t * inv_i_a)
                                .clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
                            vel_b.set_x(vel_b.get_x() - tx * j_t * inv_m_b);
                            vel_b.set_z(vel_b.get_z() - tz * j_t * inv_m_b);
                            omega_b = (omega_b - rb_cross_t * j_t * inv_i_b)
                                .clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
                        }
                        let closing: f32 = -vrel_n;
                        if is_a_player && closing > player_peak_impact {
                            player_peak_impact = closing;
                            player_peak_contact = contact;
                            player_peak_normal = normal_ba;
                        }
                        if closing > 2.5 {
                            let spark_int: f32 = ((closing - 2.0) / 24.0).clamp(0.15, 1.0);
                            self.emit_collision_sparks(contact, normal_ba, spark_int);
                        }
                    }
                    let wb_a: AxisAlignedBox3D = tr_a.transform_bounds(bounds_a);
                    let wb_b: AxisAlignedBox3D = tr_b.transform_bounds(bounds_b);
                    if let Some(o_a) = self.get_mut_objects().get_mut(obj_a) {
                        o_a.set_transform(tr_a);
                        o_a.set_world_bounds(wb_a);
                    }
                    if let Some(o_b) = self.get_mut_objects().get_mut(obj_b) {
                        o_b.set_transform(tr_b);
                        o_b.set_world_bounds(wb_b);
                    }
                    if is_a_player {
                        let Self { player_physics, .. } = self;
                        player_physics.set_vel(vel_a);
                        player_physics.set_yaw_rate(omega_a);
                    } else {
                        let slot_a: usize = idx_a - player_offset;
                        let Self {
                            traffic_vehicles, ..
                        } = self;
                        let npc_a: &mut NpcVehicle3D = &mut traffic_vehicles[slot_a];
                        npc_a.set_vel(vel_a);
                        npc_a.set_yaw_rate(omega_a);
                        if impact_dv_a > 1.5 {
                            let rec_s: f32 = (1.4 + impact_dv_a * 0.08).clamp(1.2, 2.8);
                            npc_a.set_recovery_timer(npc_a.get_recovery_timer().max(rec_s));
                            npc_a.set_free_roam_mode(true);
                        }
                    }
                    {
                        let Self {
                            traffic_vehicles, ..
                        } = self;
                        let npc_b: &mut NpcVehicle3D = &mut traffic_vehicles[npc_slot_b];
                        npc_b.set_vel(vel_b);
                        npc_b.set_yaw_rate(omega_b);
                        if impact_dv_b > 1.5 {
                            let rec_s: f32 = (1.4 + impact_dv_b * 0.08).clamp(1.2, 2.8);
                            npc_b.set_recovery_timer(npc_b.get_recovery_timer().max(rec_s));
                            npc_b.set_free_roam_mode(true);
                        }
                    }
                    any_moved = true;
                }
            }
        }
        (
            any_moved,
            player_peak_impact,
            player_peak_contact,
            player_peak_normal,
        )
    }

    /// Advances drivable vehicle chassis dynamics (`Shift` boost, `Space` drift, Ackermann reverse), dynamic rigid-body NPC traffic, 2-body OBB SAT collisions, raycast chase camera, Niagara particles, and animations.
    ///
    /// # Arguments
    ///
    /// - `f32` - Delta time in seconds.
    /// - `&InputState` - Real-time polled keyboard/pointer input.
    /// - `&ActionMap` - Action bindings for WASD/Arrows, Boost, and Drift controls.
    pub fn step_simulation(&mut self, dt: f32, input: &InputState, actions: &ActionMap) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let dt: f32 = dt.min(0.25);
        self.set_world_time_secs(self.get_world_time_secs() + dt);
        let sim_tick: u64 = self.get_sim_tick().wrapping_add(1);
        self.set_sim_tick(sim_tick);
        let kb_steer: f32 = if actions.is_active(GameAction::MoveRight, input) {
            1.0
        } else {
            0.0
        } - if actions.is_active(GameAction::MoveLeft, input) {
            1.0
        } else {
            0.0
        };
        let kb_throttle: f32 = if actions.is_active(GameAction::MoveUp, input) {
            1.0
        } else {
            0.0
        } - if actions.is_active(GameAction::MoveDown, input) {
            1.0
        } else {
            0.0
        };
        let v_stick: Point = input.get_virtual_axis();
        let steer: f32 = (kb_steer + v_stick.get_x()).clamp(-1.0, 1.0);
        let throttle: f32 = (kb_throttle - v_stick.get_y()).clamp(-1.0, 1.0);
        let boost_pressed: bool = actions.is_active(GameAction::Boost, input)
            || input.get_modifiers().get_shift()
            || input.get_virtual_boost();
        let drift_pressed: bool = actions.is_active(GameAction::Drift, input)
            || input.is_key_down(KeyCode::Space)
            || input.get_virtual_drift();
        let mut any_dynamic_moved: bool = false;
        let mut any_static_moved: bool = false;
        let ground_limits: Option<(f32, f32, f32, f32)> = self.ensure_ground_play_bounds();
        let car_opt: Option<usize> = self.vehicle_index();
        let sim_substeps: usize = ((dt / 0.02).ceil() as usize).clamp(1, 6);
        let sub_dt: f32 = dt / (sim_substeps as f32);
        let mut player_moved_any: bool = false;
        for _ in 0..sim_substeps {
            if let Some(car_idx) = car_opt
                && let Some((cur_tr, mesh_id, car_is_dynamic)) =
                    self.get_objects().get(car_idx).map(|car: &SceneObject3D| {
                        (car.get_transform(), car.get_mesh_id(), car.get_is_dynamic())
                    })
            {
                let mesh_bounds: AxisAlignedBox3D = self.local_bounds_for_mesh(mesh_id);
                let mut phys: PlayerVehiclePhysics3D = {
                    let Self { player_physics, .. } = self;
                    *player_physics
                };
                let cur_ground_elev: f32 = self.sample_ground_elevation(
                    cur_tr.get_position().get_x(),
                    cur_tr.get_position().get_z(),
                    cur_tr.get_position().get_y(),
                );
                let has_carved_river: bool = !self
                    .get_city_ecosystem()
                    .get_river_water_objects()
                    .is_empty();
                let water_pose_opt: Option<(f32, f32, f32)> = if has_carved_river {
                    sample_water_surface_at(
                        cur_tr.get_position().get_x(),
                        cur_tr.get_position().get_z(),
                        cur_tr.get_position().get_y(),
                        self.get_world_time_secs(),
                    )
                } else {
                    None
                };
                let (on_water_now, active_water_elev, water_wave_pitch, water_wave_roll): (
                    bool,
                    f32,
                    f32,
                    f32,
                ) = if let Some((water_elev, wave_pitch, wave_roll)) = water_pose_opt
                    && (water_elev + 0.06) > cur_ground_elev - 0.02
                {
                    (true, water_elev + 0.06, wave_pitch, wave_roll)
                } else {
                    (false, cur_ground_elev, 0.0, 0.0)
                };
                let was_on_water: bool = phys.get_on_water();
                let water_fold_target: f32 = if on_water_now { 1.0 } else { 0.0 };
                let water_fold_rate: f32 = 5.8 * sub_dt;
                let water_fold_next: f32 = if water_fold_target > phys.get_water_fold_t() {
                    (phys.get_water_fold_t() + water_fold_rate).min(1.0)
                } else {
                    (phys.get_water_fold_t() - water_fold_rate).max(0.0)
                };
                let support_ground_elev: f32 = if on_water_now {
                    cur_ground_elev.max(active_water_elev)
                } else {
                    cur_ground_elev
                };
                let water_drag_ratio: f32 = if on_water_now { 0.65 } else { 0.0 };
                let mut flat_tr: Transform3D = Transform3D::new(
                    Vec3::new(
                        cur_tr.get_position().get_x(),
                        support_ground_elev,
                        cur_tr.get_position().get_z(),
                    ),
                    cur_tr.get_yaw_rad(),
                    cur_tr.get_scale(),
                );
                let flat_obb: OrientedBox3D = flat_tr.to_oriented_box(mesh_bounds);
                let ground_margin: f32 = flat_obb
                    .get_half_extents()
                    .get_x()
                    .max(flat_obb.get_half_extents().get_z());
                let yaw_now: f32 = flat_tr.get_yaw_rad();
                let fwd: Vec3 = Vec3::new(-yaw_now.sin(), 0.0, -yaw_now.cos());
                let right: Vec3 = Vec3::new(yaw_now.cos(), 0.0, -yaw_now.sin());
                let mut vel: Vec3 = phys.get_vel();
                let mut v_fwd: f32 = vel.dot(fwd);
                let mut v_lat: f32 = vel.dot(right);
                let speed_now: f32 = (v_fwd * v_fwd + v_lat * v_lat).sqrt();
                let was_boosting: bool = phys.get_boost_active();
                let mut boost_charge: f32 = phys.get_boost_charge();
                let mut boost_spool: f32 = phys.get_boost_spool();
                let boost_active: bool = boost_pressed && throttle >= -0.05;
                let was_drifting: bool = phys.get_drift_active();
                let drift_active: bool = drift_pressed
                    && speed_now > VEHICLE_DRIFT_MIN_SPEED_MPS
                    && v_fwd > VEHICLE_DRIFT_MIN_FWD_MPS;
                if boost_active {
                    let spool_blend: f32 = 1.0 - (-VEHICLE_BOOST_SPOOL_UP_RATE * sub_dt).exp();
                    boost_spool += (1.0 - boost_spool) * spool_blend;
                    let gauge_blend: f32 =
                        1.0 - (-VEHICLE_BOOST_GAUGE_APPROACH_RATE * sub_dt).exp();
                    boost_charge += (VEHICLE_BOOST_SUSTAIN_CHARGE - boost_charge) * gauge_blend;
                } else {
                    boost_spool *= (-VEHICLE_BOOST_SPOOL_DOWN_RATE * sub_dt).exp();
                    if boost_spool < 0.002 {
                        boost_spool = 0.0;
                    }
                    let regen_rate: f32 = if drift_active {
                        VEHICLE_BOOST_DRIFT_REGEN_PER_SEC
                    } else {
                        VEHICLE_BOOST_REGEN_PER_SEC
                    };
                    boost_charge = (boost_charge + regen_rate * sub_dt).min(1.0);
                }
                let mut drift_duration: f32 = phys.get_drift_duration();
                let mut drift_peak_slip: f32 = phys.get_drift_peak_slip();
                let mut exit_kick_triggered: bool = false;
                if drift_active {
                    drift_duration += sub_dt;
                } else if was_drifting {
                    if drift_duration >= VEHICLE_DRIFT_EXIT_MIN_SECS
                        && drift_peak_slip >= VEHICLE_DRIFT_EXIT_MIN_SLIP_RAD
                        && v_fwd > 4.0
                    {
                        let slip_snap: f32 = v_lat.abs() * 0.45;
                        v_fwd = (v_fwd + VEHICLE_DRIFT_EXIT_KICK_MPS + slip_snap)
                            .min(VEHICLE_BOOST_TOP_SPEED_MPS);
                        exit_kick_triggered = true;
                    }
                    drift_duration = 0.0;
                    drift_peak_slip = 0.0;
                } else {
                    drift_duration = 0.0;
                    drift_peak_slip = 0.0;
                }
                let eff_throttle: f32 = if boost_active && throttle >= 0.0 {
                    throttle.max(1.0)
                } else {
                    throttle
                };
                let spool_drive: f32 = 0.40 + 0.60 * boost_spool;
                let top_fwd: f32 = if boost_active {
                    VEHICLE_NORMAL_TOP_SPEED_MPS
                        + (VEHICLE_BOOST_TOP_SPEED_MPS - VEHICLE_NORMAL_TOP_SPEED_MPS) * spool_drive
                } else {
                    VEHICLE_NORMAL_TOP_SPEED_MPS
                };
                let long_accel: f32 = if eff_throttle > 0.05 {
                    if v_fwd < -0.5 {
                        VEHICLE_BRAKE_DECEL_MPS2
                    } else if !boost_active && v_fwd > VEHICLE_NORMAL_TOP_SPEED_MPS {
                        let overspeed: f32 = v_fwd - VEHICLE_NORMAL_TOP_SPEED_MPS;
                        -(overspeed * VEHICLE_OVERSPEED_AERO_BLEED
                            + VEHICLE_AERO_DRAG * 0.35 * overspeed * overspeed)
                    } else {
                        let launch: f32 = VEHICLE_NORMAL_ACCEL_MPS2
                            + VEHICLE_LAUNCH_BONUS_MPS2
                                * (-(v_fwd.abs()) / VEHICLE_LAUNCH_TAPER_MPS).exp();
                        let mult: f32 = if boost_active {
                            1.0 + (VEHICLE_BOOST_THRUST_MULT - 1.0) * spool_drive
                        } else {
                            1.0
                        };
                        let speed_ratio: f32 = (v_fwd / top_fwd).clamp(0.0, 1.0);
                        let taper: f32 = (1.0 - speed_ratio * speed_ratio * 0.65).max(0.18);
                        eff_throttle * launch * mult * taper
                    }
                } else if eff_throttle < -0.05 {
                    if v_fwd > 0.5 {
                        -VEHICLE_BRAKE_DECEL_MPS2
                    } else {
                        let launch: f32 = VEHICLE_NORMAL_ACCEL_MPS2
                            + VEHICLE_LAUNCH_BONUS_MPS2
                                * (-(v_fwd.abs()) / VEHICLE_LAUNCH_TAPER_MPS).exp();
                        let speed_ratio: f32 =
                            ((-v_fwd) / VEHICLE_REVERSE_TOP_SPEED_MPS).clamp(0.0, 1.0);
                        let taper: f32 = (1.0 - speed_ratio * speed_ratio * 0.65).max(0.2);
                        eff_throttle * launch * taper
                    }
                } else {
                    let handbrake_drag: f32 = if drift_pressed { 4.5 } else { 0.0 };
                    let drag: f32 = (VEHICLE_ROLLING_DRAG + handbrake_drag) * v_fwd
                        + VEHICLE_AERO_DRAG * v_fwd * v_fwd.abs();
                    -drag
                };
                let (_, terrain_pitch_slope, _): (f32, f32, f32) = self
                    .sample_vehicle_terrain_pose(
                        (
                            flat_tr.get_position().get_x(),
                            flat_tr.get_position().get_z(),
                            flat_tr.get_position().get_y(),
                        ),
                        yaw_now,
                        Self::hero_wheel_layout(self.get_hero_vehicle_style()),
                        flat_tr.get_scale().get_x().max(0.5),
                    );
                let hill_hold: bool =
                    eff_throttle.abs() <= 0.05 && v_fwd.abs() < 0.25 && v_lat.abs() < 0.25;
                let slope_gravity_accel: f32 = if on_water_now || hill_hold {
                    0.0
                } else {
                    -9.81 * 0.42 * terrain_pitch_slope.sin()
                };
                v_fwd += (long_accel + slope_gravity_accel) * sub_dt;
                if water_drag_ratio > 0.01 {
                    let hydro_cruise_cap: f32 = if boost_active { 34.0 } else { 24.0 };
                    let water_cap: f32 = hydro_cruise_cap.max(VEHICLE_WATER_TOP_SPEED_MPS);
                    if v_fwd.abs() > water_cap {
                        v_fwd *=
                            (-VEHICLE_WATER_DRAG_RATE * 1.15 * water_drag_ratio * sub_dt).exp();
                    } else {
                        v_fwd *=
                            (-VEHICLE_WATER_DRAG_RATE * 0.16 * water_drag_ratio * sub_dt).exp();
                    }
                }
                if eff_throttle.abs() <= 0.05 && v_fwd.abs() < 0.08 && v_lat.abs() < 0.08 {
                    v_fwd = 0.0;
                    v_lat = 0.0;
                } else {
                    v_fwd =
                        v_fwd.clamp(-VEHICLE_REVERSE_TOP_SPEED_MPS, VEHICLE_BOOST_TOP_SPEED_MPS);
                }
                let prev_gear: u8 = phys.get_active_gear().clamp(1, 6);
                let fwd_abs: f32 = v_fwd.abs();
                let mut next_gear: u8 = 1;
                for (g_idx, &thresh) in VEHICLE_GEAR_THRESHOLDS_MPS.iter().enumerate() {
                    if fwd_abs >= thresh {
                        next_gear = (g_idx + 1) as u8;
                    }
                }
                let gear_floor: f32 = VEHICLE_GEAR_THRESHOLDS_MPS[(next_gear - 1) as usize];
                let gear_ceil: f32 = if (next_gear as usize) < VEHICLE_GEAR_THRESHOLDS_MPS.len() {
                    VEHICLE_GEAR_THRESHOLDS_MPS[next_gear as usize]
                } else {
                    VEHICLE_BOOST_TOP_SPEED_MPS
                };
                let gear_span: f32 = (gear_ceil - gear_floor).max(4.0);
                let engine_rpm_norm: f32 = (0.16
                    + 0.84 * ((fwd_abs - gear_floor) / gear_span).clamp(0.0, 1.0)
                    + if boost_active {
                        0.12 * boost_spool
                    } else {
                        0.0
                    })
                .clamp(0.14, 1.0);
                let mut backfire_timer: f32 = (phys.get_backfire_timer() - sub_dt).max(0.0);
                let upshift_pop: bool =
                    next_gear > prev_gear && eff_throttle > 0.45 && fwd_abs > 10.0;
                let lift_off_pop: bool =
                    phys.get_prev_throttle() > 0.45 && eff_throttle <= 0.08 && fwd_abs > 13.0;
                let boost_release_pop: bool = was_boosting && !boost_active && fwd_abs > 16.0;
                let any_throttle_pop: bool = upshift_pop || lift_off_pop;
                if any_throttle_pop || boost_release_pop {
                    backfire_timer = VEHICLE_BACKFIRE_DURATION_SECS;
                }
                let slip_before: f32 = v_lat.atan2(v_fwd.abs().max(1.0));
                let lat_grip: f32 = if on_water_now {
                    3.6
                } else if drift_active {
                    let extra_scrub: f32 = ((slip_before.abs() - 0.66).max(0.0)) * 5.2;
                    VEHICLE_DRIFT_LAT_GRIP + extra_scrub
                } else {
                    VEHICLE_NORMAL_LAT_GRIP
                };
                v_lat *= (-lat_grip * sub_dt).exp();
                let mut yaw_rate: f32 = phys.get_yaw_rate();
                let active_speed: f32 = (v_fwd * v_fwd + v_lat * v_lat).sqrt();
                let signed_steer_dir: f32 = if v_fwd.abs() <= 0.05 {
                    0.0
                } else {
                    (v_fwd / 1.0).clamp(-1.0, 1.0)
                };
                let speed_auth: f32 = (active_speed / 1.5).clamp(0.0, 1.0);
                let high_speed_calm: f32 = if drift_active {
                    1.0
                } else {
                    (1.0 - ((active_speed - 28.0).max(0.0) / 60.0)).clamp(0.72, 1.0)
                };
                let steer_authority: f32 = speed_auth * high_speed_calm;
                let yaw_gain: f32 = if drift_active {
                    VEHICLE_DRIFT_YAW_GAIN
                } else {
                    VEHICLE_NORMAL_YAW_GAIN
                };
                let target_yaw_rate: f32 = if steer.abs() > 0.05 {
                    -steer * signed_steer_dir * yaw_gain * steer_authority
                } else {
                    0.0
                };
                let yaw_resp: f32 = if drift_active { 12.0 } else { 32.0 };
                let yaw_blend: f32 = 1.0 - (-yaw_resp * sub_dt).exp();
                yaw_rate += (target_yaw_rate - yaw_rate) * yaw_blend;
                if drift_active {
                    let slip_excess: f32 = (slip_before.abs() - 0.56).max(0.0);
                    if slip_excess > 0.0 {
                        let align_torque: f32 = -slip_before.signum() * slip_excess * 5.8;
                        yaw_rate += align_torque * sub_dt;
                    }
                    if steer.abs() > 0.05 && slip_before.abs() < 0.28 {
                        let kick_dir: f32 = -steer.signum();
                        v_lat += -kick_dir * 6.5 * sub_dt;
                    }
                }
                if steer.abs() <= 0.05 && yaw_rate.abs() < 0.01 && active_speed < 0.1 {
                    yaw_rate = 0.0;
                }
                yaw_rate = yaw_rate.clamp(-VEHICLE_MAX_YAW_RATE_RAD_S, VEHICLE_MAX_YAW_RATE_RAD_S);
                vel = fwd.scale(v_fwd).add(right.scale(v_lat));
                let (ccd_moved, wall_impact, wall_contact, wall_normal): (bool, f32, Vec3, Vec3) =
                    self.step_rigid_vehicle_static_ccd(
                        &mut flat_tr,
                        &mut vel,
                        &mut yaw_rate,
                        (
                            1.0 / VEHICLE_PLAYER_MASS_KG,
                            1.0 / VEHICLE_PLAYER_INERTIA_YAW,
                        ),
                        (car_idx, mesh_bounds),
                        VehicleCcdStepCtx3D {
                            sub_dt,
                            ground_limits,
                            ground_margin,
                        },
                    );
                let final_yaw: f32 = flat_tr.get_yaw_rad();
                let final_fwd: Vec3 = Vec3::new(-final_yaw.sin(), 0.0, -final_yaw.cos());
                let final_right: Vec3 = Vec3::new(final_yaw.cos(), 0.0, -final_yaw.sin());
                let post_vfwd: f32 = vel.dot(final_fwd);
                let post_vlat: f32 = vel.dot(final_right);
                let post_slip: f32 = if post_vfwd.abs() + post_vlat.abs() > 1.0 {
                    post_vlat.atan2(post_vfwd.abs().max(1.0))
                } else {
                    0.0
                };
                if drift_active {
                    drift_peak_slip = drift_peak_slip.max(post_slip.abs());
                }
                let mut cam_shake: f32 = phys.get_camera_shake() * (-7.5 * sub_dt).exp();
                if cam_shake < 0.004 {
                    cam_shake = 0.0;
                }
                let mut body_pitch: f32 = phys.get_body_pitch_rad();
                if wall_impact > 2.8 {
                    let imp_norm: f32 = ((wall_impact - 2.0) / 26.0).clamp(0.0, 1.0);
                    cam_shake = cam_shake.max(imp_norm * 0.65);
                    if wall_normal.dot(final_fwd) < -0.35 {
                        body_pitch = (body_pitch - imp_norm * 0.055).clamp(-0.08, 0.06);
                    }
                    self.emit_collision_sparks(wall_contact, wall_normal, imp_norm);
                }
                let target_roll: f32 = if post_vlat.abs() > 0.20 || yaw_rate.abs() > 0.05 {
                    (-post_vlat * 0.0125 - yaw_rate * post_vfwd * 0.0018).clamp(-0.095, 0.095)
                } else {
                    0.0
                };
                let target_pitch: f32 = if on_water_now {
                    let plane_ratio: f32 = (post_vfwd / 24.0).clamp(-0.35, 1.0);
                    plane_ratio * 0.045
                        + if boost_active {
                            0.025 * boost_spool
                        } else {
                            0.0
                        }
                } else if boost_active {
                    (0.020 + 0.022 * boost_spool + (long_accel * 0.0008).clamp(0.0, 0.014))
                        .clamp(-0.04, 0.05)
                } else {
                    (long_accel * 0.00145).clamp(-0.042, 0.036)
                };
                let susp_blend: f32 = 1.0 - (-10.0 * sub_dt).exp();
                let mut body_roll: f32 = phys.get_body_roll_rad()
                    + (target_roll - phys.get_body_roll_rad()) * susp_blend;
                body_pitch += (target_pitch - body_pitch) * susp_blend;
                if body_roll.abs() < 0.0005 && target_roll == 0.0 {
                    body_roll = 0.0;
                }
                if body_pitch.abs() < 0.0005 && target_pitch == 0.0 {
                    body_pitch = 0.0;
                }
                let target_fov_boost: f32 = if boost_active {
                    CAMERA_BOOST_FOV_MAX_DEG * (0.45 + 0.55 * boost_spool)
                } else if exit_kick_triggered {
                    CAMERA_BOOST_FOV_MAX_DEG * 0.6
                } else if drift_active && post_slip.abs() > 0.18 {
                    3.2
                } else {
                    0.0
                };
                let fov_blend: f32 = 1.0 - (-5.5 * sub_dt).exp();
                let mut cam_fov_boost: f32 = phys.get_camera_fov_boost()
                    + (target_fov_boost - phys.get_camera_fov_boost()) * fov_blend;
                if cam_fov_boost < 0.02 && target_fov_boost == 0.0 {
                    cam_fov_boost = 0.0;
                }
                let wheel_rad_world: f32 = Self::hero_wheel_layout(self.get_hero_vehicle_style())
                    .get_wheel_radius_m()
                    * flat_tr.get_scale().get_x().max(0.5);
                let hydro_impeller_boost: f32 = if on_water_now {
                    let thrust_spin: f32 = eff_throttle.abs() * 14.0 + steer.abs() * 4.5 + 3.2;
                    thrust_spin * sub_dt
                } else {
                    0.0
                };
                let mut wheel_spin_rad: f32 = phys.get_wheel_spin_rad()
                    - (post_vfwd / wheel_rad_world.max(0.1)) * sub_dt
                    - hydro_impeller_boost;
                if wheel_spin_rad.abs() > 10_000.0 * PI {
                    wheel_spin_rad = wheel_spin_rad.rem_euclid(2.0 * PI);
                }
                let drift_counter_steer: f32 = if drift_active {
                    (post_slip * 0.35).clamp(-0.22, 0.22)
                } else {
                    0.0
                };
                let target_front_steer: f32 = (-steer * VEHICLE_MAX_FRONT_STEER_RAD
                    + drift_counter_steer)
                    .clamp(-VEHICLE_MAX_FRONT_STEER_RAD, VEHICLE_MAX_FRONT_STEER_RAD);
                let steer_blend: f32 = 1.0 - (-VEHICLE_FRONT_STEER_RESP_RATE * sub_dt).exp();
                let mut front_steer_rad: f32 = phys.get_front_steer_rad()
                    + (target_front_steer - phys.get_front_steer_rad()) * steer_blend;
                if front_steer_rad.abs() < 0.0005 && target_front_steer == 0.0 {
                    front_steer_rad = 0.0;
                }
                phys.set_vel(vel);
                phys.set_yaw_rate(yaw_rate);
                phys.set_body_roll_rad(body_roll);
                phys.set_body_pitch_rad(body_pitch);
                phys.set_boost_active(boost_active);
                phys.set_boost_charge(boost_charge);
                phys.set_boost_spool(boost_spool);
                phys.set_engine_rpm_norm(engine_rpm_norm);
                phys.set_active_gear(next_gear);
                phys.set_prev_throttle(eff_throttle);
                phys.set_backfire_timer(backfire_timer);
                phys.set_drift_active(drift_active);
                phys.set_drift_slip_angle(post_slip);
                phys.set_drift_duration(drift_duration);
                phys.set_drift_peak_slip(drift_peak_slip);
                phys.set_camera_fov_boost(cam_fov_boost);
                phys.set_camera_shake(cam_shake);
                phys.set_wheel_spin_rad(wheel_spin_rad);
                phys.set_front_steer_rad(front_steer_rad);
                phys.set_water_fold_t(water_fold_next);
                phys.set_on_water(on_water_now);
                {
                    let Self { player_physics, .. } = self;
                    *player_physics = phys;
                }
                let hero_layout_pose: VehicleWheelLayout3D =
                    Self::hero_wheel_layout(self.get_hero_vehicle_style());
                let (raw_ground_elev, raw_terrain_pitch, raw_terrain_roll): (f32, f32, f32) = self
                    .sample_vehicle_terrain_pose(
                        (
                            flat_tr.get_position().get_x(),
                            flat_tr.get_position().get_z(),
                            support_ground_elev,
                        ),
                        final_yaw,
                        hero_layout_pose,
                        flat_tr.get_scale().get_x().max(0.5),
                    );
                let post_water_opt: Option<(f32, f32, f32)> = if has_carved_river {
                    sample_water_surface_at(
                        flat_tr.get_position().get_x(),
                        flat_tr.get_position().get_z(),
                        support_ground_elev,
                        self.get_world_time_secs(),
                    )
                } else {
                    None
                };
                let (final_ground_elev, terrain_pitch, terrain_roll): (f32, f32, f32) = if let Some(
                    (post_water_elev, post_wave_pitch, post_wave_roll),
                ) =
                    post_water_opt
                    && (post_water_elev + 0.06) > raw_ground_elev - 0.02
                {
                    let buoyant_elev: f32 = raw_ground_elev.max(post_water_elev + 0.06);
                    let local_wave_pitch: f32 =
                        post_wave_pitch * final_yaw.cos() + post_wave_roll * final_yaw.sin();
                    let local_wave_roll: f32 =
                        post_wave_roll * final_yaw.cos() - post_wave_pitch * final_yaw.sin();
                    let fold_weight: f32 = water_fold_next.clamp(0.0, 1.0);
                    (
                        buoyant_elev,
                        raw_terrain_pitch * (1.0 - fold_weight)
                            + (local_wave_pitch + water_wave_pitch * 0.25) * fold_weight,
                        raw_terrain_roll * (1.0 - fold_weight)
                            + (local_wave_roll + water_wave_roll * 0.25) * fold_weight,
                    )
                } else {
                    (raw_ground_elev, raw_terrain_pitch, raw_terrain_roll)
                };
                if !was_on_water && on_water_now {
                    self.emit_river_water_splash(
                        Vec3::new(
                            flat_tr.get_position().get_x(),
                            final_ground_elev,
                            flat_tr.get_position().get_z(),
                        ),
                        final_fwd,
                        final_right,
                        vel.length().max(9.5),
                        RIVER_WATER_SURFACE_ELEV,
                    );
                }
                flat_tr.set_position(Vec3::new(
                    flat_tr.get_position().get_x(),
                    final_ground_elev,
                    flat_tr.get_position().get_z(),
                ));
                let lift_elev: f32 = (body_roll.abs() * 0.55 + body_pitch.abs() * 0.95).min(0.06);
                let total_pitch: f32 = (body_pitch + terrain_pitch).clamp(-0.56, 0.56);
                let total_roll: f32 = (body_roll + terrain_roll).clamp(-0.50, 0.50);
                let mut visual_tr: Transform3D = Transform3D {
                    position: Vec3::new(
                        flat_tr.get_position().get_x(),
                        final_ground_elev + lift_elev,
                        flat_tr.get_position().get_z(),
                    ),
                    rotation: Quat::from_euler_yxz(final_yaw, total_pitch, total_roll),
                    scale: flat_tr.get_scale(),
                };
                if (total_roll != 0.0 || total_pitch != 0.0)
                    && self
                        .mesh_oriented_box_static_collision(
                            visual_tr.to_oriented_box(mesh_bounds),
                            Some(car_idx),
                        )
                        .is_some()
                {
                    visual_tr = flat_tr;
                }
                let tr_changed: bool = ccd_moved || visual_tr != cur_tr;
                if tr_changed {
                    let world_b: AxisAlignedBox3D = visual_tr.transform_bounds(mesh_bounds);
                    if let Some(car_mut) = self.get_mut_objects().get_mut(car_idx) {
                        car_mut.set_transform(visual_tr);
                        car_mut.set_world_bounds(world_b);
                    }
                    player_moved_any = true;
                    if car_is_dynamic {
                        any_dynamic_moved = true;
                    } else {
                        any_static_moved = true;
                    }
                }
            }
            let traffic_count: usize = self.traffic_vehicle_count();
            for slot_idx in 0..traffic_count {
                let mut npc: NpcVehicle3D = {
                    let Self {
                        traffic_vehicles, ..
                    } = self;
                    traffic_vehicles[slot_idx]
                };
                let npc_idx: usize = npc.get_object_index();
                let Some((cur_tr, mesh_id, is_dynamic)) =
                    self.get_objects().get(npc_idx).map(|obj: &SceneObject3D| {
                        (obj.get_transform(), obj.get_mesh_id(), obj.get_is_dynamic())
                    })
                else {
                    continue;
                };
                let local_bounds: AxisAlignedBox3D = self.local_bounds_for_mesh(mesh_id);
                let npc_cur_ground_elev: f32 = self.sample_ground_elevation(
                    cur_tr.get_position().get_x(),
                    cur_tr.get_position().get_z(),
                    cur_tr.get_position().get_y(),
                );
                let mut tr: Transform3D = Transform3D::new(
                    Vec3::new(
                        cur_tr.get_position().get_x(),
                        npc_cur_ground_elev,
                        cur_tr.get_position().get_z(),
                    ),
                    cur_tr.get_yaw_rad(),
                    cur_tr.get_scale(),
                );
                let obb_npc: OrientedBox3D = tr.to_oriented_box(local_bounds);
                let margin: f32 = obb_npc
                    .get_half_extents()
                    .get_x()
                    .max(obb_npc.get_half_extents().get_z());
                let pos: Vec3 = tr.get_position();
                let yaw: f32 = tr.get_yaw_rad();
                let fwd: Vec3 = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
                let right: Vec3 = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
                let mut vel: Vec3 = npc.get_vel();
                let mut yaw_rate: f32 = npc.get_yaw_rate();
                let mut recovery: f32 = npc.get_recovery_timer();
                let mut stuck_timer: f32 = npc.get_stuck_timer();
                let mut unstick_timer: f32 = npc.get_unstick_timer();
                let mut unstick_steer: f32 = npc.get_unstick_steer();
                let mut escape_heading: f32 = npc.get_escape_heading();
                let mut escape_timer: f32 = npc.get_escape_timer();
                let mut lane_avoid: f32 = npc.get_lane_avoid_offset();
                let mut waiting_stationary_player: bool = false;
                if recovery > 0.0 {
                    recovery = (recovery - sub_dt).max(0.0);
                    let mut v_fwd: f32 = vel.dot(fwd);
                    let mut v_lat: f32 = vel.dot(right);
                    v_fwd *= (-1.15 * sub_dt).exp();
                    v_lat *= (-2.85 * sub_dt).exp();
                    vel = fwd.scale(v_fwd).add(right.scale(v_lat));
                    yaw_rate *= (-2.3 * sub_dt).exp();
                    stuck_timer = 0.0;
                    if recovery <= 0.0 && yaw_rate.abs() < 0.8 {
                        let (route_id, wp_idx, wp_pos): (u8, usize, Vec3) =
                            NpcVehicle3D::nearest_open_waypoint(pos);
                        npc.set_route_id(route_id);
                        npc.set_waypoint_idx(wp_idx);
                        npc.set_nav_target(wp_pos);
                    }
                } else if unstick_timer > 0.0 {
                    unstick_timer = (unstick_timer - sub_dt).max(0.0);
                    let rear_clear: bool = self.npc_probe_heading_clear(
                        (npc_idx, pos, tr.get_scale(), local_bounds),
                        Self::wrap_angle_rad(yaw + PI),
                        2.3,
                        (ground_limits, margin),
                    );
                    if !rear_clear && unstick_timer < NPC_UNSTICK_REVERSE_SECS - 0.25 {
                        unstick_timer = 0.0;
                    }
                    let mut v_fwd: f32 = vel.dot(fwd);
                    let mut v_lat: f32 = vel.dot(right);
                    let target_rev: f32 = if rear_clear {
                        NPC_UNSTICK_REVERSE_SPEED_MPS
                    } else {
                        -1.5
                    };
                    let speed_diff: f32 = target_rev - v_fwd;
                    v_fwd += speed_diff.clamp(-24.0 * sub_dt, 24.0 * sub_dt);
                    v_lat *= (-8.5 * sub_dt).exp();
                    let target_omega: f32 = unstick_steer * NPC_UNSTICK_YAW_RATE_RAD_S;
                    let omega_blend: f32 = 1.0 - (-14.0 * sub_dt).exp();
                    yaw_rate += (target_omega - yaw_rate) * omega_blend;
                    vel = fwd.scale(v_fwd).add(right.scale(v_lat));
                    stuck_timer = 0.0;
                    if unstick_timer <= 0.0 {
                        let last_wn: Vec3 = Vec3::new(
                            npc.get_last_wall_normal_x(),
                            0.0,
                            npc.get_last_wall_normal_z(),
                        );
                        escape_heading = self.npc_scan_escape_heading(
                            (npc_idx, pos, tr.get_scale(), local_bounds),
                            yaw,
                            last_wn,
                            (ground_limits, margin),
                        );
                        escape_timer = NPC_ESCAPE_HOLD_SECS;
                        let (_, cur_road_u): (f32, f32) =
                            Self::loop_lateral_offset(pos.get_x(), pos.get_z());
                        if cur_road_u.abs() > CITY_LOOP_SIDEWALK_HALF_WIDTH + 1.0 {
                            npc.set_free_roam_mode(true);
                        }
                        if npc.get_free_roam_mode() {
                            let (route_id, wp_idx, wp_pos): (u8, usize, Vec3) =
                                NpcVehicle3D::nearest_open_waypoint(pos.add(Vec3::new(
                                    -escape_heading.sin() * 14.0,
                                    0.0,
                                    -escape_heading.cos() * 14.0,
                                )));
                            npc.set_route_id(route_id);
                            npc.set_waypoint_idx(wp_idx);
                            npc.set_nav_target(wp_pos);
                        }
                    }
                } else {
                    let mut v_fwd: f32 = vel.dot(fwd);
                    let mut v_lat: f32 = vel.dot(right);
                    let target_pt: Vec3 = if npc.get_free_roam_mode() {
                        let cur_tgt: Vec3 = npc.get_nav_target();
                        let to_t: Vec3 = Vec3::new(
                            cur_tgt.get_x() - pos.get_x(),
                            0.0,
                            cur_tgt.get_z() - pos.get_z(),
                        );
                        if to_t.length_sq() < 49.0 {
                            let wps: &[(f32, f32)] =
                                NpcVehicle3D::route_waypoints(npc.get_route_id());
                            let next_wp: usize = (npc.get_waypoint_idx() + 1) % wps.len();
                            let next_pt: Vec3 = Vec3::new(wps[next_wp].0, 0.0, wps[next_wp].1);
                            npc.set_waypoint_idx(next_wp);
                            npc.set_nav_target(next_pt);
                            next_pt
                        } else {
                            cur_tgt
                        }
                    } else {
                        let cur_s: f32 = npc.get_loop_arc_s();
                        let lane_u: f32 = (npc.get_loop_lane_u() + lane_avoid).clamp(-8.6, 8.6);
                        let dir: f32 = npc.get_loop_dir();
                        let (_, base_yaw_at_s): (Vec3, f32) = Self::loop_pose_at(cur_s, lane_u);
                        let tan_yaw: f32 = if dir >= 0.0 {
                            base_yaw_at_s
                        } else {
                            base_yaw_at_s + PI
                        };
                        let tan_dir: Vec3 = Vec3::new(-tan_yaw.sin(), 0.0, -tan_yaw.cos());
                        let prog: f32 = vel.dot(tan_dir).max(0.0) * sub_dt;
                        let next_s: f32 = (cur_s + dir * prog).rem_euclid(CITY_LOOP_TOTAL_LENGTH);
                        npc.set_loop_arc_s(next_s);
                        let look_s: f32 = (next_s + dir * 11.0).rem_euclid(CITY_LOOP_TOTAL_LENGTH);
                        let (look_pt, _): (Vec3, f32) = Self::loop_pose_at(look_s, lane_u);
                        npc.set_nav_target(look_pt);
                        look_pt
                    };
                    let desired_yaw: f32 = if escape_timer > 0.0 {
                        escape_timer = (escape_timer - sub_dt).max(0.0);
                        escape_heading
                    } else {
                        let to_target: Vec3 = Vec3::new(
                            target_pt.get_x() - pos.get_x(),
                            0.0,
                            target_pt.get_z() - pos.get_z(),
                        );
                        if to_target.length_sq() > 1.0e-4 {
                            (-to_target.get_x()).atan2(-to_target.get_z())
                        } else {
                            yaw
                        }
                    };
                    let mut yaw_err: f32 = Self::wrap_angle_rad(desired_yaw - yaw);
                    let (feeler_override, feeler_slow, left_open, right_open): (
                        Option<f32>,
                        f32,
                        bool,
                        bool,
                    ) = self.npc_evaluate_5ray_feelers(
                        (npc_idx, pos, tr.get_scale(), local_bounds),
                        yaw,
                        yaw_err,
                        (ground_limits, margin),
                    );
                    if let Some(avoid_ang) = feeler_override {
                        yaw_err = avoid_ang;
                    }
                    let (player_gap, traffic_steer, traffic_slow): (Option<f32>, f32, f32) = self
                        .npc_sense_traffic(
                            npc_idx,
                            pos,
                            fwd,
                            right,
                            v_fwd,
                            (left_open, right_open),
                        );
                    if traffic_steer.abs() > 0.01 {
                        yaw_err = (yaw_err * 0.35 + traffic_steer).clamp(-1.35, 1.35);
                        let lane_shift_delta: f32 = -traffic_steer * 2.4 * sub_dt;
                        lane_avoid = (lane_avoid + lane_shift_delta).clamp(-3.4, 3.4);
                    } else {
                        lane_avoid *= (-1.8 * sub_dt).exp();
                        if lane_avoid.abs() < 0.02 {
                            lane_avoid = 0.0;
                        }
                    }
                    let mut target_speed: f32 =
                        npc.get_cruise_speed() * feeler_slow.min(traffic_slow);
                    if let Some(gap_m) = player_gap {
                        if gap_m < 9.5 {
                            target_speed = 0.0;
                            waiting_stationary_player = true;
                        } else if gap_m < 14.5 {
                            target_speed *= ((gap_m - 9.5) / 5.0).clamp(0.0, 1.0);
                            waiting_stationary_player = true;
                        }
                    }
                    let speed_diff: f32 = target_speed - v_fwd;
                    let accel_rate: f32 = if speed_diff < 0.0 { 36.0 } else { 18.0 };
                    v_fwd += speed_diff.clamp(-accel_rate * sub_dt, accel_rate * sub_dt);
                    if target_speed <= 0.05 && v_fwd.abs() < 0.15 {
                        v_fwd = 0.0;
                    }
                    v_lat *= (-8.5 * sub_dt).exp();
                    let target_omega: f32 = (yaw_err * 3.8).clamp(-2.8, 2.8);
                    let omega_blend: f32 = 1.0 - (-12.0 * sub_dt).exp();
                    yaw_rate += (target_omega - yaw_rate) * omega_blend;
                    if waiting_stationary_player && v_fwd.abs() < 0.1 {
                        yaw_rate *= (-8.0 * sub_dt).exp();
                    }
                    vel = fwd.scale(v_fwd).add(right.scale(v_lat));
                }
                let (npc_moved, npc_wall_imp, npc_wall_cp, npc_wall_n): (bool, f32, Vec3, Vec3) =
                    self.step_rigid_vehicle_static_ccd(
                        &mut tr,
                        &mut vel,
                        &mut yaw_rate,
                        (
                            1.0 / npc.get_mass().max(100.0),
                            1.0 / VEHICLE_NPC_INERTIA_YAW,
                        ),
                        (npc_idx, local_bounds),
                        VehicleCcdStepCtx3D {
                            sub_dt,
                            ground_limits,
                            ground_margin: margin,
                        },
                    );
                if npc_wall_imp > 3.5 {
                    let spark_int: f32 = ((npc_wall_imp - 2.5) / 22.0).clamp(0.15, 0.9);
                    self.emit_collision_sparks(npc_wall_cp, npc_wall_n, spark_int);
                }
                let post_speed_mps: f32 =
                    (vel.get_x() * vel.get_x() + vel.get_z() * vel.get_z()).sqrt();
                let hit_wall_forward: bool =
                    npc_wall_imp > 0.40 && npc_wall_n.dot(fwd) < -0.25 && recovery <= 0.0;
                if hit_wall_forward {
                    npc.set_last_wall_normal_x(npc_wall_n.get_x());
                    npc.set_last_wall_normal_z(npc_wall_n.get_z());
                }
                if !waiting_stationary_player && recovery <= 0.0 && unstick_timer <= 0.0 {
                    if post_speed_mps < NPC_STUCK_SPEED_MPS {
                        stuck_timer += sub_dt;
                    } else if post_speed_mps > NPC_STUCK_SPEED_MPS + 0.6 {
                        stuck_timer = (stuck_timer - sub_dt * 2.0).max(0.0);
                    }
                    if stuck_timer >= NPC_STUCK_TRIGGER_SECS || hit_wall_forward {
                        let ref_wn: Vec3 = if hit_wall_forward {
                            npc_wall_n
                        } else {
                            Vec3::new(
                                npc.get_last_wall_normal_x(),
                                0.0,
                                npc.get_last_wall_normal_z(),
                            )
                        };
                        let wn_right: f32 = ref_wn.dot(right);
                        let chosen_steer: f32 = if wn_right > 0.12 {
                            -1.0
                        } else if wn_right < -0.12 {
                            1.0
                        } else {
                            let rear_geo: (usize, Vec3, Vec3, AxisAlignedBox3D) =
                                (npc_idx, tr.get_position(), tr.get_scale(), local_bounds);
                            let rear_left_ok: bool = self.npc_probe_heading_clear(
                                rear_geo,
                                Self::wrap_angle_rad(tr.get_yaw_rad() + PI - 0.45),
                                3.8,
                                (ground_limits, margin),
                            );
                            let rear_right_ok: bool = self.npc_probe_heading_clear(
                                rear_geo,
                                Self::wrap_angle_rad(tr.get_yaw_rad() + PI + 0.45),
                                3.8,
                                (ground_limits, margin),
                            );
                            if rear_right_ok && !rear_left_ok {
                                1.0
                            } else if rear_left_ok && !rear_right_ok {
                                -1.0
                            } else if (npc_idx & 1) == 0 {
                                1.0
                            } else {
                                -1.0
                            }
                        };
                        unstick_steer = chosen_steer;
                        unstick_timer = NPC_UNSTICK_REVERSE_SECS;
                        stuck_timer = 0.0;
                        escape_timer = 0.0;
                    }
                } else if waiting_stationary_player {
                    stuck_timer = 0.0;
                }
                let npc_yaw_post: f32 = tr.get_yaw_rad();
                let npc_fwd_post: Vec3 = Vec3::new(-npc_yaw_post.sin(), 0.0, -npc_yaw_post.cos());
                let npc_vfwd_post: f32 = vel.dot(npc_fwd_post);
                let npc_scale_val: f32 = tr.get_scale().get_x().max(0.5);
                let npc_layout: VehicleWheelLayout3D = npc_wheel_layout(npc.get_vehicle_kind());
                let npc_wheel_r: f32 = npc_layout.get_wheel_radius_m() * npc_scale_val;
                let mut npc_wheel_spin: f32 =
                    npc.get_wheel_spin_rad() - (npc_vfwd_post / npc_wheel_r.max(0.1)) * sub_dt;
                if npc_wheel_spin.abs() > 10_000.0 * PI {
                    npc_wheel_spin = npc_wheel_spin.rem_euclid(2.0 * PI);
                }
                let npc_steer_dir: f32 = if npc_vfwd_post < -0.35 { -1.0 } else { 1.0 };
                let npc_target_steer: f32 = (yaw_rate * 0.26 * npc_steer_dir)
                    .clamp(-VEHICLE_MAX_FRONT_STEER_RAD, VEHICLE_MAX_FRONT_STEER_RAD);
                let npc_steer_blend: f32 = 1.0 - (-12.0 * sub_dt).exp();
                let npc_front_steer: f32 = npc.get_front_steer_rad()
                    + (npc_target_steer - npc.get_front_steer_rad()) * npc_steer_blend;
                npc.set_vel(vel);
                npc.set_yaw_rate(yaw_rate);
                npc.set_recovery_timer(recovery);
                npc.set_stuck_timer(stuck_timer);
                npc.set_unstick_timer(unstick_timer);
                npc.set_unstick_steer(unstick_steer);
                npc.set_escape_heading(escape_heading);
                npc.set_escape_timer(escape_timer);
                npc.set_lane_avoid_offset(lane_avoid);
                npc.set_wheel_spin_rad(npc_wheel_spin);
                npc.set_front_steer_rad(npc_front_steer);
                let npc_wheels: [Option<usize>; 4] = npc.get_wheel_object_indices();
                {
                    let Self {
                        traffic_vehicles, ..
                    } = self;
                    traffic_vehicles[slot_idx] = npc;
                }
                let (npc_ground_elev, npc_terrain_pitch, npc_terrain_roll): (f32, f32, f32) = self
                    .sample_vehicle_terrain_pose(
                        (
                            tr.get_position().get_x(),
                            tr.get_position().get_z(),
                            npc_cur_ground_elev,
                        ),
                        npc_yaw_post,
                        npc_layout,
                        npc_scale_val,
                    );
                tr.set_position(Vec3::new(
                    tr.get_position().get_x(),
                    npc_ground_elev,
                    tr.get_position().get_z(),
                ));
                if npc_terrain_pitch.abs() > 1.0e-4 || npc_terrain_roll.abs() > 1.0e-4 {
                    tr.set_rotation(Quat::from_euler_yxz(
                        npc_yaw_post,
                        npc_terrain_pitch,
                        npc_terrain_roll,
                    ));
                }
                if npc_moved || (npc_ground_elev - cur_tr.get_position().get_y()).abs() > 1.0e-4 {
                    let world_b: AxisAlignedBox3D = tr.transform_bounds(local_bounds);
                    if let Some(obj) = self.get_mut_objects().get_mut(npc_idx) {
                        obj.set_transform(tr);
                        obj.set_world_bounds(world_b);
                    }
                    if is_dynamic {
                        any_dynamic_moved = true;
                    } else {
                        any_static_moved = true;
                    }
                }
                if self.sync_vehicle_wheel_transforms(
                    npc_wheels,
                    (tr.get_position(), npc_yaw_post, npc_scale_val),
                    npc_layout,
                    (npc_wheel_spin, npc_front_steer, 0.0),
                    false,
                ) && (npc_moved || npc_vfwd_post.abs() > 0.05 || yaw_rate.abs() > 0.02)
                {
                    any_dynamic_moved = true;
                }
            }
            let (dyn_moved, dyn_imp, _dyn_cp, _dyn_n): (bool, f32, Vec3, Vec3) =
                self.resolve_dynamic_vehicle_collisions(ground_limits);
            if dyn_moved {
                any_dynamic_moved = true;
                player_moved_any = true;
            }
            if dyn_imp > 2.5 {
                let imp_norm: f32 = ((dyn_imp - 2.0) / 24.0).clamp(0.0, 1.0);
                let Self { player_physics, .. } = self;
                let next_shake: f32 = player_physics.get_camera_shake().max(imp_norm * 0.70);
                player_physics.set_camera_shake(next_shake);
            }
        }
        if let Some(car_idx) = car_opt
            && let Some((car_tr, mesh_id)) = self
                .get_objects()
                .get(car_idx)
                .map(|car: &SceneObject3D| (car.get_transform(), car.get_mesh_id()))
        {
            let car_bounds: AxisAlignedBox3D = self.local_bounds_for_mesh(mesh_id);
            let mut safe_tr: Transform3D = car_tr;
            let car_obb: OrientedBox3D = safe_tr.to_oriented_box(car_bounds);
            let car_margin: f32 = car_obb
                .get_half_extents()
                .get_x()
                .max(car_obb.get_half_extents().get_z());
            if self.depenetrate_vehicle_horizontally(
                &mut safe_tr,
                car_bounds,
                car_idx,
                ground_limits,
                car_margin,
            ) {
                let wb: AxisAlignedBox3D = safe_tr.transform_bounds(car_bounds);
                if let Some(car_mut) = self.get_mut_objects().get_mut(car_idx) {
                    car_mut.set_transform(safe_tr);
                    car_mut.set_world_bounds(wb);
                }
                player_moved_any = true;
                any_dynamic_moved = true;
            }
            let final_car_tr: Transform3D = self.get_objects()[car_idx].get_transform();
            let car_pos: Vec3 = final_car_tr.get_position();
            let yaw: f32 = final_car_tr.get_yaw_rad();
            let car_fwd: Vec3 = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            let car_right: Vec3 = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
            let phys: PlayerVehiclePhysics3D = {
                let Self { player_physics, .. } = self;
                *player_physics
            };
            let tod_tail_scale: f32 = match self.time_of_day_preset() {
                TimeOfDayPreset3D::BrightNoon => 0.45,
                TimeOfDayPreset3D::MorningSunrise => 0.80,
                TimeOfDayPreset3D::GoldenSunset => 1.05,
                TimeOfDayPreset3D::NeonMidnight => 1.65,
            };
            if player_moved_any
                || phys.get_boost_active()
                || phys.get_drift_active()
                || phys.get_backfire_timer() > 0.0
            {
                let beam_dir: Vec3 = Vec3::new(car_fwd.get_x(), -0.14, car_fwd.get_z()).normalize();
                if self.get_spot_lights().len() >= 2 {
                    let front_center: Vec3 = car_pos
                        .add(car_fwd.scale(2.2))
                        .add(Vec3::new(0.0, 0.95, 0.0));
                    let left_pos: Vec3 = front_center.sub(car_right.scale(0.85));
                    let right_pos: Vec3 = front_center.add(car_right.scale(0.85));
                    let spots: &mut Vec<SpotLight3D> = self.get_mut_spot_lights();
                    spots[0].set_position(left_pos);
                    spots[0].set_direction(beam_dir);
                    spots[1].set_position(right_pos);
                    spots[1].set_direction(beam_dir);
                }
                if let Some(tail_light) = self.get_mut_point_lights().first_mut()
                    && {
                        let tail_col: Vec3 = tail_light.get_color();
                        (tail_col.get_x() > 0.90 && tail_col.get_y() < 0.20)
                            || (tail_col.get_x() < 0.15
                                && tail_col.get_y() > 0.80
                                && tail_col.get_z() > 0.95)
                    }
                {
                    let rear_pos: Vec3 = car_pos
                        .sub(car_fwd.scale(2.9))
                        .add(Vec3::new(0.0, 0.95, 0.0));
                    tail_light.set_position(rear_pos);
                    if phys.get_boost_active() {
                        tail_light.set_color(Vec3::new(1.0, 0.14, 0.06));
                        tail_light.set_intensity(4.5 * tod_tail_scale);
                        tail_light.set_radius(10.5);
                    } else if phys.get_drift_active() || throttle < -0.15 {
                        tail_light.set_color(Vec3::new(1.0, 0.06, 0.18));
                        tail_light.set_intensity(3.85 * tod_tail_scale);
                        tail_light.set_radius(9.6);
                    } else if phys.get_on_water() {
                        tail_light.set_color(Vec3::new(0.10, 0.86, 1.0));
                        tail_light.set_intensity(2.95 * tod_tail_scale);
                        tail_light.set_radius(10.4);
                    } else {
                        tail_light.set_color(Vec3::new(1.0, 0.09, 0.27));
                        tail_light.set_intensity(1.85 * tod_tail_scale);
                        tail_light.set_radius(8.5);
                    }
                }
                if phys.get_drift_active()
                    && !phys.get_on_water()
                    && phys.get_drift_slip_angle().abs() > 0.12
                    && car_pos.get_y() >= RIVER_WATER_SURFACE_ELEV - 0.08
                    && (sim_tick & 1) == 0
                {
                    self.emit_drift_smoke(
                        car_pos,
                        car_fwd,
                        car_right,
                        phys.get_drift_slip_angle().abs(),
                    );
                }
                if phys.get_on_water()
                    && (phys.get_vel().length() > 0.8 || throttle.abs() > 0.1)
                    && (sim_tick & 1) == 0
                {
                    self.emit_river_water_splash(
                        car_pos,
                        car_fwd,
                        car_right,
                        phys.get_vel().length().max(4.5),
                        RIVER_WATER_SURFACE_ELEV,
                    );
                }
            }
            let player_wheels: [Option<usize>; 4] = self.player_wheel_object_indices();
            let player_wheel_layout: VehicleWheelLayout3D =
                Self::hero_wheel_layout(self.get_hero_vehicle_style());
            if self.sync_vehicle_wheel_transforms(
                player_wheels,
                (car_pos, yaw, final_car_tr.get_scale().get_x().max(0.5)),
                player_wheel_layout,
                (
                    phys.get_wheel_spin_rad(),
                    phys.get_front_steer_rad(),
                    phys.get_water_fold_t(),
                ),
                false,
            ) && (player_moved_any
                || phys.get_front_steer_rad().abs() > 0.005
                || phys.get_on_water())
            {
                any_dynamic_moved = true;
            }
            if self.update_volumetric_exhaust_fx(
                final_car_tr,
                phys.get_vel(),
                phys,
                throttle,
                sim_tick,
            ) {
                any_dynamic_moved = true;
            }
            if self.weather_preset() == WeatherPreset3D::Rainstorm {
                let speed_spray: f32 = phys.get_vel().length();
                if speed_spray > 4.5
                    && (sim_tick & 1) == 0
                    && self.get_niagara().get_active_count() < EXHAUST_BOOST_MAX_PARTICLES
                {
                    let rear_center: Vec3 = car_pos
                        .sub(car_fwd.scale(1.85))
                        .add(Vec3::new(0.0, 0.18, 0.0));
                    let spray_ratio: f32 = ((speed_spray - 4.0) / 36.0).clamp(0.2, 1.0);
                    for side in [-0.92_f32, 0.92_f32] {
                        let wheel_pos: Vec3 = rear_center.add(car_right.scale(side));
                        let mut spray_cfg: NiagaraEmitterConfig3D =
                            NiagaraEmitterConfig3D::default();
                        spray_cfg.set_origin(wheel_pos);
                        spray_cfg.set_base_velocity(
                            phys.get_vel()
                                .scale(0.25)
                                .sub(car_fwd.scale(3.5 + 4.0 * spray_ratio))
                                .add(Vec3::new(0.0, 1.4 + 1.5 * spray_ratio, 0.0)),
                        );
                        spray_cfg.set_velocity_spread(1.1);
                        spray_cfg.set_start_color(Color::rgba(205, 226, 245, 160));
                        spray_cfg.set_end_color(Color::rgba(148, 178, 210, 0));
                        spray_cfg.set_start_size_m(0.14 + 0.10 * spray_ratio);
                        spray_cfg.set_end_size_m(0.46 + 0.24 * spray_ratio);
                        spray_cfg.set_min_lifetime(0.25);
                        spray_cfg.set_max_lifetime(0.55);
                        spray_cfg.set_drag(2.0);
                        spray_cfg.set_turbulence(1.8);
                        spray_cfg.set_emissive_boost(0.20);
                        self.get_mut_niagara().emit_burst(1, &spray_cfg);
                    }
                }
            }
            let cam_mode_enum: CameraMode3D = self.active_camera_mode();
            let fov_boost: f32 = phys.get_camera_fov_boost();
            let chase_pullback: f32 = fov_boost * 0.14;
            let reverse_speed_mps: f32 = -phys.get_vel().dot(car_fwd);
            let reverse_blend: f32 = ((reverse_speed_mps - 0.5) / 8.0).clamp(0.0, 1.0);
            let world_t: f32 = self.get_world_time_secs();
            let is_city_cam: bool = cam_mode_enum.is_city_camera();
            let is_interior_cam: bool =
                matches!(cam_mode_enum, CameraMode3D::Hood | CameraMode3D::Cockpit);
            let car_elev: f32 = car_pos.get_y();
            let car_rot: Quat = final_car_tr.get_rotation();
            let car_scale: f32 = final_car_tr.get_scale().get_x().max(0.5);
            let water_cam_floor: f32 = RIVER_WATER_SURFACE_ELEV + 1.15;
            let (mut desired_eye, look_target, desired_fov): (Vec3, Vec3, f32) = match cam_mode_enum
            {
                CameraMode3D::Hood => {
                    let local_eye: Vec3 = Vec3::new(0.0, 1.18 * car_scale, -1.42 * car_scale);
                    let local_tgt: Vec3 = Vec3::new(0.0, 1.06 * car_scale, -24.0);
                    let eye: Vec3 = car_pos.add(car_rot.rotate_vec3(local_eye));
                    let tgt: Vec3 = car_pos.add(car_rot.rotate_vec3(local_tgt));
                    (eye, tgt, CAMERA_BASE_FOV_DEG + fov_boost * 1.15)
                }
                CameraMode3D::Cockpit => {
                    let (eye_y, eye_z): (f32, f32) =
                        if self.get_hero_vehicle_style() == HeroVehicleStyle::ShelbyCobra {
                            (1.22, 0.14)
                        } else {
                            (1.04, -0.04)
                        };
                    let local_eye: Vec3 =
                        Vec3::new(-0.34 * car_scale, eye_y * car_scale, eye_z * car_scale);
                    let local_tgt: Vec3 =
                        Vec3::new(-0.22 * car_scale, (eye_y - 0.10) * car_scale, -26.0);
                    let eye: Vec3 = car_pos.add(car_rot.rotate_vec3(local_eye));
                    let tgt: Vec3 = car_pos.add(car_rot.rotate_vec3(local_tgt));
                    (eye, tgt, CAMERA_BASE_FOV_DEG + 4.0 + fov_boost * 1.2)
                }
                CameraMode3D::Orbit => {
                    let orbit: f32 = self.get_camera_orbit_rad() + dt * 0.48;
                    self.set_camera_orbit_rad(orbit);
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + orbit.sin() * 5.5,
                        (car_elev + 1.15 + (orbit * 1.3).sin() * 0.25).max(water_cam_floor),
                        car_pos.get_z() + orbit.cos() * 5.5,
                    );
                    (
                        eye,
                        Vec3::new(car_pos.get_x(), car_elev + 0.72, car_pos.get_z()),
                        42.0 + fov_boost * 0.4,
                    )
                }
                CameraMode3D::Aerial => {
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + yaw.sin() * 16.5,
                        car_elev + 22.0,
                        car_pos.get_z() + yaw.cos() * 16.5,
                    );
                    (
                        eye,
                        Vec3::new(car_pos.get_x(), car_elev + 1.2, car_pos.get_z()),
                        CAMERA_BASE_FOV_DEG + fov_boost * 0.35,
                    )
                }
                CameraMode3D::FreeFly => {
                    let cur_cam: Camera3D = self.get_camera();
                    let fwd_c: Vec3 = cur_cam.forward();
                    let right_c: Vec3 = cur_cam.right();
                    let moved: Vec3 = cur_cam
                        .get_position()
                        .add(fwd_c.scale(throttle * 18.0 * dt))
                        .add(right_c.scale(steer * 14.0 * dt));
                    let free_floor: f32 = if !self
                        .get_city_ecosystem()
                        .get_river_water_objects()
                        .is_empty()
                    {
                        city_terrain_height(moved.get_x(), moved.get_z()) + 1.5
                    } else {
                        1.5
                    };
                    let eye: Vec3 =
                        Vec3::new(moved.get_x(), moved.get_y().max(free_floor), moved.get_z());
                    (eye, eye.add(fwd_c.scale(16.0)), CAMERA_BASE_FOV_DEG)
                }
                CameraMode3D::CinematicDolly => {
                    let orbit: f32 = self.get_camera_orbit_rad() + dt * 0.28;
                    self.set_camera_orbit_rad(orbit);
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + orbit.sin() * 7.8,
                        (car_elev + 3.6 + (orbit * 1.5).sin() * 1.4).max(water_cam_floor),
                        car_pos.get_z() + orbit.cos() * 13.5,
                    );
                    (
                        eye,
                        Vec3::new(car_pos.get_x(), car_elev + 1.8, car_pos.get_z() - 3.0),
                        CAMERA_BASE_FOV_DEG + fov_boost * 0.4,
                    )
                }
                CameraMode3D::CitySkylinePanorama => {
                    let sway: f32 = (world_t * 0.16).sin() * 8.0;
                    let eye: Vec3 = Vec3::new(-94.0 + sway * 0.35, 38.0, 96.0 + sway);
                    let tgt: Vec3 = Vec3::new(42.0, 14.0, -24.0);
                    (eye, tgt, 56.0)
                }
                CameraMode3D::CityRiverfrontBridge => {
                    let glide: f32 = (world_t * 0.18).sin() * 12.0;
                    let eye: Vec3 = Vec3::new(158.0, 14.5, 52.0 + glide);
                    let tgt: Vec3 = Vec3::new(72.0, 8.5, -24.0);
                    (eye, tgt, 58.0)
                }
                CameraMode3D::CityDowntownIntersection => {
                    let pan: f32 = (world_t * 0.22).sin() * 1.4;
                    let eye: Vec3 = Vec3::new(-9.0 + pan * 0.35, 6.2, 34.0);
                    let tgt: Vec3 = Vec3::new(0.0, 4.2, -62.0);
                    (eye, tgt, 60.0)
                }
                CameraMode3D::CityAerialDroneOrbit => {
                    let orbit: f32 = self.get_camera_orbit_rad() + dt * 0.16;
                    self.set_camera_orbit_rad(orbit);
                    let eye: Vec3 = Vec3::new(
                        36.0 + orbit.sin() * 128.0,
                        66.0 + (orbit * 0.7).sin() * 6.0,
                        orbit.cos() * 128.0,
                    );
                    let tgt: Vec3 = Vec3::new(36.0, 10.0, -8.0);
                    (eye, tgt, 56.0)
                }
                CameraMode3D::Chase => {
                    let chase_dist: f32 = 6.35 + chase_pullback + reverse_blend * 5.8;
                    let drift_sway: f32 =
                        0.38 + phys.get_drift_slip_angle().clamp(-0.35, 0.35) * 0.95;
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + yaw.sin() * chase_dist + car_right.get_x() * drift_sway,
                        (car_elev + 1.94 + chase_pullback * 0.08 + reverse_blend * 0.42)
                            .max(water_cam_floor),
                        car_pos.get_z() + yaw.cos() * chase_dist + car_right.get_z() * drift_sway,
                    );
                    let tgt: Vec3 = Vec3::new(
                        car_pos.get_x() - yaw.sin() * 18.0,
                        car_elev + 0.82 - reverse_blend * 0.45,
                        car_pos.get_z() - yaw.cos() * 18.0,
                    );
                    (eye, tgt, CAMERA_BASE_FOV_DEG + fov_boost)
                }
            };
            let shake_amp: f32 = phys.get_camera_shake();
            if shake_amp > 0.005 && !is_city_cam {
                let shake_scale: f32 = if is_interior_cam { 0.12 } else { 1.0 };
                let phase: f32 = world_t * 54.0;
                let sx: f32 = phase.sin() * shake_amp * 0.34 * shake_scale;
                let sy: f32 = (phase * 1.37).cos() * shake_amp * 0.22 * shake_scale;
                desired_eye = desired_eye
                    .add(car_right.scale(sx))
                    .add(Vec3::new(0.0, sy, 0.0));
            }
            if !is_city_cam && !is_interior_cam {
                let boom_anchor: Vec3 =
                    Vec3::new(car_pos.get_x(), car_pos.get_y() + 1.8, car_pos.get_z());
                let boom_vec: Vec3 = desired_eye.sub(boom_anchor);
                let boom_len: f32 = boom_vec.length();
                if boom_len > 0.25 {
                    let boom_dir: Vec3 = boom_vec.scale(1.0 / boom_len);
                    if let Some(hit) =
                        self.raycast_solid_meshes(boom_anchor, boom_dir, boom_len, Some(car_idx))
                    {
                        let safe_dist: f32 = (hit.get_distance() - 0.55).max(0.8);
                        desired_eye = boom_anchor.add(boom_dir.scale(safe_dist));
                    }
                }
            }
            let has_terrain: bool = !self
                .get_city_ecosystem()
                .get_river_water_objects()
                .is_empty();
            if !is_interior_cam {
                if has_terrain {
                    desired_eye = Self::clamp_camera_eye_above_terrain(
                        car_pos,
                        desired_eye,
                        is_city_cam,
                        1.65,
                    );
                }
                let cam_probe: OrientedBox3D = OrientedBox3D::from_bounds(AxisAlignedBox3D::new(
                    desired_eye.sub(Vec3::splat(0.45)),
                    desired_eye.add(Vec3::splat(0.45)),
                ));
                if let Some(hit) = self.mesh_oriented_box_collision(cam_probe, Some(car_idx)) {
                    desired_eye =
                        desired_eye.add(hit.get_normal().scale(hit.get_penetration() + 0.1));
                    if has_terrain {
                        desired_eye = Self::clamp_camera_eye_above_terrain(
                            car_pos,
                            desired_eye,
                            is_city_cam,
                            1.65,
                        );
                    }
                }
            }
            let prev_cam: Camera3D = self.get_camera();
            let mut cam: Camera3D = prev_cam;
            let smooth: f32 = if is_interior_cam {
                1.0
            } else if is_city_cam {
                let jump_dist_sq: f32 = prev_cam.get_position().sub(desired_eye).length_sq();
                if jump_dist_sq > 144.0 {
                    1.0
                } else {
                    (dt * 4.5).clamp(0.05, 1.0)
                }
            } else {
                let follow_rate: f32 = 7.0 + reverse_blend * 5.0;
                (dt * follow_rate).clamp(0.05, 1.0)
            };
            let mut final_eye: Vec3 = cam.get_position().lerp(desired_eye, smooth);
            if !is_interior_cam && has_terrain {
                final_eye =
                    Self::clamp_camera_eye_above_terrain(car_pos, final_eye, is_city_cam, 1.55);
            }
            cam.set_position(final_eye);
            let look_dir: Vec3 = look_target.sub(final_eye).normalize();
            cam.set_yaw(look_dir.get_z().atan2(look_dir.get_x()));
            cam.set_pitch(look_dir.get_y().clamp(-0.92, 0.92).asin());
            cam.set_fov_deg(desired_fov);
            cam.set_near(if cam_mode_enum == CameraMode3D::Cockpit {
                0.08
            } else {
                0.30
            });
            self.set_camera(cam);
            if cam != prev_cam {
                self.bump_world_revision();
            }
        }
        let Self {
            objects,
            mesh_library,
            ..
        } = self;
        for obj in objects.iter_mut() {
            let spin: f32 = obj.get_spin_speed();
            if spin.abs() > 0.001 {
                let mut object_transform: Transform3D = obj.get_transform();
                object_transform.set_yaw_rad(object_transform.get_yaw_rad() + spin * dt);
                obj.set_transform(object_transform);
                let local_bounds: AxisAlignedBox3D = mesh_library
                    .get(obj.get_mesh_id())
                    .and_then(|color_item: &MeshLodChain| color_item.get_levels().first())
                    .map(Mesh3D::get_bounds)
                    .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)));
                obj.set_world_bounds(object_transform.transform_bounds(local_bounds));
                if obj.get_is_dynamic() {
                    any_dynamic_moved = true;
                } else {
                    any_static_moved = true;
                }
            }
        }
        if any_static_moved {
            self.bump_static_object_revision();
        }
        let is_rainstorm: bool = self.weather_preset() == WeatherPreset3D::Rainstorm;
        let rain_roofs: Option<Arc<Vec<AxisAlignedBox3D>>> = if is_rainstorm {
            Some(self.ensure_rain_roof_cache())
        } else {
            None
        };
        let rain_roof_slice: &[AxisAlignedBox3D] = rain_roofs
            .as_ref()
            .map(|cached: &Arc<Vec<AxisAlignedBox3D>>| cached.as_slice())
            .unwrap_or(&[]);
        if is_rainstorm && self.get_niagara().get_active_count() < RAINY_NIGHT_MAX_PARTICLES {
            let cam_now: Camera3D = self.get_camera();
            let cam_pos: Vec3 = cam_now.get_position();
            let cam_fwd: Vec3 = cam_now.forward();
            let cam_right: Vec3 = cam_now.right();
            let phase: f32 = ((sim_tick % 11) as f32) - 5.0;
            let spawn_origin: Vec3 = cam_pos
                .add(cam_fwd.scale(14.0 + (phase.abs() * 1.4)))
                .add(cam_right.scale(phase * 1.8))
                .add(Vec3::new(0.0, 8.5, 0.0));
            let spawn_ground_probe: Vec3 =
                Vec3::new(spawn_origin.get_x(), cam_pos.get_y(), spawn_origin.get_z());
            if !Self::is_point_under_rain_roof(spawn_origin, rain_roof_slice)
                && !Self::is_point_under_rain_roof(spawn_ground_probe, rain_roof_slice)
            {
                let mut rain_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                rain_cfg.set_origin(spawn_origin);
                rain_cfg.set_base_velocity(Vec3::new(-3.4, -22.5, 1.8));
                rain_cfg.set_velocity_spread(4.2);
                rain_cfg.set_start_color(Color::rgba(168, 224, 255, 210));
                rain_cfg.set_end_color(Color::rgba(76, 158, 240, 55));
                rain_cfg.set_start_size_m(0.058);
                rain_cfg.set_end_size_m(0.022);
                rain_cfg.set_min_lifetime(0.42);
                rain_cfg.set_max_lifetime(0.82);
                rain_cfg.set_emissive_boost(1.25);
                self.get_mut_niagara().emit_burst(4, &rain_cfg);
            }
        }
        if self.get_niagara().get_active_count() > 0 {
            let niagara_floor_elev: f32 = car_opt
                .and_then(|car_idx: usize| self.get_objects().get(car_idx))
                .map(|obj: &SceneObject3D| obj.get_transform().get_position().get_y().min(0.0))
                .unwrap_or(0.0);
            let _: usize =
                self.get_mut_niagara()
                    .update_with_roofs(dt, niagara_floor_elev, rain_roof_slice);
        }
        if !self.get_animation_mixer().get_layers().is_empty() {
            let anim_updates: usize = self.tick_animations(dt);
            if anim_updates > 0 {
                any_dynamic_moved = true;
            }
        }
        step_city_ecosystem(self, dt, self.get_world_time_secs());
        if any_static_moved {
            self.set_bvh_dirty(true);
        }
        if any_dynamic_moved {
            self.set_dynamic_bvh_dirty(true);
        }
        if any_static_moved || any_dynamic_moved {
            self.bump_world_revision();
        }
    }

    /// Returns the optional precomputed IBL environment attached to this world.
    ///
    /// # Returns
    ///
    /// - `Option<&EnvironmentIbl3D>` - Borrowed IBL environment if configured.
    #[must_use]
    pub fn environment_ibl(&self) -> Option<&EnvironmentIbl3D> {
        let Self {
            environment_ibl, ..
        } = self;
        environment_ibl.as_ref()
    }

    /// Replaces the world's active IBL environment and increments the world revision.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `Option<EnvironmentIbl3D>` - New IBL environment or `None` to clear.
    pub fn set_environment_ibl(&mut self, ibl: Option<EnvironmentIbl3D>) {
        let Self {
            environment_ibl, ..
        } = self;
        *environment_ibl = ibl;
        self.bump_world_revision();
    }

    /// Returns the currently active multi-camera index inside `scene_cameras`, if selected.
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Active camera index in `scene_cameras`, or `None` when using `camera`.
    #[must_use]
    pub fn active_scene_camera_index(&self) -> Option<usize> {
        let Self {
            active_scene_camera,
            ..
        } = self;
        *active_scene_camera
    }

    /// Selects an active camera from `scene_cameras` (or `None` to revert to the default `camera`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `Option<usize>` - Target camera index inside `scene_cameras`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the requested camera selection succeeded.
    pub fn set_active_scene_camera(&mut self, camera_index: Option<usize>) -> bool {
        let cam_count: usize = self.get_scene_cameras().len();
        if let Some(target_idx) = camera_index
            && target_idx >= cam_count
        {
            return false;
        }
        let Self {
            active_scene_camera,
            ..
        } = self;
        *active_scene_camera = camera_index;
        if let Some(target_idx) = camera_index
            && let Some(scene_cam) = self.get_scene_cameras().get(target_idx).cloned()
        {
            self.set_camera(scene_cam.to_camera3d());
        }
        self.bump_world_revision();
        true
    }

    /// Returns the active camera's view-projection matrix (respecting Perspective or Orthographic `SceneCamera3D` when selected).
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `f32` - Viewport width-to-height aspect ratio.
    ///
    /// # Returns
    ///
    /// - `Mat4` - Active view-projection matrix.
    #[must_use]
    pub fn active_view_projection(&self, viewport_aspect: f32) -> Mat4 {
        if let Some(cam_idx) = self.active_scene_camera_index()
            && let Some(scene_cam) = self.get_scene_cameras().get(cam_idx)
        {
            return scene_cam.view_projection(viewport_aspect);
        }
        self.get_camera().view_projection(viewport_aspect)
    }

    /// Returns the live deformed (morphed and/or skinned) `Mesh3D` for `obj_idx` if active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `usize` - Target object index in `objects`.
    ///
    /// # Returns
    ///
    /// - `Option<&Mesh3D>` - Borrowed deformed mesh when shape keys or armature skinning are active on `obj_idx`.
    #[must_use]
    pub fn deformed_mesh_for_object(&self, obj_idx: usize) -> Option<&Mesh3D> {
        let Self {
            deformed_meshes, ..
        } = self;
        deformed_meshes.get(obj_idx).and_then(Option::as_ref)
    }

    /// Returns whether `obj_idx` is effectively visible after evaluating hierarchical node visibility and 64-bit Blender Collections masks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `usize` - Target object index in `objects`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the object should be rendered.
    #[must_use]
    pub fn is_object_visible(&self, obj_idx: usize) -> bool {
        let Some(obj) = self.get_objects().get(obj_idx) else {
            return false;
        };
        let Self {
            exhaust_flame_objects,
            exhaust_flame_visible,
            ..
        } = self;
        if let Some(first_idx) = exhaust_flame_objects[0]
            && obj_idx >= first_idx
            && obj_idx < first_idx + EXHAUST_TOTAL_FLAME_OBJECTS
        {
            let slot: usize = obj_idx - first_idx;
            if exhaust_flame_objects[slot] == Some(obj_idx) {
                return exhaust_flame_visible[slot];
            }
        }
        if let Some(node_id) = obj.try_get_node_id() {
            return self.get_scene_graph().is_node_effectively_visible(node_id);
        }
        true
    }

    /// Updates the deformation algorithm (`LinearBlend` or `DualQuaternion`) for skin `skin_idx` and refreshes deformed meshes immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `usize` - Skin index inside `skins`.
    /// - `SkinningMode` - Desired skinning mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `skin_idx` existed.
    pub fn set_skinning_mode(&mut self, skin_idx: usize, mode: SkinningMode) -> bool {
        let Some(skin) = self.get_mut_skins().get_mut(skin_idx) else {
            return false;
        };
        skin.set_skinning_mode(mode);
        let _: usize = self.update_deformed_meshes();
        self.bump_world_revision();
        true
    }

    /// Toggles viewport visibility for Blender Collection `collection_name` in `scene_graph`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `&str` - Collection name.
    /// - `bool` - Desired viewport visibility state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching collection was updated.
    pub fn set_collection_visible(&mut self, collection_name: &str, visible: bool) -> bool {
        let updated: bool = self
            .get_mut_scene_graph()
            .get_mut_collections()
            .set_collection_visible(collection_name, visible);
        if updated {
            self.bump_world_revision();
        }
        updated
    }

    /// Loads an `ImportedScene3D` (from glTF 2.0 / binary GLB / `.euv3d`) directly into `World3D`, wiring hierarchy, collections, Principled BSDF materials, mipmapped textures, skins, animations, cameras, and lights.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D world.
    /// - `&ImportedScene3D` - Parsed Blender/glTF 2.0 scene bundle.
    ///
    /// # Returns
    ///
    /// - `Vec<usize>` - Indices of all spawned `SceneObject3D` entries inside `World3D::objects`.
    pub fn load_imported_scene(&mut self, scene: &ImportedScene3D) -> Vec<usize> {
        let texture_base: u32 = self.get_textures().len() as u32;
        self.get_mut_textures()
            .extend(scene.get_textures().iter().cloned());
        let material_base: u32 = self.get_principled_materials().len() as u32;
        for raw_mat in scene.get_materials().iter() {
            let mut rebased: PrincipledMaterial3D = raw_mat.clone();
            Self::rebase_material_textures(&mut rebased, texture_base);
            self.get_mut_principled_materials().push(rebased);
        }
        let mesh_base: usize = self.get_mesh_library().len();
        for raw_mesh in scene.get_meshes().iter() {
            let mut mesh_copy: Mesh3D = raw_mesh.clone();
            if let Some(local_mat_id) = mesh_copy.try_get_material_index() {
                mesh_copy.set_material_index(Some(local_mat_id.saturating_add(material_base)));
            }
            let lod_chain: MeshLodChain = if mesh_copy.get_indices().len() > 24 {
                build_qem_lod_chain(&mesh_copy, 3)
            } else {
                MeshLodChain::from_mesh(mesh_copy)
            };
            let _: usize = self.register_mesh(lod_chain);
        }
        let node_base: u32 = self.get_scene_graph().get_nodes().len() as u32;
        let skin_base: u32 = self.get_skins().len() as u32;
        let mut collection_bit_remap: Vec<u64> = Vec::new();
        for coll_entry in scene
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
        {
            let mask_val: u64 = self
                .get_mut_scene_graph()
                .get_mut_collections()
                .register_collection(coll_entry.get_name());
            if !coll_entry.get_visible_viewport() {
                let _: bool = self
                    .get_mut_scene_graph()
                    .get_mut_collections()
                    .set_collection_visible(coll_entry.get_name(), false);
            }
            collection_bit_remap.push(mask_val);
        }
        let src_graph: &SceneGraph3D = scene.get_scene_graph();
        let src_nodes: &[SceneNode3D] = src_graph.get_nodes().as_slice();
        for (src_idx, src_node) in src_nodes.iter().enumerate() {
            let rebased_parent: Option<u32> = src_node
                .try_get_parent()
                .map(|parent_idx: u32| parent_idx.saturating_add(node_base));
            let node_label: &str = if src_node.get_name().is_empty() {
                BLENDER_IMPORTED_NODE_FALLBACK
            } else {
                src_node.get_name().as_str()
            };
            let mut dst_node: SceneNode3D = SceneNode3D::from_name(node_label, rebased_parent);
            dst_node.set_local_translation(src_node.get_local_translation());
            dst_node.set_local_rotation(src_node.get_local_rotation());
            dst_node.set_local_scale(src_node.get_local_scale());
            dst_node.set_visible(src_node.get_visible());
            dst_node.set_extras(src_node.get_extras().clone());
            let mut mapped_mask: u64 = 0;
            let raw_mask: u64 = src_node.get_collection_mask();
            for (bit_pos, &dst_bit) in collection_bit_remap.iter().enumerate() {
                if (raw_mask & (1_u64 << (bit_pos as u32))) != 0 {
                    mapped_mask |= dst_bit;
                }
            }
            dst_node.set_collection_mask(if mapped_mask == 0 { 1 } else { mapped_mask });
            if let Some(src_mesh_id) = src_node.try_get_mesh_id() {
                dst_node.set_mesh_id(Some((mesh_base as u32).saturating_add(src_mesh_id)));
            }
            if let Some(src_skin_id) = src_node.try_get_skin_id() {
                dst_node.set_skin_id(Some(skin_base.saturating_add(src_skin_id)));
            }
            dst_node.set_camera_id(src_node.try_get_camera_id());
            dst_node.set_light_id(src_node.try_get_light_id());
            let dst_node_id: u32 = self.get_mut_scene_graph().add_node(dst_node);
            let src_weights: &[f32] = src_graph.morph_weights_for_node(src_idx as u32);
            if !src_weights.is_empty() {
                self.get_mut_scene_graph()
                    .attach_morph_weights(dst_node_id, src_weights);
            }
            let Self {
                node_object_map, ..
            } = self;
            node_object_map.push(None);
        }
        let _: usize = self.get_mut_scene_graph().propagate_world_matrices();
        for src_skin in scene.get_skins().iter() {
            let mut runtime_skin: Skin3D = Skin3D::from_imported(src_skin);
            for joint_node in runtime_skin.get_mut_joints().iter_mut() {
                *joint_node = joint_node.saturating_add(node_base);
            }
            if let Some(root_idx) = runtime_skin.try_get_skeleton_root() {
                runtime_skin.set_skeleton_root(Some(root_idx.saturating_add(node_base)));
            }
            self.get_mut_skins().push(runtime_skin);
        }
        let mut first_clip_added: Option<usize> = None;
        for src_clip in scene.get_animations().iter() {
            let mut rebased_clip: ImportedAnimationClip3D = src_clip.clone();
            for chan in rebased_clip.get_mut_channels().iter_mut() {
                chan.set_target_node(chan.get_target_node().saturating_add(node_base));
            }
            let clip_idx: usize = self.get_mut_animation_mixer().add_clip(rebased_clip);
            if first_clip_added.is_none() {
                first_clip_added = Some(clip_idx);
            }
        }
        let graph_snapshot: SceneGraph3D = self.get_scene_graph().clone();
        self.get_mut_animation_mixer()
            .capture_rest_pose(&graph_snapshot);
        if let Some(clip_idx) = first_clip_added
            && self.get_animation_mixer().get_layers().is_empty()
        {
            let _: usize = self
                .get_mut_animation_mixer()
                .push_layer(NlaLayer3D::new(clip_idx));
        }
        let mut spawned_objects: Vec<usize> = Vec::new();
        let total_nodes: usize = self.get_scene_graph().get_nodes().len();
        for node_idx in (node_base as usize)..total_nodes {
            let node_copy: SceneNode3D = self.get_scene_graph().get_nodes()[node_idx].clone();
            let world_mat: Mat4 = node_copy.get_world_matrix();
            let world_tr: Transform3D = Transform3D::from_matrix(world_mat);
            if let Some(global_mesh_id) = node_copy.try_get_mesh_id() {
                let mesh_usize: usize = global_mesh_id as usize;
                let principled_id: Option<u32> = self
                    .get_mesh_library()
                    .get(mesh_usize)
                    .and_then(|chain: &MeshLodChain| chain.get_levels().first())
                    .and_then(|mesh_ref: &Mesh3D| mesh_ref.try_get_material_index());
                let legacy_mat: PbrMaterial = principled_id
                    .and_then(|mat_idx: u32| self.get_principled_materials().get(mat_idx as usize))
                    .map_or_else(
                        || {
                            self.get_mesh_library()
                                .get(mesh_usize)
                                .and_then(|chain: &MeshLodChain| chain.get_levels().first())
                                .map_or_else(PbrMaterial::default, Mesh3D::get_material)
                        },
                        PrincipledMaterial3D::to_legacy_pbr,
                    );
                let cast_shadows: bool = node_copy.get_extras().get_cast_shadows();
                let obj_idx: usize = self.spawn_object(
                    node_copy.get_name(),
                    mesh_usize,
                    world_tr,
                    legacy_mat,
                    cast_shadows,
                );
                let skin_opt: Option<u32> = node_copy.try_get_skin_id();
                let is_deformable: bool =
                    skin_opt.is_some() || node_copy.get_morph_weight_count() > 0;
                if let Some(obj_mut) = self.get_mut_objects().get_mut(obj_idx) {
                    obj_mut.set_node_id(Some(node_idx as u32));
                    obj_mut.set_principled_material_id(principled_id);
                    obj_mut.set_skin_id(skin_opt);
                }
                if is_deformable {
                    let _: bool = self.set_object_dynamic(obj_idx, true);
                }
                let Self {
                    node_object_map, ..
                } = self;
                if let Some(slot) = node_object_map.get_mut(node_idx) {
                    *slot = Some(obj_idx);
                }
                spawned_objects.push(obj_idx);
            }
            if let Some(src_cam_id) = node_copy.try_get_camera_id()
                && let Some(imp_cam) = scene.get_cameras().get(src_cam_id as usize)
            {
                self.get_mut_scene_cameras()
                    .push(SceneCamera3D::from_imported(
                        imp_cam,
                        Some(node_idx as u32),
                        world_tr.get_position(),
                        world_tr.get_rotation(),
                    ));
            }
            if let Some(src_light_id) = node_copy.try_get_light_id()
                && let Some(imp_light) = scene.get_lights().get(src_light_id as usize)
            {
                let emit_dir: Vec3 = world_tr
                    .get_rotation()
                    .rotate_vec3(Vec3::new(0.0, 0.0, -1.0))
                    .normalize();
                let light_color: Vec3 = imp_light.get_color();
                let light_intensity: f32 = imp_light.get_intensity();
                match imp_light.get_kind() {
                    GltfLightKind::Directional => {
                        let mut sun_val: DirectionalLight3D = self.get_sun();
                        sun_val.set_direction(emit_dir.scale(-1.0).normalize());
                        sun_val.set_color(light_color.scale(light_intensity.max(0.05)));
                        self.set_sun(sun_val);
                    }
                    GltfLightKind::Point { range } => {
                        let resolved_range: f32 = range.unwrap_or(24.0).max(0.5);
                        self.get_mut_point_lights().push(PointLight3D::from_linear(
                            world_tr.get_position(),
                            light_color,
                            light_intensity,
                            resolved_range,
                        ));
                    }
                    GltfLightKind::Spot {
                        range,
                        inner_cone_angle,
                        outer_cone_angle,
                    } => {
                        let resolved_range: f32 = range.unwrap_or(32.0).max(0.5);
                        self.get_mut_spot_lights().push(SpotLight3D::from_linear(
                            world_tr.get_position(),
                            emit_dir,
                            light_color,
                            light_intensity,
                            resolved_range,
                            (inner_cone_angle, outer_cone_angle),
                        ));
                    }
                    GltfLightKind::Area { width, height } => {
                        self.get_mut_area_lights().push(AreaLight3D::new_rect(
                            world_tr.get_position(),
                            emit_dir,
                            light_color,
                            light_intensity,
                            (width, height),
                            28.0,
                        ));
                    }
                }
            }
        }
        let _: usize = self.update_deformed_meshes();
        if self.environment_ibl().is_none() {
            let sun_ref: DirectionalLight3D = self.get_sun();
            let baked_ibl: EnvironmentIbl3D = EnvironmentIbl3D::from_procedural_sky(
                &sun_ref,
                WORLD_DEFAULT_IBL_OCT_SIZE,
                WORLD_DEFAULT_IBL_LUT_SIZE,
            );
            self.set_environment_ibl(Some(baked_ibl));
        }
        self.set_use_agx_tonemap(true);
        self.set_imported_model_count(self.get_imported_model_count().saturating_add(1));
        self.set_bvh_dirty(true);
        self.bump_static_object_revision();
        self.set_dynamic_bvh_dirty(true);
        self.set_dynamic_topology_dirty(true);
        self.bump_world_revision();
        spawned_objects
    }

    /// Parses binary `.glb` or `.gltf` JSON bytes and loads the resulting Blender scene directly into `World3D`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D world.
    /// - `&[u8]` - Raw `.glb` or `.gltf` bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<usize>, String>` - Spawned object indices or structured glTF import error.
    pub fn load_glb_bytes(&mut self, bytes: &[u8]) -> Result<Vec<usize>, String> {
        let imported: ImportedScene3D = parse_gltf_or_glb_bytes(bytes, None)?;
        Ok(self.load_imported_scene(&imported))
    }

    /// Parses pure-Rust Blender 3.x/4.x/5.x `.blend` bytes directly and loads the resulting scene into this `World3D`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.blend` binary buffer (uncompressed, gzip, or Zstd).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<usize>, String>` - Spawned object indices or structured `.blend` import error.
    pub fn load_blend_bytes(&mut self, bytes: &[u8]) -> Result<Vec<usize>, String> {
        let imported: ImportedScene3D = parse_blend_bytes(bytes)?;
        Ok(self.load_imported_scene(&imported))
    }

    /// Decodes a baked `.euv3d` (v1 or v2) binary package and loads its scene hierarchy, meshes, and materials into this `World3D`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.euv3d` binary buffer.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<usize>, String>` - Spawned object indices or structured `.euv3d` decode error.
    pub fn load_euv3d_bytes(&mut self, bytes: &[u8]) -> Result<Vec<usize>, String> {
        let bundle: BakedAssetBundle3D = Euv3dPackage::decode_any_bytes(bytes)?;
        Ok(self.load_imported_scene(bundle.get_scene()))
    }

    /// Tests a single local-space ray against `mesh` using meshlet AABB pruning and exact Möller–Trumbore triangle intersection.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Candidate triangle mesh in local object space.
    /// - `Vec3` - Ray origin in mesh local space.
    /// - `Vec3` - Ray direction in mesh local space (unnormalized so parametric `t` matches world distance).
    /// - `Vec3` - Reciprocal local ray direction for AABB slab pruning.
    /// - `f32` - Minimum valid hit distance `t_min`.
    /// - `f32` - Current closest hit distance ceiling `best_t`.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, Vec3)>` - Nearest `(hit_t, local_unit_normal)` strictly closer than `best_t`, or `None`.
    #[must_use]
    fn intersect_mesh_triangles_local(
        mesh: &Mesh3D,
        local_origin: Vec3,
        local_dir: Vec3,
        local_inv_dir: Vec3,
        t_min: f32,
        best_t: f32,
    ) -> Option<(f32, Vec3)> {
        let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        let tris: &[[u32; 3]] = mesh.get_indices().as_slice();
        if verts.is_empty() || tris.is_empty() {
            return None;
        }
        let mut closest_t: f32 = best_t;
        let mut closest_normal: Vec3 = Vec3::zero();
        let mut hit_any: bool = false;
        let meshlets: &[Meshlet3D] = mesh.get_meshlets().as_slice();
        if !meshlets.is_empty() {
            for meshlet in meshlets.iter() {
                let mbox: AxisAlignedBox3D = meshlet.get_bounds();
                let box_t: f32 =
                    mbox.intersect_ray_near(local_origin, local_inv_dir, t_min, closest_t);
                if box_t >= closest_t {
                    continue;
                }
                let start: usize = meshlet.get_first_tri() as usize;
                let end: usize = start
                    .saturating_add(meshlet.get_tri_count() as usize)
                    .min(tris.len());
                for tri in &tris[start..end] {
                    let (i0, i1, i2): (usize, usize, usize) =
                        (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
                        continue;
                    }
                    let v0: Vec3 = verts[i0].get_position();
                    let e1: Vec3 = verts[i1].get_position().sub(v0);
                    let e2: Vec3 = verts[i2].get_position().sub(v0);
                    let h: Vec3 = local_dir.cross(e2);
                    let a: f32 = e1.dot(h);
                    if a.abs() < 1e-7 {
                        continue;
                    }
                    let inv_a: f32 = 1.0 / a;
                    let s: Vec3 = local_origin.sub(v0);
                    let u: f32 = inv_a * s.dot(h);
                    if !(0.0..=1.0).contains(&u) {
                        continue;
                    }
                    let q: Vec3 = s.cross(e1);
                    let v: f32 = inv_a * local_dir.dot(q);
                    if v < 0.0 || (u + v) > 1.0 {
                        continue;
                    }
                    let t: f32 = inv_a * e2.dot(q);
                    if t >= t_min && t < closest_t {
                        closest_t = t;
                        closest_normal = e1.cross(e2).normalize();
                        hit_any = true;
                    }
                }
            }
        } else {
            for tri in tris.iter() {
                let (i0, i1, i2): (usize, usize, usize) =
                    (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
                    continue;
                }
                let v0: Vec3 = verts[i0].get_position();
                let e1: Vec3 = verts[i1].get_position().sub(v0);
                let e2: Vec3 = verts[i2].get_position().sub(v0);
                let h: Vec3 = local_dir.cross(e2);
                let a: f32 = e1.dot(h);
                if a.abs() < 1e-7 {
                    continue;
                }
                let inv_a: f32 = 1.0 / a;
                let s: Vec3 = local_origin.sub(v0);
                let u: f32 = inv_a * s.dot(h);
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q: Vec3 = s.cross(e1);
                let v: f32 = inv_a * local_dir.dot(q);
                if v < 0.0 || (u + v) > 1.0 {
                    continue;
                }
                let t: f32 = inv_a * e2.dot(q);
                if t >= t_min && t < closest_t {
                    closest_t = t;
                    closest_normal = e1.cross(e2).normalize();
                    hit_any = true;
                }
            }
        }
        if hit_any {
            Some((closest_t, closest_normal))
        } else {
            None
        }
    }

    /// Casts a picking ray through normalized screen coordinates `(screen_u, screen_v)` in `[0.0, 1.0]` using AABB/meshlet broadphase and exact Möller–Trumbore triangle intersection.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized horizontal screen coordinate in `[0.0, 1.0]` (left to right).
    /// - `f32` - Normalized vertical screen coordinate in `[0.0, 1.0]` (top to bottom).
    /// - `f32` - Viewport aspect ratio `width / height`.
    ///
    /// # Returns
    ///
    /// - `Option<ScenePickHit3D>` - Nearest visible object triangle hit or `None` when no object is intersected.
    #[must_use]
    pub fn pick_object_ray(
        &self,
        screen_u: f32,
        screen_v: f32,
        aspect: f32,
    ) -> Option<ScenePickHit3D> {
        let safe_aspect: f32 = if aspect.is_finite() && aspect > 0.05 {
            aspect
        } else {
            1.0
        };
        let ndc_x: f32 = screen_u.clamp(0.0, 1.0) * 2.0 - 1.0;
        let ndc_y: f32 = 1.0 - screen_v.clamp(0.0, 1.0) * 2.0;
        let (origin, ray_dir, t_min, mut best_t): (Vec3, Vec3, f32, f32) = if let Some(cam_idx) =
            self.active_scene_camera_index()
            && let Some(scene_cam) = self.get_scene_cameras().get(cam_idx)
        {
            let fwd: Vec3 = scene_cam.forward();
            let right: Vec3 = scene_cam.right();
            let up: Vec3 = scene_cam.up();
            match scene_cam.get_projection() {
                GltfCameraProjection::Orthographic {
                    xmag,
                    ymag,
                    znear,
                    zfar,
                } => {
                    let o: Vec3 = scene_cam
                        .get_position()
                        .add(right.scale(ndc_x * xmag))
                        .add(up.scale(ndc_y * ymag));
                    (o, fwd, znear.max(0.01), zfar.max(znear + 1.0))
                }
                GltfCameraProjection::Perspective {
                    yfov_rad,
                    aspect_ratio,
                    znear,
                    zfar,
                } => {
                    let cam_aspect: f32 = aspect_ratio.unwrap_or(safe_aspect).max(0.05);
                    let half_tan_y: f32 = (yfov_rad.clamp(0.15, 2.6) * 0.5).tan();
                    let dir: Vec3 = fwd
                        .add(right.scale(ndc_x * half_tan_y * cam_aspect))
                        .add(up.scale(ndc_y * half_tan_y))
                        .normalize();
                    (
                        scene_cam.get_position(),
                        dir,
                        znear.max(0.01),
                        zfar.unwrap_or(480.0).max(znear + 1.0),
                    )
                }
            }
        } else {
            let cam: Camera3D = self.get_camera();
            let half_tan_y: f32 = (cam.get_fov_deg().clamp(12.0, 120.0).to_radians() * 0.5).tan();
            let half_tan_x: f32 = half_tan_y * safe_aspect;
            let forward: Vec3 = cam.forward();
            let right: Vec3 = cam.right();
            let up: Vec3 = right.cross(forward).normalize();
            let dir: Vec3 = forward
                .add(right.scale(ndc_x * half_tan_x))
                .add(up.scale(ndc_y * half_tan_y))
                .normalize();
            let near_v: f32 = cam.get_near().max(0.01);
            (
                cam.get_position(),
                dir,
                near_v,
                cam.get_far().max(near_v + 1.0),
            )
        };
        let inv_dir: Vec3 = Vec3::new(
            if ray_dir.get_x().abs() > 1e-6 {
                1.0 / ray_dir.get_x()
            } else {
                f32::INFINITY
            },
            if ray_dir.get_y().abs() > 1e-6 {
                1.0 / ray_dir.get_y()
            } else {
                f32::INFINITY
            },
            if ray_dir.get_z().abs() > 1e-6 {
                1.0 / ray_dir.get_z()
            } else {
                f32::INFINITY
            },
        );
        let Self {
            objects,
            mesh_library,
            deformed_meshes,
            ..
        } = self;
        let mut best_hit: Option<ScenePickHit3D> = None;
        for (obj_idx, obj) in objects.iter().enumerate() {
            if !self.is_object_visible(obj_idx) {
                continue;
            }
            let bounds: AxisAlignedBox3D = obj.get_world_bounds();
            let aabb_t: f32 = bounds.intersect_ray_near(origin, inv_dir, t_min, best_t);
            if aabb_t >= best_t {
                continue;
            }
            let mesh_ref: Option<&Mesh3D> = deformed_meshes
                .get(obj_idx)
                .and_then(|slot: &Option<Mesh3D>| slot.as_ref())
                .or_else(|| {
                    mesh_library
                        .get(obj.get_mesh_id())
                        .and_then(|chain: &MeshLodChain| chain.get_levels().first())
                });
            let Some(mesh) = mesh_ref else {
                best_t = aabb_t;
                let world_pos: Vec3 = origin.add(ray_dir.scale(aabb_t));
                best_hit = Some(ScenePickHit3D::new(
                    obj_idx,
                    obj.get_mesh_id(),
                    aabb_t,
                    world_pos,
                    ray_dir.scale(-1.0),
                ));
                continue;
            };
            if mesh.get_indices().is_empty() {
                best_t = aabb_t;
                let world_pos: Vec3 = origin.add(ray_dir.scale(aabb_t));
                best_hit = Some(ScenePickHit3D::new(
                    obj_idx,
                    obj.get_mesh_id(),
                    aabb_t,
                    world_pos,
                    ray_dir.scale(-1.0),
                ));
                continue;
            }
            let xform: Transform3D = obj.get_transform();
            let inv_elems: [f32; 16] = xform.to_inv_mat4().get_elements();
            let local_origin: Vec3 = Vec3::new(
                inv_elems[0] * origin.get_x()
                    + inv_elems[4] * origin.get_y()
                    + inv_elems[8] * origin.get_z()
                    + inv_elems[12],
                inv_elems[1] * origin.get_x()
                    + inv_elems[5] * origin.get_y()
                    + inv_elems[9] * origin.get_z()
                    + inv_elems[13],
                inv_elems[2] * origin.get_x()
                    + inv_elems[6] * origin.get_y()
                    + inv_elems[10] * origin.get_z()
                    + inv_elems[14],
            );
            let local_dir: Vec3 = Vec3::new(
                inv_elems[0] * ray_dir.get_x()
                    + inv_elems[4] * ray_dir.get_y()
                    + inv_elems[8] * ray_dir.get_z(),
                inv_elems[1] * ray_dir.get_x()
                    + inv_elems[5] * ray_dir.get_y()
                    + inv_elems[9] * ray_dir.get_z(),
                inv_elems[2] * ray_dir.get_x()
                    + inv_elems[6] * ray_dir.get_y()
                    + inv_elems[10] * ray_dir.get_z(),
            );
            let local_inv_dir: Vec3 = Vec3::new(
                if local_dir.get_x().abs() > 1e-6 {
                    1.0 / local_dir.get_x()
                } else {
                    f32::INFINITY
                },
                if local_dir.get_y().abs() > 1e-6 {
                    1.0 / local_dir.get_y()
                } else {
                    f32::INFINITY
                },
                if local_dir.get_z().abs() > 1e-6 {
                    1.0 / local_dir.get_z()
                } else {
                    f32::INFINITY
                },
            );
            if let Some((hit_t, local_n)) = Self::intersect_mesh_triangles_local(
                mesh,
                local_origin,
                local_dir,
                local_inv_dir,
                t_min,
                best_t,
            ) {
                best_t = hit_t;
                let nmat: [Vec3; 3] = xform.normal_mat3();
                let mut world_n: Vec3 = nmat[0]
                    .scale(local_n.get_x())
                    .add(nmat[1].scale(local_n.get_y()))
                    .add(nmat[2].scale(local_n.get_z()))
                    .normalize();
                if world_n.dot(ray_dir) > 0.0 {
                    world_n = world_n.scale(-1.0);
                }
                let world_pos: Vec3 = origin.add(ray_dir.scale(hit_t));
                best_hit = Some(ScenePickHit3D::new(
                    obj_idx,
                    obj.get_mesh_id(),
                    hit_t,
                    world_pos,
                    world_n,
                ));
            }
        }
        best_hit
    }

    /// Advances active glTF/NLA animations by `dt_secs`, propagates dirty scene-graph transforms, synchronizes object/camera transforms, and evaluates Shape Keys + Armature Skinning with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D world.
    /// - `f32` - Frame delta time in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of updated scene nodes, morph channels, and deformed meshes.
    pub fn tick_animations(&mut self, dt_secs: f32) -> usize {
        let anim_updates: usize = {
            let Self {
                scene_graph,
                animation_mixer,
                ..
            } = self;
            animation_mixer.advance_and_apply(dt_secs, scene_graph)
        };
        let propagated: usize = self.get_mut_scene_graph().propagate_world_matrices();
        let synced: usize = self.sync_objects_from_scene_graph();
        let deformed: usize = self.update_deformed_meshes();
        let total: usize = anim_updates + propagated + synced + deformed;
        if total > 0 {
            self.set_dynamic_bvh_dirty(true);
            self.bump_world_revision();
        }
        total
    }

    /// Evaluates Shape Keys (pre-skinning) and Armature Skinning (LBS or DQS) for all deformable objects into reusable `deformed_meshes` buffers with zero steady-state allocations.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of objects whose deformed mesh was updated.
    pub fn update_deformed_meshes(&mut self) -> usize {
        let obj_count: usize = self.get_objects().len();
        let Self {
            mesh_library,
            objects,
            scene_graph,
            skins,
            skin_scratch,
            deformed_meshes,
            ..
        } = self;
        if deformed_meshes.len() < obj_count {
            deformed_meshes.resize(obj_count, None);
        }
        let mut updated_count: usize = 0;
        for obj_idx in 0..obj_count {
            let obj_ref: &SceneObject3D = &objects[obj_idx];
            let Some(node_id) = obj_ref.try_get_node_id() else {
                continue;
            };
            let morph_weights: &[f32] = scene_graph.morph_weights_for_node(node_id);
            let skin_opt: Option<u32> = obj_ref.try_get_skin_id();
            if skin_opt.is_none() && morph_weights.is_empty() {
                continue;
            }
            let Some(base_mesh) = mesh_library
                .get(obj_ref.get_mesh_id())
                .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            else {
                continue;
            };
            let mesh_world: Mat4 = scene_graph.get_nodes().get(node_id as usize).map_or_else(
                || obj_ref.get_transform().to_mat4(),
                SceneNode3D::get_world_matrix,
            );
            let did_deform: bool = if let Some(skin_id) = skin_opt
                && let Some(skin_ref) = skins.get(skin_id as usize)
            {
                skin_ref.deform_mesh_into(
                    base_mesh,
                    morph_weights,
                    mesh_world,
                    scene_graph,
                    skin_scratch,
                )
            } else {
                let morphed: bool = apply_morph_targets_into(
                    base_mesh.get_vertices().as_slice(),
                    base_mesh.get_morph_targets().as_slice(),
                    morph_weights,
                    skin_scratch.get_mut_skinned_vertices(),
                );
                morphed
            };
            if did_deform {
                let deformed_verts: &[Vertex3D] = skin_scratch.get_skinned_vertices().as_slice();
                let mut local_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
                for vert_item in deformed_verts.iter() {
                    local_bounds.expand_point(vert_item.get_position());
                }
                let target_slot: &mut Option<Mesh3D> = &mut deformed_meshes[obj_idx];
                if let Some(existing_mesh) = target_slot.as_mut() {
                    let dst_verts: &mut Vec<Vertex3D> = existing_mesh.get_mut_vertices();
                    dst_verts.clear();
                    dst_verts.extend_from_slice(deformed_verts);
                    existing_mesh.set_bounds(local_bounds);
                } else {
                    let mut cloned_mesh: Mesh3D = base_mesh.clone();
                    let dst_verts: &mut Vec<Vertex3D> = cloned_mesh.get_mut_vertices();
                    dst_verts.clear();
                    dst_verts.extend_from_slice(deformed_verts);
                    cloned_mesh.set_bounds(local_bounds);
                    *target_slot = Some(cloned_mesh);
                }
                if let Some(deformed_ref) = target_slot.as_ref() {
                    let world_tr: Transform3D = objects[obj_idx].get_transform();
                    objects[obj_idx]
                        .set_world_bounds(world_tr.transform_bounds(deformed_ref.get_bounds()));
                }
                updated_count += 1;
            }
        }
        updated_count
    }

    /// Applies an incremental Blender Live-Link delta in place without resetting camera state or rebuilding unrelated geometry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D world.
    /// - `&BlenderLiveDelta3D` - Structured Live-Link delta command.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one scene entity was mutated.
    pub fn apply_live_delta(&mut self, delta: &BlenderLiveDelta3D) -> bool {
        match delta {
            BlenderLiveDelta3D::NodeTransform {
                node_name,
                translation,
                rotation,
                scale,
                blender_z_up,
            } => {
                let found_id: Option<u32> = self
                    .get_scene_graph()
                    .get_nodes()
                    .iter()
                    .position(|node_ref: &SceneNode3D| node_ref.get_name() == node_name)
                    .map(|idx: usize| idx as u32);
                let Some(node_id) = found_id else {
                    return false;
                };
                let raw_t: Vec3 = Vec3::from_array(*translation);
                let raw_r: Quat = Quat::from_array(*rotation).normalize();
                let raw_s: Vec3 = Vec3::from_array(*scale);
                let (dst_t, dst_r, dst_s): (Vec3, Quat, Vec3) = if *blender_z_up {
                    (
                        raw_t.blender_z_up_to_y_up(),
                        raw_r.blender_z_up_to_y_up(),
                        Vec3::new(raw_s.get_x(), raw_s.get_z(), raw_s.get_y()),
                    )
                } else {
                    (raw_t, raw_r, raw_s)
                };
                self.get_mut_scene_graph()
                    .set_local_trs(node_id, dst_t, dst_r, dst_s);
                let _: usize = self.get_mut_scene_graph().propagate_world_matrices();
                let _: usize = self.sync_objects_from_scene_graph();
                let _: usize = self.update_deformed_meshes();
                self.set_dynamic_bvh_dirty(true);
                self.bump_world_revision();
                true
            }
            BlenderLiveDelta3D::MaterialParams {
                material_name,
                base_color_factor,
                metallic_factor,
                roughness_factor,
                clearcoat_factor,
                clearcoat_roughness_factor,
                sheen_color_factor,
                sheen_roughness_factor,
                emissive_factor,
                emissive_strength,
                transmission_factor,
                ior,
            } => {
                let found_idx: Option<usize> = self
                    .get_principled_materials()
                    .iter()
                    .position(|mat_ref: &PrincipledMaterial3D| mat_ref.get_name() == material_name);
                let Some(mat_idx) = found_idx else {
                    return false;
                };
                let updated_legacy: PbrMaterial = {
                    let mat_mut: &mut PrincipledMaterial3D =
                        &mut self.get_mut_principled_materials()[mat_idx];
                    if let Some(val) = *base_color_factor {
                        mat_mut.set_base_color_factor(val);
                    }
                    if let Some(val) = *metallic_factor {
                        mat_mut.set_metallic_factor(val.clamp(0.0, 1.0));
                    }
                    if let Some(val) = *roughness_factor {
                        mat_mut.set_roughness_factor(val.clamp(0.04, 1.0));
                    }
                    if let Some(val) = *clearcoat_factor {
                        mat_mut.set_clearcoat_factor(val.clamp(0.0, 1.0));
                    }
                    if let Some(val) = *clearcoat_roughness_factor {
                        mat_mut.set_clearcoat_roughness_factor(val.clamp(0.0, 1.0));
                    }
                    if let Some(val) = *sheen_color_factor {
                        mat_mut.set_sheen_color_factor(val);
                    }
                    if let Some(val) = *sheen_roughness_factor {
                        mat_mut.set_sheen_roughness_factor(val.clamp(0.0, 1.0));
                    }
                    if let Some(val) = *emissive_factor {
                        mat_mut.set_emissive_factor(val);
                    }
                    if let Some(val) = *emissive_strength {
                        mat_mut.set_emissive_strength(val.max(0.0));
                    }
                    if let Some(val) = *transmission_factor {
                        mat_mut.set_transmission_factor(val.clamp(0.0, 1.0));
                    }
                    if let Some(val) = *ior {
                        mat_mut.set_ior(val.clamp(1.0, 3.0));
                    }
                    mat_mut.to_legacy_pbr()
                };
                let mat_u32: u32 = mat_idx as u32;
                for obj_mut in self.get_mut_objects().iter_mut() {
                    if obj_mut.try_get_principled_material_id() == Some(mat_u32) {
                        obj_mut.set_material(updated_legacy);
                    }
                }
                self.bump_world_revision();
                true
            }
            BlenderLiveDelta3D::MorphWeights { node_name, weights } => {
                let found_id: Option<u32> = self
                    .get_scene_graph()
                    .get_nodes()
                    .iter()
                    .position(|node_ref: &SceneNode3D| node_ref.get_name() == node_name)
                    .map(|idx: usize| idx as u32);
                let Some(node_id) = found_id else {
                    return false;
                };
                self.get_mut_scene_graph()
                    .update_morph_weights(node_id, weights.as_slice());
                let _: usize = self.update_deformed_meshes();
                self.set_dynamic_bvh_dirty(true);
                self.bump_world_revision();
                true
            }
            BlenderLiveDelta3D::LightUpdate {
                light_index,
                color,
                intensity,
                position,
                direction,
            } => {
                let mut changed: bool = false;
                if let Some(point_mut) = self.get_mut_point_lights().get_mut(*light_index) {
                    if let Some(col_arr) = *color {
                        point_mut.set_color(Vec3::from_array(col_arr));
                    }
                    if let Some(int_val) = *intensity {
                        point_mut.set_intensity(int_val.max(0.0));
                    }
                    if let Some(pos_arr) = *position {
                        point_mut.set_position(Vec3::from_array(pos_arr));
                    }
                    changed = true;
                } else if let Some(area_mut) = self.get_mut_area_lights().get_mut(*light_index) {
                    if let Some(col_arr) = *color {
                        area_mut.set_color(Vec3::from_array(col_arr));
                    }
                    if let Some(int_val) = *intensity {
                        area_mut.set_intensity(int_val.max(0.0));
                    }
                    if let Some(pos_arr) = *position {
                        area_mut.set_position(Vec3::from_array(pos_arr));
                    }
                    if let Some(dir_arr) = *direction {
                        area_mut.set_direction(Vec3::from_array(dir_arr).normalize());
                    }
                    changed = true;
                }
                if changed {
                    self.bump_world_revision();
                }
                changed
            }
            BlenderLiveDelta3D::CameraUpdate {
                position,
                yaw,
                pitch,
                fov_deg,
            } => {
                let mut cam: Camera3D = self.get_camera();
                cam.set_position(Vec3::from_array(*position));
                cam.set_yaw(*yaw);
                cam.set_pitch(pitch.clamp(-1.4, 1.4));
                cam.set_fov_deg(fov_deg.clamp(12.0, 120.0));
                self.set_camera(cam);
                self.bump_world_revision();
                true
            }
            BlenderLiveDelta3D::CollectionVisibility {
                collection_name,
                visible,
            } => self.set_collection_visible(collection_name, *visible),
            BlenderLiveDelta3D::EnvironmentUpdate {
                rotation_y_rad,
                intensity,
            } => {
                let Self {
                    environment_ibl, ..
                } = self;
                if let Some(ibl_mut) = environment_ibl.as_mut() {
                    ibl_mut.set_rotation_y_rad(*rotation_y_rad);
                    ibl_mut.set_intensity(intensity.max(0.0));
                    self.bump_world_revision();
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Parses a JSON Live-Link delta payload and applies it in place to this world.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D world.
    /// - `&str` - JSON Live-Link delta string.
    ///
    /// # Returns
    ///
    /// - `Result<bool, String>` - `Ok(applied)` on valid payload, or parse error string.
    pub fn apply_live_delta_json(&mut self, json_payload: &str) -> Result<bool, String> {
        let root: Value =
            from_str::<Value>(json_payload).map_err(|_| ERR_LIVE_DELTA_UNKNOWN_KIND.to_string())?;
        let kind_str: &str = root
            .get(LIVE_KEY_KIND)
            .and_then(Value::as_str)
            .ok_or_else(|| ERR_LIVE_DELTA_UNKNOWN_KIND.to_string())?;
        let delta: BlenderLiveDelta3D = match kind_str {
            LIVE_DELTA_KIND_TRANSFORM => BlenderLiveDelta3D::NodeTransform {
                node_name: root
                    .get(LIVE_KEY_NODE_NAME)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                translation: Self::json_f32_array3(root.get(LIVE_KEY_TRANSLATION))
                    .unwrap_or([0.0, 0.0, 0.0]),
                rotation: Self::json_f32_array4(root.get(LIVE_KEY_ROTATION))
                    .unwrap_or([0.0, 0.0, 0.0, 1.0]),
                scale: Self::json_f32_array3(root.get(LIVE_KEY_SCALE)).unwrap_or([1.0, 1.0, 1.0]),
                blender_z_up: root
                    .get(LIVE_KEY_BLENDER_Z_UP)
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            },
            LIVE_DELTA_KIND_MATERIAL => BlenderLiveDelta3D::MaterialParams {
                material_name: root
                    .get(LIVE_KEY_MATERIAL_NAME)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                base_color_factor: Self::json_f32_array4(root.get(LIVE_KEY_BASE_COLOR)),
                metallic_factor: root
                    .get(LIVE_KEY_METALLIC)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                roughness_factor: root
                    .get(LIVE_KEY_ROUGHNESS)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                clearcoat_factor: root
                    .get(LIVE_KEY_CLEARCOAT)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                clearcoat_roughness_factor: root
                    .get(LIVE_KEY_CLEARCOAT_ROUGHNESS)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                sheen_color_factor: Self::json_f32_array3(root.get(LIVE_KEY_SHEEN_COLOR)),
                sheen_roughness_factor: root
                    .get(LIVE_KEY_SHEEN_ROUGHNESS)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                emissive_factor: Self::json_f32_array3(root.get(LIVE_KEY_EMISSIVE)),
                emissive_strength: root
                    .get(LIVE_KEY_EMISSIVE_STRENGTH)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                transmission_factor: root
                    .get(LIVE_KEY_TRANSMISSION)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                ior: root
                    .get("ior")
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
            },
            LIVE_DELTA_KIND_MORPH => {
                let parsed_weights: Vec<f32> = root
                    .get(LIVE_KEY_WEIGHTS)
                    .and_then(Value::as_array)
                    .map(|items: &Vec<Value>| {
                        items
                            .iter()
                            .filter_map(|elem: &Value| elem.as_f64().map(|val: f64| val as f32))
                            .collect()
                    })
                    .unwrap_or_default();
                BlenderLiveDelta3D::MorphWeights {
                    node_name: root
                        .get(LIVE_KEY_NODE_NAME)
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    weights: parsed_weights,
                }
            }
            LIVE_DELTA_KIND_LIGHT => BlenderLiveDelta3D::LightUpdate {
                light_index: root
                    .get(LIVE_KEY_LIGHT_INDEX)
                    .and_then(Value::as_u64)
                    .unwrap_or(0) as usize,
                color: Self::json_f32_array3(root.get(LIVE_KEY_COLOR)),
                intensity: root
                    .get(LIVE_KEY_INTENSITY)
                    .and_then(Value::as_f64)
                    .map(|val: f64| val as f32),
                position: Self::json_f32_array3(root.get(LIVE_KEY_POSITION)),
                direction: Self::json_f32_array3(root.get(LIVE_KEY_DIRECTION)),
            },
            LIVE_DELTA_KIND_CAMERA => BlenderLiveDelta3D::CameraUpdate {
                position: Self::json_f32_array3(root.get(LIVE_KEY_POSITION))
                    .unwrap_or([0.0, 2.0, 6.0]),
                yaw: root
                    .get("yaw")
                    .and_then(Value::as_f64)
                    .map_or(0.0, |val: f64| val as f32),
                pitch: root
                    .get(LIVE_KEY_PITCH)
                    .and_then(Value::as_f64)
                    .map_or(0.0, |val: f64| val as f32),
                fov_deg: root
                    .get(LIVE_KEY_FOV_DEG)
                    .and_then(Value::as_f64)
                    .map_or(60.0, |val: f64| val as f32),
            },
            LIVE_DELTA_KIND_COLLECTION => BlenderLiveDelta3D::CollectionVisibility {
                collection_name: root
                    .get(LIVE_KEY_COLLECTION_NAME)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                visible: root
                    .get(LIVE_KEY_VISIBLE)
                    .and_then(Value::as_bool)
                    .unwrap_or(true),
            },
            LIVE_DELTA_KIND_ENVIRONMENT => BlenderLiveDelta3D::EnvironmentUpdate {
                rotation_y_rad: root
                    .get(LIVE_KEY_ROTATION_Y_RAD)
                    .and_then(Value::as_f64)
                    .map_or(0.0, |val: f64| val as f32),
                intensity: root
                    .get(LIVE_KEY_INTENSITY)
                    .and_then(Value::as_f64)
                    .map_or(1.0, |val: f64| val as f32),
            },
            _ => return Err(ERR_LIVE_DELTA_UNKNOWN_KIND.to_string()),
        };
        Ok(self.apply_live_delta(&delta))
    }

    /// Synchronizes linked `SceneObject3D` and `SceneCamera3D` transforms from `scene_graph` propagated world matrices.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of linked objects or cameras whose transforms were synchronized.
    fn sync_objects_from_scene_graph(&mut self) -> usize {
        let Self {
            mesh_library,
            objects,
            scene_graph,
            scene_cameras,
            node_object_map,
            deformed_meshes,
            ..
        } = self;
        let nodes: &[SceneNode3D] = scene_graph.get_nodes().as_slice();
        let mut synced_count: usize = 0;
        for (node_idx, obj_slot) in node_object_map.iter().enumerate() {
            let Some(obj_idx) = *obj_slot else {
                continue;
            };
            if node_idx >= nodes.len() || obj_idx >= objects.len() {
                continue;
            }
            let world_tr: Transform3D =
                Transform3D::from_matrix(nodes[node_idx].get_world_matrix());
            if objects[obj_idx].get_transform() != world_tr {
                objects[obj_idx].set_transform(world_tr);
                let local_bounds: AxisAlignedBox3D = deformed_meshes
                    .get(obj_idx)
                    .and_then(Option::as_ref)
                    .map(Mesh3D::get_bounds)
                    .or_else(|| {
                        mesh_library
                            .get(objects[obj_idx].get_mesh_id())
                            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
                            .map(Mesh3D::get_bounds)
                    })
                    .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)));
                objects[obj_idx].set_world_bounds(world_tr.transform_bounds(local_bounds));
                synced_count += 1;
            }
        }
        for cam_mut in scene_cameras.iter_mut() {
            if let Some(node_id) = cam_mut.try_get_node_id()
                && let Some(node_ref) = nodes.get(node_id as usize)
            {
                let (pos_val, rot_val, _scale_val): (Vec3, Quat, Vec3) =
                    node_ref.get_world_matrix().decompose_trs();
                cam_mut.set_position(pos_val);
                cam_mut.set_rotation(rot_val);
                synced_count += 1;
            }
        }
        synced_count
    }

    /// Offsets all texture indices inside `material` by `texture_base` when merging an imported scene.
    ///
    /// # Arguments
    ///
    /// - `&mut PrincipledMaterial3D` - Mutable material whose texture slots are rebased.
    /// - `u32` - Texture pool offset.
    fn rebase_material_textures(material: &mut PrincipledMaterial3D, texture_base: u32) {
        if texture_base == 0 {
            return;
        }
        let shift_slot: fn(Option<TextureSlot3D>, u32) -> Option<TextureSlot3D> =
            |slot_opt: Option<TextureSlot3D>, base_val: u32| -> Option<TextureSlot3D> {
                slot_opt.map(|mut slot: TextureSlot3D| {
                    slot.set_texture_index(slot.get_texture_index().saturating_add(base_val));
                    slot
                })
            };
        material.set_base_color_texture(shift_slot(
            material.try_get_base_color_texture(),
            texture_base,
        ));
        material.set_metallic_roughness_texture(shift_slot(
            material.try_get_metallic_roughness_texture(),
            texture_base,
        ));
        material.set_normal_texture(shift_slot(material.try_get_normal_texture(), texture_base));
        material.set_occlusion_texture(shift_slot(
            material.try_get_occlusion_texture(),
            texture_base,
        ));
        material.set_emissive_texture(shift_slot(
            material.try_get_emissive_texture(),
            texture_base,
        ));
        material.set_specular_texture(shift_slot(
            material.try_get_specular_texture(),
            texture_base,
        ));
        material.set_specular_color_texture(shift_slot(
            material.try_get_specular_color_texture(),
            texture_base,
        ));
        material.set_clearcoat_texture(shift_slot(
            material.try_get_clearcoat_texture(),
            texture_base,
        ));
        material.set_clearcoat_roughness_texture(shift_slot(
            material.try_get_clearcoat_roughness_texture(),
            texture_base,
        ));
        material.set_clearcoat_normal_texture(shift_slot(
            material.try_get_clearcoat_normal_texture(),
            texture_base,
        ));
        material.set_transmission_texture(shift_slot(
            material.try_get_transmission_texture(),
            texture_base,
        ));
        material.set_sheen_color_texture(shift_slot(
            material.try_get_sheen_color_texture(),
            texture_base,
        ));
        material.set_sheen_roughness_texture(shift_slot(
            material.try_get_sheen_roughness_texture(),
            texture_base,
        ));
    }

    /// Extracts a 3-element `f32` array from an optional JSON array value.
    ///
    /// # Arguments
    ///
    /// - `Option<&Value>` - Optional JSON node.
    ///
    /// # Returns
    ///
    /// - `Option<[f32; 3]>` - Decoded array when three numeric entries exist.
    #[must_use]
    fn json_f32_array3(val: Option<&Value>) -> Option<[f32; 3]> {
        let arr: &Vec<Value> = val?.as_array()?;
        if arr.len() < 3 {
            return None;
        }
        Some([
            arr[0].as_f64()? as f32,
            arr[1].as_f64()? as f32,
            arr[2].as_f64()? as f32,
        ])
    }

    /// Extracts a 4-element `f32` array from an optional JSON array value.
    ///
    /// # Arguments
    ///
    /// - `Option<&Value>` - Optional JSON node.
    ///
    /// # Returns
    ///
    /// - `Option<[f32; 4]>` - Decoded array when four numeric entries exist.
    #[must_use]
    fn json_f32_array4(val: Option<&Value>) -> Option<[f32; 4]> {
        let arr: &Vec<Value> = val?.as_array()?;
        if arr.len() < 4 {
            return None;
        }
        Some([
            arr[0].as_f64()? as f32,
            arr[1].as_f64()? as f32,
            arr[2].as_f64()? as f32,
            arr[3].as_f64()? as f32,
        ])
    }

    /// Allocates a globally unique non-zero revision tag for `GpuWorld3dMeshBuffer` VRAM caching across distinct `World3D` instances.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonically increasing non-zero mesh revision tag.
    #[must_use]
    pub fn allocate_gpu_mesh_revision() -> u64 {
        NEXT_GPU_WORLD3D_MESH_REVISION
            .fetch_add(1, Ordering::Relaxed)
            .max(1)
    }

    /// Appends a unit camera-facing billboard quad (`2` triangles = `6` vertices, local XY in `[-1, +1]^2`) to `vertices` for alpha-blended volumetric Niagara smoke, water spray, and glowing spark rendering.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<GpuWorld3dVertex>` - Destination static GPU vertex buffer.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Starting vertex index and vertex count (`6`) for hardware-instanced Niagara billboard particles.
    fn append_unit_particle_quad(vertices: &mut Vec<GpuWorld3dVertex>) -> (u32, u32) {
        let start_idx: u32 = vertices.len() as u32;
        let corners: [[f32; 2]; 6] = [
            [-1.0, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
        ];
        vertices.reserve(6);
        for &[corner_horiz, corner_vert] in corners.iter() {
            vertices.push(GpuWorld3dVertex::new(
                [corner_horiz, corner_vert, 0.0, 1.0],
                [corner_horiz, corner_vert, 1.0, 0.0],
                [1.0, 1.0, 1.0, 0.0],
            ));
        }
        let vert_count: u32 = (vertices.len() as u32).saturating_sub(start_idx);
        (start_idx, vert_count)
    }

    /// Packs one `Mesh3D` into non-indexed `GpuWorld3dVertex` triangles and returns its `(vertex_start, vertex_count)` range.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source indexed 3D mesh.
    /// - `&mut Vec<GpuWorld3dVertex>` - Destination GPU vertex buffer.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - `(vertex_start, vertex_count)` slice inside `vertices`.
    fn append_mesh_to_gpu_vertices(
        mesh: &Mesh3D,
        vertices: &mut Vec<GpuWorld3dVertex>,
    ) -> (u32, u32) {
        let start_idx: u32 = vertices.len() as u32;
        let mesh_verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        let tri_mats: &[u16] = mesh.get_tri_materials().as_slice();
        let sub_mats: &[PbrMaterial] = mesh.get_sub_materials().as_slice();
        vertices.reserve(mesh.get_indices().len() * 3);
        for (tri_idx, &[idx_first, idx_second, idx_third]) in mesh.get_indices().iter().enumerate()
        {
            let (Some(vert_first), Some(vert_second), Some(vert_third)) = (
                mesh_verts.get(idx_first as usize),
                mesh_verts.get(idx_second as usize),
                mesh_verts.get(idx_third as usize),
            ) else {
                continue;
            };
            let mat_slot: usize = tri_mats.get(tri_idx).copied().unwrap_or(0) as usize;
            let (color_submat, packed_met, packed_rough): ([f32; 4], f32, f32) = if mat_slot > 0
                && let Some(sub_mat) = sub_mats.get(mat_slot - 1)
            {
                let base_color: Vec3 = sub_mat.get_base_color();
                let emissive_color: Vec3 = sub_mat.get_emissive();
                let met_val: f32 = sub_mat.get_metallic().clamp(0.0, 1.0);
                let rough_val: f32 = sub_mat.get_roughness().clamp(0.05, 1.0);
                if emissive_color.length_sq() > 0.01 {
                    let eff: Vec3 = if base_color.length_sq() > 0.01 {
                        base_color
                    } else {
                        emissive_color
                    };
                    let peak: f32 = eff.get_x().max(eff.get_y()).max(eff.get_z()).max(1.0);
                    let emit_peak: f32 = emissive_color
                        .get_x()
                        .max(emissive_color.get_y())
                        .max(emissive_color.get_z())
                        .clamp(1.0, 8.0);
                    let enc_mode: f32 = 2.0 + emit_peak * 0.05;
                    (
                        [
                            (eff.get_x() / peak).clamp(0.0, 1.0),
                            (eff.get_y() / peak).clamp(0.0, 1.0),
                            (eff.get_z() / peak).clamp(0.0, 1.0),
                            enc_mode,
                        ],
                        met_val,
                        rough_val,
                    )
                } else {
                    let sub_mode: f32 =
                        if sub_mat.get_surface_detail() == SurfaceDetailMode::OrganicFoliage {
                            3.0
                        } else {
                            1.0
                        };
                    (
                        [
                            base_color.get_x().clamp(0.0, 1.0),
                            base_color.get_y().clamp(0.0, 1.0),
                            base_color.get_z().clamp(0.0, 1.0),
                            sub_mode,
                        ],
                        met_val,
                        rough_val,
                    )
                }
            } else {
                ([1.0, 1.0, 1.0, 0.0], -1.0, -1.0)
            };
            for vert in [vert_first, vert_second, vert_third] {
                let pos: Vec3 = vert.get_position();
                let nrm: Vec3 = vert.get_normal();
                vertices.push(GpuWorld3dVertex::new(
                    [pos.get_x(), pos.get_y(), pos.get_z(), packed_met],
                    [nrm.get_x(), nrm.get_y(), nrm.get_z(), packed_rough],
                    color_submat,
                ));
            }
        }
        let vert_count: u32 = (vertices.len() as u32).saturating_sub(start_idx);
        (start_idx, vert_count)
    }

    /// Flattens every registered `LOD0` prototype mesh in `mesh_library`, one shared unit Niagara particle primitive, and distant `LOD1` levels into one resident GPU vertex buffer and per-mesh `(vertex_start, vertex_count)` table.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `u64` - Monotonic revision tag attached to the built buffer for VRAM upload caching.
    ///
    /// # Returns
    ///
    /// - `(Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>)` - Shared static GPU vertex buffer and per-mesh range table (with the Niagara particle primitive appended at index `mesh_library.len()`).
    #[must_use]
    pub fn build_gpu_mesh_buffer(
        &self,
        revision: u64,
    ) -> (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) {
        let mut vertices: Vec<GpuWorld3dVertex> = Vec::new();
        let mesh_len: usize = self.get_mesh_library().len();
        let mut ranges: Vec<(u32, u32)> = Vec::with_capacity(mesh_len + 1);
        let mut lod1_ranges: Vec<(u32, u32)> = Vec::with_capacity(mesh_len);
        for chain in self.get_mesh_library() {
            let range: (u32, u32) = if let Some(mesh) = chain.get_levels().first() {
                Self::append_mesh_to_gpu_vertices(mesh, &mut vertices)
            } else {
                (vertices.len() as u32, 0)
            };
            ranges.push(range);
        }
        let particle_range: (u32, u32) = Self::append_unit_particle_quad(&mut vertices);
        ranges.push(particle_range);
        for chain in self.get_mesh_library() {
            let levels: &[Mesh3D] = chain.get_levels().as_slice();
            let lod1_range: (u32, u32) = if let (Some(lod0), Some(lod1)) =
                (levels.first(), levels.get(1))
                && !matches!(
                    lod0.get_material().get_surface_detail(),
                    SurfaceDetailMode::OceanWater | SurfaceDetailMode::RiverWater
                )
                && lod1.get_indices().len() > 16
                && lod1.get_indices().len() < lod0.get_indices().len()
            {
                Self::append_mesh_to_gpu_vertices(lod1, &mut vertices)
            } else {
                (0, 0)
            };
            lod1_ranges.push(lod1_range);
        }
        (
            Arc::new(GpuWorld3dMeshBuffer {
                revision,
                vertices,
                lod1_ranges,
            }),
            ranges,
        )
    }

    /// Populates `out` with a frustum-culled hardware GPU 3D scene pass using `scratch`, performing O(1) indexed dynamic pose lookups and zero `Vec<Vec<_>>` heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `&DoubleBufferedSnapshot<World3DSnapshot>` - Double-buffered dynamic object and camera snapshots.
    /// - `f32` - Render interpolation alpha in `[0.0, 1.0]`.
    /// - `(u32, u32)` - Target physical framebuffer `(width, height)`.
    /// - `&RenderQualityConfig` - Active quality settings controlling draw distance, culling, and fog.
    /// - `(&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)])` - Cached static mesh buffer and per-mesh `(vertex_start, vertex_count)` ranges.
    /// - `(&mut World3dGpuPassScratch, &mut GpuWorld3dScenePass)` - Persistent flat scratch arena and destination scene pass reused across frames.
    fn populate_gpu_scene_pass_with_scratch(
        &self,
        snapshots: &DoubleBufferedSnapshot<World3DSnapshot>,
        alpha: f32,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        mesh_cache: (&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)]),
        buffers: (&mut World3dGpuPassScratch, &mut GpuWorld3dScenePass),
    ) {
        let (scratch, out): (&mut World3dGpuPassScratch, &mut GpuWorld3dScenePass) = buffers;
        let (target_width, target_height): (u32, u32) = viewport;
        let (mesh_buffer, mesh_ranges): (&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)]) = mesh_cache;
        let blend_alpha: f32 = alpha.clamp(0.0, 1.0);
        let prev_snap: &World3DSnapshot = snapshots.get_prev_state();
        let curr_snap: &World3DSnapshot = snapshots.get_curr_state();
        let mut interp_cam: Camera3D = if curr_snap.get_camera_cut() {
            curr_snap.get_camera()
        } else {
            prev_snap
                .get_camera()
                .lerp(curr_snap.get_camera(), blend_alpha)
        };
        let aspect: f32 = (target_width.max(1) as f32) / (target_height.max(1) as f32);
        let is_interior_cam: bool = matches!(
            self.active_camera_mode(),
            CameraMode3D::Hood | CameraMode3D::Cockpit
        );
        if aspect > 3.5 && !is_interior_cam {
            let pull_back: f32 = ((aspect - 3.5) * 0.42).min(1.6);
            let shifted_pos: Vec3 = interp_cam
                .get_position()
                .sub(interp_cam.forward().scale(pull_back));
            interp_cam.set_position(shifted_pos);
        } else if aspect < 1.0 && !is_interior_cam {
            let pull_back: f32 = ((1.0 - aspect) * 4.8).min(3.2);
            let lift_up: f32 = ((1.0 - aspect) * 0.95).min(0.65);
            let shifted_pos: Vec3 = interp_cam
                .get_position()
                .sub(interp_cam.forward().scale(pull_back))
                .add(Vec3::new(0.0, lift_up, 0.0));
            interp_cam.set_position(shifted_pos);
        }
        let cam_moving: bool =
            !curr_snap.get_camera_cut() && prev_snap.get_camera() != curr_snap.get_camera();
        let view_proj_mat: Mat4 = if let Some(cam_idx) = self.active_scene_camera_index()
            && let Some(scene_cam) = self.get_scene_cameras().get(cam_idx)
        {
            if !cam_moving {
                scene_cam.view_projection(aspect)
            } else if let GltfCameraProjection::Orthographic {
                xmag,
                ymag,
                znear,
                zfar,
            } = scene_cam.get_projection()
            {
                let pos: Vec3 = interp_cam.get_position();
                let view: Mat4 =
                    Mat4::look_at(pos, pos.add(interp_cam.forward()), Vec3::new(0.0, 1.0, 0.0));
                let proj: Mat4 =
                    Mat4::orthographic_mag(xmag, ymag, znear.max(0.01), zfar.max(znear + 1.0));
                proj.mul(view)
            } else {
                interp_cam.view_projection(aspect)
            }
        } else {
            interp_cam.view_projection(aspect)
        };
        let frustum: Frustum3D = Frustum3D::from_view_proj(&view_proj_mat);
        let cam_pos: Vec3 = interp_cam.get_position();
        let draw_dist_sq: f32 = quality.get_draw_distance() * quality.get_draw_distance();
        let frustum_on: bool = quality.get_frustum_culling();
        let obj_len: usize = self.get_objects().len();
        if scratch.dynamic_pose_epochs.len() < obj_len {
            scratch.dynamic_pose_epochs.resize(obj_len, 0);
            scratch
                .dynamic_pose_transforms
                .resize(obj_len, Transform3D::default());
        }
        let next_epoch: u32 = scratch.current_epoch.wrapping_add(1);
        let active_epoch: u32 = if next_epoch == 0 {
            scratch.dynamic_pose_epochs.fill(0);
            1
        } else {
            next_epoch
        };
        scratch.current_epoch = active_epoch;
        let prev_objs: &[ObjectPose3D] = prev_snap.get_objects().as_slice();
        let next_objs: &[ObjectPose3D] = curr_snap.get_objects().as_slice();
        for (slot_idx, curr) in next_objs.iter().copied().enumerate() {
            let obj_idx: usize = curr.get_object_index();
            if obj_idx >= obj_len {
                continue;
            }
            let mut blended_tr: Transform3D = curr.get_transform();
            if curr.get_visible()
                && let Some(prev) = prev_objs.get(slot_idx).copied()
            {
                let continuous: bool = prev.get_visible()
                    && prev.get_object_index() == obj_idx
                    && prev.get_teleport_epoch() == curr.get_teleport_epoch();
                if continuous {
                    blended_tr = prev
                        .get_transform()
                        .lerp_shortest_angle(curr.get_transform(), blend_alpha);
                }
            }
            scratch.dynamic_pose_epochs[obj_idx] = active_epoch;
            scratch.dynamic_pose_transforms[obj_idx] = blended_tr;
        }
        let mesh_len: usize = mesh_ranges.len();
        let lod1_ranges: &[(u32, u32)] = mesh_buffer.get_lod1_ranges().as_slice();
        if scratch.mesh_counts.len() < mesh_len {
            scratch.mesh_counts.resize(mesh_len, 0);
            scratch.mesh_cursors.resize(mesh_len, 0);
            scratch.lod1_mesh_counts.resize(mesh_len, 0);
            scratch.lod1_mesh_cursors.resize(mesh_len, 0);
            scratch.alpha_mesh_counts.resize(mesh_len, 0);
            scratch.alpha_mesh_cursors.resize(mesh_len, 0);
        }
        scratch.mesh_counts[..mesh_len].fill(0);
        scratch.lod1_mesh_counts[..mesh_len].fill(0);
        scratch.alpha_mesh_counts[..mesh_len].fill(0);
        scratch.visible_scratch.clear();
        scratch.lod1_visible_scratch.clear();
        scratch.alpha_visible_scratch.clear();
        let principled_mats: &[PrincipledMaterial3D] = self.get_principled_materials().as_slice();
        let mesh_lib: &[MeshLodChain] = self.get_mesh_library().as_slice();
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let cockpit_override: Option<(usize, usize)> = self.active_cockpit_mesh_override();
        let use_bvh_cull: bool = obj_len >= OBJECT_BVH4_MIN_OBJECTS;
        if use_bvh_cull {
            let World3dGpuPassScratch {
                dynamic_pose_epochs,
                dynamic_pose_transforms,
                object_bvh,
                visible_object_indices,
                ..
            } = scratch;
            let dyn_epochs: &[u32] = dynamic_pose_epochs.as_slice();
            let dyn_transforms: &[Transform3D] = dynamic_pose_transforms.as_slice();
            object_bvh.sync_from_bounds(
                obj_len,
                |obj_idx: usize| -> (AxisAlignedBox3D, bool, u32) {
                    let is_vis: bool = self.is_object_visible(obj_idx);
                    let obj: &SceneObject3D = &objects[obj_idx];
                    let mut wb: AxisAlignedBox3D = obj.get_world_bounds();
                    if is_vis && dyn_epochs[obj_idx] == active_epoch {
                        let mesh_id: usize = match cockpit_override {
                            Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                            _ => obj.get_mesh_id(),
                        };
                        if let Some(chain) = mesh_lib.get(mesh_id)
                            && let Some(mesh0) = chain.get_levels().first()
                        {
                            wb = dyn_transforms[obj_idx].transform_bounds(mesh0.get_bounds());
                        }
                    }
                    (wb, is_vis, 0)
                },
            );
            object_bvh.cull_world3d_frustum_distance(
                &frustum,
                cam_pos,
                draw_dist_sq,
                frustum_on,
                |obj_idx: usize| -> (AxisAlignedBox3D, bool) {
                    let is_vis: bool = self.is_object_visible(obj_idx);
                    let obj: &SceneObject3D = &objects[obj_idx];
                    let mut wb: AxisAlignedBox3D = obj.get_world_bounds();
                    if is_vis && dyn_epochs[obj_idx] == active_epoch {
                        let mesh_id: usize = match cockpit_override {
                            Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                            _ => obj.get_mesh_id(),
                        };
                        if let Some(chain) = mesh_lib.get(mesh_id)
                            && let Some(mesh0) = chain.get_levels().first()
                        {
                            wb = dyn_transforms[obj_idx].transform_bounds(mesh0.get_bounds());
                        }
                    }
                    (wb, is_vis)
                },
                visible_object_indices,
            );
        }
        let iter_count: usize = if use_bvh_cull {
            scratch.visible_object_indices.len()
        } else {
            obj_len
        };
        for cursor_pos in 0..iter_count {
            let obj_idx: usize = if use_bvh_cull {
                scratch.visible_object_indices[cursor_pos] as usize
            } else {
                cursor_pos
            };
            let obj: &SceneObject3D = &objects[obj_idx];
            if !use_bvh_cull && !self.is_object_visible(obj_idx) {
                continue;
            }
            let mesh_id: usize = match cockpit_override {
                Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                _ => obj.get_mesh_id(),
            };
            let Some(&(_, vert_count)) = mesh_ranges.get(mesh_id) else {
                continue;
            };
            if vert_count == 0 {
                continue;
            }
            let mut tr: Transform3D = obj.get_transform();
            let mut world_bounds: AxisAlignedBox3D = obj.get_world_bounds();
            if scratch.dynamic_pose_epochs[obj_idx] == active_epoch {
                tr = scratch.dynamic_pose_transforms[obj_idx];
                if let Some(chain) = mesh_lib.get(mesh_id)
                    && let Some(mesh0) = chain.get_levels().first()
                {
                    world_bounds = tr.transform_bounds(mesh0.get_bounds());
                }
            }
            let dist_sq: f32 = world_bounds.center().sub(cam_pos).length_sq();
            let radius: f32 = world_bounds.get_max().sub(world_bounds.get_min()).length() * 0.5;
            if !use_bvh_cull {
                if dist_sq > draw_dist_sq + radius * radius * 4.0 {
                    continue;
                }
                if frustum_on && !frustum.intersects_bounds(&world_bounds) {
                    continue;
                }
            }
            let mat: PbrMaterial = obj.get_material();
            let (albedo, metallic, roughness, emissive): (Vec3, f32, f32, Vec3) = if let Some(pm_id) =
                obj.try_get_principled_material_id()
                && let Some(pm) = principled_mats.get(pm_id as usize)
            {
                let bc: [f32; 4] = pm.get_base_color_factor();
                let em: [f32; 3] = pm.get_emissive_factor();
                let em_str: f32 = pm.get_emissive_strength();
                (
                    Vec3::new(bc[0], bc[1], bc[2]),
                    pm.get_metallic_factor(),
                    pm.get_roughness_factor(),
                    Vec3::new(em[0] * em_str, em[1] * em_str, em[2] * em_str),
                )
            } else {
                (
                    mat.get_base_color(),
                    mat.get_metallic(),
                    mat.get_roughness(),
                    mat.get_emissive(),
                )
            };
            let surface_detail: SurfaceDetailMode = mat.get_surface_detail();
            let mut model_elems: [f32; 16] = tr.to_mat4().get_elements();
            model_elems[15] = match surface_detail {
                SurfaceDetailMode::None => 0.0,
                SurfaceDetailMode::RoadSurface => 1.0,
                SurfaceDetailMode::ArchitecturalFacade => 2.0,
                SurfaceDetailMode::OceanWater => 3.0,
                SurfaceDetailMode::MasonryBrick => 4.0,
                SurfaceDetailMode::StoneCobble => 5.0,
                SurfaceDetailMode::OrganicFoliage => 6.0,
                SurfaceDetailMode::VolumetricCloud => 7.0,
                SurfaceDetailMode::RiverWater => 8.0,
            };
            let inst_rec: GpuWorld3dInstance = GpuWorld3dInstance::new(
                model_elems,
                [
                    albedo.get_x(),
                    albedo.get_y(),
                    albedo.get_z(),
                    metallic.clamp(0.0, 1.0),
                ],
                [
                    emissive.get_x(),
                    emissive.get_y(),
                    emissive.get_z(),
                    roughness.clamp(0.05, 1.0),
                ],
            );
            if matches!(
                surface_detail,
                SurfaceDetailMode::VolumetricCloud | SurfaceDetailMode::RiverWater
            ) {
                scratch.alpha_mesh_counts[mesh_id] =
                    scratch.alpha_mesh_counts[mesh_id].saturating_add(1);
                scratch
                    .alpha_visible_scratch
                    .push((mesh_id as u32, inst_rec));
            } else {
                let lod1_vert_count: u32 = lod1_ranges
                    .get(mesh_id)
                    .map(|&(_, vert_count): &(u32, u32)| vert_count)
                    .unwrap_or(0);
                let lod1_thresh: f32 = (radius * 26.0).max(82.0);
                let use_lod1: bool = lod1_vert_count > 0 && dist_sq > lod1_thresh * lod1_thresh;
                if use_lod1 {
                    scratch.lod1_mesh_counts[mesh_id] =
                        scratch.lod1_mesh_counts[mesh_id].saturating_add(1);
                    scratch
                        .lod1_visible_scratch
                        .push((mesh_id as u32, inst_rec));
                } else {
                    scratch.mesh_counts[mesh_id] = scratch.mesh_counts[mesh_id].saturating_add(1);
                    scratch.visible_scratch.push((mesh_id as u32, inst_rec));
                }
            }
        }
        let opaque_instances: usize = scratch
            .visible_scratch
            .len()
            .saturating_add(scratch.lod1_visible_scratch.len());
        let alpha_mesh_instances: usize = scratch.alpha_visible_scratch.len();
        let total_mesh_instances: usize = opaque_instances.saturating_add(alpha_mesh_instances);
        out.draw_batches.clear();
        out.alpha_draw_batches.clear();
        let mut cursor: u32 = 0;
        for (mesh_id, &(vertex_start, vertex_count)) in mesh_ranges.iter().enumerate() {
            let count: u32 = scratch.mesh_counts[mesh_id];
            scratch.mesh_cursors[mesh_id] = cursor;
            if count == 0 {
                continue;
            }
            out.draw_batches.push(GpuWorld3dMeshRange::new(
                vertex_start,
                vertex_count,
                cursor,
                count,
            ));
            cursor = cursor.saturating_add(count);
        }
        for (mesh_id, &(vertex_start, vertex_count)) in lod1_ranges.iter().enumerate() {
            let count: u32 = scratch.lod1_mesh_counts[mesh_id];
            scratch.lod1_mesh_cursors[mesh_id] = cursor;
            if count == 0 || vertex_count == 0 {
                continue;
            }
            out.draw_batches.push(GpuWorld3dMeshRange::new(
                vertex_start,
                vertex_count,
                cursor,
                count,
            ));
            cursor = cursor.saturating_add(count);
        }
        scratch.alpha_visible_scratch.sort_by(
            |a: &(u32, GpuWorld3dInstance), b: &(u32, GpuWorld3dInstance)| {
                let ma: [f32; 16] = a.1.get_model();
                let mb: [f32; 16] = b.1.get_model();
                let da: f32 = (ma[12] - cam_pos.get_x()).powi(2)
                    + (ma[13] - cam_pos.get_y()).powi(2)
                    + (ma[14] - cam_pos.get_z()).powi(2);
                let db: f32 = (mb[12] - cam_pos.get_x()).powi(2)
                    + (mb[13] - cam_pos.get_y()).powi(2)
                    + (mb[14] - cam_pos.get_z()).powi(2);
                db.total_cmp(&da)
            },
        );
        let alpha_inst_base: u32 = cursor;
        out.instances
            .resize(total_mesh_instances, GpuWorld3dInstance::default());
        for &(mesh_id_raw, inst) in scratch.visible_scratch.iter() {
            let mesh_id: usize = mesh_id_raw as usize;
            let dst_idx: usize = scratch.mesh_cursors[mesh_id] as usize;
            scratch.mesh_cursors[mesh_id] = scratch.mesh_cursors[mesh_id].saturating_add(1);
            out.instances[dst_idx] = inst;
        }
        for &(mesh_id_raw, inst) in scratch.lod1_visible_scratch.iter() {
            let mesh_id: usize = mesh_id_raw as usize;
            let dst_idx: usize = scratch.lod1_mesh_cursors[mesh_id] as usize;
            scratch.lod1_mesh_cursors[mesh_id] =
                scratch.lod1_mesh_cursors[mesh_id].saturating_add(1);
            out.instances[dst_idx] = inst;
        }
        let mut alpha_cursor: u32 = alpha_inst_base;
        let mut run_mesh: Option<usize> = None;
        let mut run_start: u32 = alpha_cursor;
        let mut run_count: u32 = 0;
        for &(mesh_id_raw, inst) in scratch.alpha_visible_scratch.iter() {
            let mesh_id: usize = mesh_id_raw as usize;
            out.instances[alpha_cursor as usize] = inst;
            if run_mesh == Some(mesh_id) {
                run_count = run_count.saturating_add(1);
            } else {
                if let Some(prev_mesh) = run_mesh
                    && run_count > 0
                    && let Some(&(vertex_start, vertex_count)) = mesh_ranges.get(prev_mesh)
                {
                    out.alpha_draw_batches.push(GpuWorld3dMeshRange::new(
                        vertex_start,
                        vertex_count,
                        run_start,
                        run_count,
                    ));
                }
                run_mesh = Some(mesh_id);
                run_start = alpha_cursor;
                run_count = 1;
            }
            alpha_cursor = alpha_cursor.saturating_add(1);
        }
        if let Some(prev_mesh) = run_mesh
            && run_count > 0
            && let Some(&(vertex_start, vertex_count)) = mesh_ranges.get(prev_mesh)
        {
            out.alpha_draw_batches.push(GpuWorld3dMeshRange::new(
                vertex_start,
                vertex_count,
                run_start,
                run_count,
            ));
        }
        let particle_mesh_idx: usize = mesh_lib.len();
        if self.get_niagara().get_active_count() > 0
            && let Some(&(particle_vert_start, particle_vert_count)) =
                mesh_ranges.get(particle_mesh_idx)
            && particle_vert_count > 0
        {
            let particle_inst_start: u32 = out.instances.len() as u32;
            let active_frustum: Option<&Frustum3D> = if frustum_on { Some(&frustum) } else { None };
            let particle_inst_count: u32 = self.get_niagara().append_gpu_world3d_instances(
                cam_pos,
                draw_dist_sq,
                active_frustum,
                &mut out.instances,
            );
            if particle_inst_count > 0 {
                out.alpha_draw_batches.push(GpuWorld3dMeshRange::new(
                    particle_vert_start,
                    particle_vert_count,
                    particle_inst_start,
                    particle_inst_count,
                ));
            }
        }
        let sun: DirectionalLight3D = self.get_sun();
        let sun_dir: Vec3 = sun.get_direction().normalize();
        let sun_col: Vec3 = sun.get_color();
        let sky_hor: Vec3 = sun.get_sky_horizon();
        let sky_zen: Vec3 = sun.get_sky_zenith();
        let fog_density: f32 = self.effective_fog_density(quality.get_volumetric_fog());
        let (ambient_strength, exposure_val): (f32, f32) = {
            let Self {
                weather_ambient_strength,
                weather_exposure,
                ..
            } = self;
            (*weather_ambient_strength, *weather_exposure)
        };
        out.target_width = target_width;
        out.target_height = target_height;
        out.view_proj = view_proj_mat.get_elements();
        out.camera_pos = [
            cam_pos.get_x(),
            cam_pos.get_y(),
            cam_pos.get_z(),
            exposure_val,
        ];
        out.sun_dir_fog = [
            sun_dir.get_x(),
            sun_dir.get_y(),
            sun_dir.get_z(),
            fog_density,
        ];
        out.sun_color_ambient = [
            sun_col.get_x(),
            sun_col.get_y(),
            sun_col.get_z(),
            ambient_strength,
        ];
        let anim_time: f32 =
            (sun.get_time_of_day() + self.get_world_time_secs()).rem_euclid(3600.0);
        out.sky_horizon_tod = [sky_hor.get_x(), sky_hor.get_y(), sky_hor.get_z(), anim_time];
        out.sky_zenith_aspect = [sky_zen.get_x(), sky_zen.get_y(), sky_zen.get_z(), aspect];
        out.mesh_buffer = Arc::clone(mesh_buffer);
    }

    /// Populates a recycled `GpuWorld3dScenePass` in-place using `World3D`'s persistent flat scratch arena with zero per-frame heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `&DoubleBufferedSnapshot<World3DSnapshot>` - Double-buffered dynamic object and camera snapshots.
    /// - `f32` - Render interpolation alpha in `[0.0, 1.0]`.
    /// - `(u32, u32)` - Target physical framebuffer `(width, height)`.
    /// - `&RenderQualityConfig` - Active quality settings controlling draw distance, culling, and fog.
    /// - `(&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)])` - Cached static mesh buffer and per-mesh `(vertex_start, vertex_count)` ranges.
    /// - `&mut GpuWorld3dScenePass` - Recycled scene pass destination populated in-place.
    pub fn build_gpu_scene_pass_into(
        &mut self,
        snapshots: &DoubleBufferedSnapshot<World3DSnapshot>,
        alpha: f32,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        mesh_cache: (&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)]),
        out: &mut GpuWorld3dScenePass,
    ) {
        let mut scratch: World3dGpuPassScratch = {
            let Self {
                gpu_pass_scratch, ..
            } = self;
            take(gpu_pass_scratch)
        };
        self.populate_gpu_scene_pass_with_scratch(
            snapshots,
            alpha,
            viewport,
            quality,
            mesh_cache,
            (&mut scratch, out),
        );
        let Self {
            gpu_pass_scratch, ..
        } = self;
        *gpu_pass_scratch = scratch;
    }

    /// Rebuilds the cached quantized 24-byte `GpuPbrMeshBuffer` and per-LOD index ranges only when `mesh_library` geometry changes.
    ///
    /// # Arguments
    ///
    /// - `&[MeshLodChain]` - Active scene mesh library.
    /// - `&mut World3dPbrPassScratch` - Persistent PBR scratch cache storing the quantized `Arc<GpuPbrMeshBuffer>`.
    fn sync_pbr_quantized_mesh_cache(
        mesh_library: &[MeshLodChain],
        scratch: &mut World3dPbrPassScratch,
    ) {
        let mut total_verts: usize = 0;
        let mut total_indices: usize = 0;
        let mut any_skinned: bool = false;
        let mut any_morphed: bool = false;
        for chain in mesh_library.iter() {
            for mesh in chain.get_levels().iter().take(4) {
                total_verts = total_verts.saturating_add(mesh.get_vertices().len());
                total_indices =
                    total_indices.saturating_add(mesh.get_indices().len().saturating_mul(3));
                if !mesh.get_skin_influences().is_empty() {
                    any_skinned = true;
                }
                if !mesh.get_morph_targets().is_empty() {
                    any_morphed = true;
                }
            }
        }
        let signature: (usize, usize, usize) = (mesh_library.len(), total_verts, total_indices);
        if scratch.cached_signature == signature && scratch.cached_mesh_buffer.get_revision() > 0 {
            return;
        }
        let next_rev: u64 = NEXT_GPU_PBR_MESH_REVISION
            .fetch_add(1, Ordering::Relaxed)
            .max(1);
        let mut vertices: Vec<QuantizedVertex3D> = Vec::with_capacity(total_verts);
        let mut indices: Vec<u32> = Vec::with_capacity(total_indices);
        let mut skin_vertices: Vec<QuantizedSkinVertex3D> = if any_skinned {
            Vec::with_capacity(total_verts)
        } else {
            Vec::new()
        };
        let mut uv1_f16: Vec<[u16; 2]> = Vec::with_capacity(total_verts);
        let mut mesh_bounds_min: Vec<[f32; 4]> = Vec::with_capacity(mesh_library.len());
        let mut mesh_bounds_extent: Vec<[f32; 4]> = Vec::with_capacity(mesh_library.len());
        let mut morph_deltas: Vec<[f32; 4]> = if any_morphed && total_verts > 0 {
            vec![[0.0; 4]; total_verts.saturating_mul(4)]
        } else {
            Vec::new()
        };
        scratch.cached_lod_ranges.clear();
        scratch.cached_lod_ranges.reserve(mesh_library.len());
        scratch.cached_sub_ranges.clear();
        let mut vert_tags: Vec<u8> = Vec::new();
        let mut slot_counts: Vec<usize> = Vec::new();
        let mut slot_cursors: Vec<usize> = Vec::new();
        for chain in mesh_library.iter() {
            let levels: &[Mesh3D] = chain.get_levels().as_slice();
            let mut lod_ranges: [CachedPbrLodRange; 4] = [CachedPbrLodRange::default(); 4];
            let mut base_min: [f32; 4] = [0.0; 4];
            let mut base_ext: [f32; 4] = [1.0, 1.0, 1.0, 0.0];
            for (lod_idx, mesh) in levels.iter().take(4).enumerate() {
                let m_verts: &[Vertex3D] = mesh.get_vertices().as_slice();
                let m_tris: &[[u32; 3]] = mesh.get_indices().as_slice();
                let mb: AxisAlignedBox3D = mesh.get_bounds();
                let bmin: Vec3 = mb.get_min();
                let bext_raw: Vec3 = mb.get_max().sub(bmin);
                let bext: Vec3 = Vec3::new(
                    bext_raw.get_x().max(1e-4),
                    bext_raw.get_y().max(1e-4),
                    bext_raw.get_z().max(1e-4),
                );
                let min_arr: [f32; 4] = [bmin.get_x(), bmin.get_y(), bmin.get_z(), 0.0];
                let ext_arr: [f32; 4] = [bext.get_x(), bext.get_y(), bext.get_z(), 0.0];
                if lod_idx == 0 {
                    base_min = min_arr;
                    base_ext = ext_arr;
                }
                vert_tags.clear();
                vert_tags.resize(m_verts.len(), 0);
                for (cluster_idx, meshlet) in mesh.get_meshlets().iter().enumerate() {
                    let tag: u8 = ((cluster_idx % 255) + 1) as u8;
                    let t_start: usize = meshlet.get_first_tri() as usize;
                    let t_end: usize = t_start
                        .saturating_add(meshlet.get_tri_count() as usize)
                        .min(m_tris.len());
                    for tri in &m_tris[t_start..t_end] {
                        for &vi in tri.iter() {
                            if let Some(slot) = vert_tags.get_mut(vi as usize) {
                                *slot = tag;
                            }
                        }
                    }
                }
                let base_vertex: u32 = vertices.len() as u32;
                let index_start: u32 = indices.len() as u32;
                let skins: &[MeshSkinInfluence3D] = mesh.get_skin_influences().as_slice();
                for (vi, vert) in m_verts.iter().enumerate() {
                    let tag: u8 = vert_tags.get(vi).copied().unwrap_or(0);
                    vertices.push(quantize_vertex_3d(vert, bmin, bext, tag));
                    let uv1: [f32; 2] = vert.get_uv1();
                    uv1_f16.push([encode_f32_to_f16(uv1[0]), encode_f32_to_f16(uv1[1])]);
                    if any_skinned {
                        let qskin: QuantizedSkinVertex3D = skins
                            .get(vi)
                            .map_or_else(QuantizedSkinVertex3D::default, quantize_skin_vertex_3d);
                        skin_vertices.push(qskin);
                    }
                }
                let has_morphs: bool = !mesh.get_morph_targets().is_empty();
                if any_morphed && has_morphs && total_verts > 0 {
                    for (t_idx, target) in mesh.get_morph_targets().iter().take(4).enumerate() {
                        let dpos: &[[f32; 3]] = target.get_delta_positions().as_slice();
                        let target_base: usize = t_idx
                            .saturating_mul(total_verts)
                            .saturating_add(base_vertex as usize);
                        for (vi, delta) in dpos.iter().take(m_verts.len()).enumerate() {
                            if let Some(dst) = morph_deltas.get_mut(target_base + vi) {
                                *dst = [delta[0], delta[1], delta[2], 0.0];
                            }
                        }
                    }
                }
                let tri_mats: &[u16] = mesh.get_tri_materials().as_slice();
                let sub_mats: &[PbrMaterial] = mesh.get_sub_materials().as_slice();
                let sub_range_start: u32 = scratch.cached_sub_ranges.len() as u32;
                let mut sub_range_count: u16 = 0;
                if !sub_mats.is_empty() && tri_mats.len() == m_tris.len() && !m_tris.is_empty() {
                    let max_slot: usize = sub_mats.len().min(u16::MAX as usize);
                    slot_counts.clear();
                    slot_counts.resize(max_slot + 1, 0);
                    for &raw_slot in tri_mats.iter() {
                        let slot: usize = if (raw_slot as usize) <= max_slot {
                            raw_slot as usize
                        } else {
                            0
                        };
                        slot_counts[slot] = slot_counts[slot].saturating_add(1);
                    }
                    let mut distinct_slots: usize = 0;
                    let mut uses_sub_slot: bool = false;
                    for (slot, &count) in slot_counts.iter().enumerate() {
                        if count > 0 {
                            distinct_slots = distinct_slots.saturating_add(1);
                            if slot > 0 {
                                uses_sub_slot = true;
                            }
                        }
                    }
                    if distinct_slots > 1 || uses_sub_slot {
                        let base_idx_len: usize = indices.len();
                        let tri_idx_count: usize = m_tris.len().saturating_mul(3);
                        indices.resize(base_idx_len.saturating_add(tri_idx_count), 0);
                        slot_cursors.clear();
                        slot_cursors.resize(max_slot + 1, 0);
                        let mut cursor: usize = base_idx_len;
                        for (slot, &count) in slot_counts.iter().enumerate() {
                            if count == 0 {
                                continue;
                            }
                            let idx_len: usize = count.saturating_mul(3);
                            slot_cursors[slot] = cursor;
                            scratch.cached_sub_ranges.push(CachedPbrSubRange {
                                mat_slot: slot as u16,
                                index_start: cursor as u32,
                                index_count: idx_len as u32,
                            });
                            cursor = cursor.saturating_add(idx_len);
                        }
                        for (ti, tri) in m_tris.iter().enumerate() {
                            let raw_slot: usize = tri_mats[ti] as usize;
                            let slot: usize = if raw_slot <= max_slot { raw_slot } else { 0 };
                            let dst: usize = slot_cursors[slot];
                            indices[dst] = base_vertex.saturating_add(tri[0]);
                            indices[dst + 1] = base_vertex.saturating_add(tri[1]);
                            indices[dst + 2] = base_vertex.saturating_add(tri[2]);
                            slot_cursors[slot] = dst.saturating_add(3);
                        }
                        sub_range_count = ((scratch.cached_sub_ranges.len() as u32)
                            .saturating_sub(sub_range_start))
                            as u16;
                    } else {
                        for tri in m_tris.iter() {
                            indices.push(base_vertex.saturating_add(tri[0]));
                            indices.push(base_vertex.saturating_add(tri[1]));
                            indices.push(base_vertex.saturating_add(tri[2]));
                        }
                    }
                } else {
                    for tri in m_tris.iter() {
                        indices.push(base_vertex.saturating_add(tri[0]));
                        indices.push(base_vertex.saturating_add(tri[1]));
                        indices.push(base_vertex.saturating_add(tri[2]));
                    }
                }
                let index_count: u32 = (indices.len() as u32).saturating_sub(index_start);
                lod_ranges[lod_idx] = CachedPbrLodRange {
                    index_start,
                    index_count,
                    bounds_min: min_arr,
                    bounds_extent: ext_arr,
                    has_morphs,
                    sub_range_start,
                    sub_range_count,
                };
            }
            let avail: usize = levels.len().min(4);
            if avail > 0 && avail < 4 {
                let fallback_lod: CachedPbrLodRange = lod_ranges[avail - 1];
                for fill_slot in lod_ranges.iter_mut().skip(avail) {
                    *fill_slot = fallback_lod;
                }
            }
            mesh_bounds_min.push(base_min);
            mesh_bounds_extent.push(base_ext);
            scratch.cached_lod_ranges.push(lod_ranges);
        }
        scratch.cached_signature = signature;
        scratch.cached_mesh_buffer = Arc::new(GpuPbrMeshBuffer {
            revision: next_rev,
            vertices,
            indices,
            skin_vertices,
            morph_deltas,
            uv1_f16,
            mesh_bounds_min,
            mesh_bounds_extent,
        });
    }

    /// Converts a legacy `PbrMaterial` into a std140 `GpuMaterialData3D` and deduplicates against `materials[fallback_base..]` to maximize instancing coalescing.
    ///
    /// # Arguments
    ///
    /// - `PbrMaterial` - Legacy per-object PBR material.
    /// - `usize` - Starting index of deduplicated fallback materials inside `materials`.
    /// - `&mut Vec<GpuMaterialData3D>` - Destination frame material table.
    ///
    /// # Returns
    ///
    /// - `u32` - Resolved material table slot index.
    fn resolve_fallback_gpu_material(
        mat: PbrMaterial,
        fallback_base: usize,
        materials: &mut Vec<GpuMaterialData3D>,
    ) -> u32 {
        let albedo: Vec3 = mat.get_base_color();
        let emissive: Vec3 = mat.get_emissive();
        let candidate: GpuMaterialData3D = GpuMaterialData3D {
            base_color_factor: [albedo.get_x(), albedo.get_y(), albedo.get_z(), 1.0],
            emissive_alpha_cutoff: [emissive.get_x(), emissive.get_y(), emissive.get_z(), 0.5],
            pbr_ior_specular: [
                mat.get_metallic().clamp(0.0, 1.0),
                mat.get_roughness().clamp(0.04, 1.0),
                PRINCIPLED_DEFAULT_IOR,
                1.0,
            ],
            specular_color_clearcoat: [1.0, 1.0, 1.0, 0.0],
            clearcoat_normal_occ_trans: [0.1, 1.0, 1.0, 0.0],
            volume_attenuation: [1.0, 1.0, 1.0, 0.0],
            sheen_color_roughness: [0.0, 0.0, 0.0, 0.5],
            tex_indices_a: [GPU_MATERIAL_NO_TEXTURE; 4],
            tex_indices_b: [GPU_MATERIAL_NO_TEXTURE; 4],
            flags_volume: [
                0,
                f32::INFINITY.to_bits(),
                GPU_MATERIAL_NO_TEXTURE,
                GPU_MATERIAL_NO_TEXTURE,
            ],
        };
        if let Some(rel_idx) = materials[fallback_base..]
            .iter()
            .position(|existing: &GpuMaterialData3D| *existing == candidate)
        {
            return (fallback_base + rel_idx) as u32;
        }
        let slot: u32 = materials.len() as u32;
        materials.push(candidate);
        slot
    }

    /// Allocates and stores a globally unique `materials_revision` stamp whenever `principled_materials` changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    pub(crate) fn bump_materials_revision(&mut self) {
        let next: u64 = NEXT_GPU_PBR_MATERIALS_REVISION.fetch_add(1, Ordering::Relaxed);
        self.set_materials_revision(next);
    }

    /// Allocates and stores a globally unique `lights_revision` stamp whenever local scene lights change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    pub(crate) fn bump_lights_revision(&mut self) {
        let next: u64 = NEXT_GPU_PBR_LIGHTS_REVISION.fetch_add(1, Ordering::Relaxed);
        self.set_lights_revision(next);
    }

    /// Returns mutable access to `principled_materials` and advances `materials_revision` so revision-gated GPU tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<PrincipledMaterial3D>` - Mutable reference to the world's Principled BSDF material table.
    pub fn get_mut_principled_materials(&mut self) -> &mut Vec<PrincipledMaterial3D> {
        self.bump_materials_revision();
        let Self {
            principled_materials,
            ..
        } = self;
        principled_materials
    }

    /// Replaces `principled_materials` and advances `materials_revision` so revision-gated GPU tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Vec<PrincipledMaterial3D>` - Replacement Principled BSDF material list.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable world reference for builder chaining.
    pub fn set_principled_materials(&mut self, value: Vec<PrincipledMaterial3D>) -> &mut Self {
        self.bump_materials_revision();
        let Self {
            principled_materials,
            ..
        } = self;
        *principled_materials = value;
        self
    }

    /// Returns mutable access to `point_lights` and advances `lights_revision` so revision-gated GPU light tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<PointLight3D>` - Mutable reference to the world's dynamic point light list.
    pub fn get_mut_point_lights(&mut self) -> &mut Vec<PointLight3D> {
        self.bump_lights_revision();
        let Self { point_lights, .. } = self;
        point_lights
    }

    /// Replaces `point_lights` and advances `lights_revision` so revision-gated GPU light tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Vec<PointLight3D>` - Replacement dynamic point light list.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable world reference for builder chaining.
    pub fn set_point_lights(&mut self, value: Vec<PointLight3D>) -> &mut Self {
        self.bump_lights_revision();
        let Self { point_lights, .. } = self;
        *point_lights = value;
        self
    }

    /// Returns mutable access to `spot_lights` and advances `lights_revision` so revision-gated GPU light tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<SpotLight3D>` - Mutable reference to the world's dynamic spotlight list.
    pub fn get_mut_spot_lights(&mut self) -> &mut Vec<SpotLight3D> {
        self.bump_lights_revision();
        let Self { spot_lights, .. } = self;
        spot_lights
    }

    /// Replaces `spot_lights` and advances `lights_revision` so revision-gated GPU light tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Vec<SpotLight3D>` - Replacement dynamic spotlight list.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable world reference for builder chaining.
    pub fn set_spot_lights(&mut self, value: Vec<SpotLight3D>) -> &mut Self {
        self.bump_lights_revision();
        let Self { spot_lights, .. } = self;
        *spot_lights = value;
        self
    }

    /// Returns mutable access to `area_lights` and advances `lights_revision` so revision-gated GPU light tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<AreaLight3D>` - Mutable reference to the world's area light list.
    pub fn get_mut_area_lights(&mut self) -> &mut Vec<AreaLight3D> {
        self.bump_lights_revision();
        let Self { area_lights, .. } = self;
        area_lights
    }

    /// Replaces `area_lights` and advances `lights_revision` so revision-gated GPU light tables repack cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `Vec<AreaLight3D>` - Replacement area light list.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable world reference for builder chaining.
    pub fn set_area_lights(&mut self, value: Vec<AreaLight3D>) -> &mut Self {
        self.bump_lights_revision();
        let Self { area_lights, .. } = self;
        *area_lights = value;
        self
    }

    /// Returns cumulative `(materials_repack_count, lights_repack_count)` recorded by the persistent PBR pass scratch arena.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Immutable world reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - Cumulative material table and local light table repack counts.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn pbr_table_repack_counts(&self) -> (u64, u64) {
        let Self {
            pbr_pass_scratch, ..
        } = self;
        (
            pbr_pass_scratch.materials_repack_count,
            pbr_pass_scratch.lights_repack_count,
        )
    }

    /// Computes a deterministic 64-bit FNV-1a digest over a slice of packed `GpuMaterialData3D` records.
    ///
    /// # Arguments
    ///
    /// - `&[GpuMaterialData3D]` - Packed GPU material records to fingerprint.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic bitwise digest of all material fields.
    #[must_use]
    fn hash_gpu_materials(mats: &[GpuMaterialData3D]) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix_u32: fn(&mut u64, u32) = |acc: &mut u64, word: u32| {
            *acc ^= u64::from(word);
            *acc = acc.wrapping_mul(0x0100_0000_01b3);
        };
        mix_u32(&mut h, mats.len() as u32);
        for mat in mats.iter() {
            for arr in [
                mat.get_base_color_factor(),
                mat.get_emissive_alpha_cutoff(),
                mat.get_pbr_ior_specular(),
                mat.get_specular_color_clearcoat(),
                mat.get_clearcoat_normal_occ_trans(),
                mat.get_volume_attenuation(),
                mat.get_sheen_color_roughness(),
            ] {
                for f in arr {
                    mix_u32(&mut h, f.to_bits());
                }
            }
            for arr in [
                mat.get_tex_indices_a(),
                mat.get_tex_indices_b(),
                mat.get_flags_volume(),
            ] {
                for w in arr {
                    mix_u32(&mut h, w);
                }
            }
        }
        h
    }

    /// Populates a recycled `GpuPbrScenePass` in-place using `arenas` with optional flat-loop override for parity verification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Immutable world reference.
    /// - `(u32, u32)` - Target physical framebuffer `(width, height)`.
    /// - `&RenderQualityConfig` - Active quality settings controlling draw distance, culling, LOD bias, and fog.
    /// - `&mut GpuUploadBelt` - Frame-budgeted GPU staging belt enforcing `<= 4 MiB` and `<= 1.5 ms` ceilings.
    /// - `(&mut World3dPbrPassScratch, &mut SkinPaletteScratch3D)` - Persistent PBR geometry/batcher arena and skin palette workspace.
    /// - `&mut GpuPbrScenePass` - Destination hardware PBR scene pass overwritten in-place.
    /// - `bool` - When `true`, forces the flat 4-lane culling loop instead of `ObjectBvh4` for parity verification.
    fn populate_gpu_pbr_scene_pass_with_scratch(
        &self,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        belt: &mut GpuUploadBelt,
        arenas: (&mut World3dPbrPassScratch, &mut SkinPaletteScratch3D),
        out: &mut GpuPbrScenePass,
        force_flat_cull: bool,
    ) {
        let (scratch, skin_scratch): (&mut World3dPbrPassScratch, &mut SkinPaletteScratch3D) =
            arenas;
        belt.begin_frame();
        let prev_vp: [f32; 16] = out.get_view_proj();
        out.clear_transient_draw_payloads();
        let (target_width, target_height): (u32, u32) = viewport;
        let aspect: f32 = (target_width.max(1) as f32) / (target_height.max(1) as f32);
        let (view_proj_mat, cam_pos, cam_fov_deg, cam_far): (Mat4, Vec3, f32, f32) =
            if let Some(cam_idx) = self.active_scene_camera_index()
                && let Some(scene_cam) = self.get_scene_cameras().get(cam_idx)
            {
                let proj_cam: Camera3D = scene_cam.to_camera3d();
                (
                    scene_cam.view_projection(aspect),
                    scene_cam.get_position(),
                    proj_cam.get_fov_deg(),
                    proj_cam.get_far(),
                )
            } else {
                let cam: Camera3D = self.get_camera();
                (
                    cam.view_projection(aspect),
                    cam.get_position(),
                    cam.get_fov_deg(),
                    cam.get_far(),
                )
            };
        let mesh_lib: &[MeshLodChain] = self.get_mesh_library().as_slice();
        Self::sync_pbr_quantized_mesh_cache(mesh_lib, scratch);
        let src_mats: &[PrincipledMaterial3D] = self.get_principled_materials().as_slice();
        let world_mats_rev: u64 = self.get_materials_revision();
        let reuse_mats: bool = out.get_tables_revision_valid()
            && world_mats_rev != 0
            && scratch.last_source_materials_revision == world_mats_rev
            && out.get_materials_revision() == scratch.last_emitted_materials_revision
            && out.get_materials().len() >= src_mats.len();
        let prev_fallback_hash: u64 = if reuse_mats {
            let digest: u64 = Self::hash_gpu_materials(&out.get_materials()[src_mats.len()..]);
            out.get_mut_materials().truncate(src_mats.len());
            digest
        } else {
            let dst_mats: &mut Vec<GpuMaterialData3D> = out.get_mut_materials();
            dst_mats.clear();
            if dst_mats.capacity() < src_mats.len() {
                dst_mats.reserve(src_mats.len() - dst_mats.len());
            }
            for mat_ref in src_mats.iter() {
                dst_mats.push(mat_ref.to_gpu_data());
            }
            scratch.materials_repack_count = scratch.materials_repack_count.saturating_add(1);
            scratch.last_source_materials_revision = world_mats_rev;
            scratch.last_emitted_materials_revision = world_mats_rev;
            out.set_materials_revision(world_mats_rev);
            0
        };
        let fallback_mat_base: usize = src_mats.len();
        let world_lights_rev: u64 = self.get_lights_revision();
        let reuse_lights: bool = out.get_tables_revision_valid()
            && world_lights_rev != 0
            && out.get_lights_revision() == world_lights_rev;
        if !reuse_lights {
            let dst_lights: &mut Vec<GpuPackedLocalLight> = out.get_mut_local_lights();
            dst_lights.clear();
            for pl in self.get_point_lights().iter() {
                if dst_lights.len() >= PBR_MAX_LOCAL_LIGHTS {
                    break;
                }
                let p: Vec3 = pl.get_position();
                let c: Vec3 = pl.get_color();
                dst_lights.push(GpuPackedLocalLight::new(
                    [p.get_x(), p.get_y(), p.get_z(), pl.get_radius().max(0.1)],
                    [c.get_x(), c.get_y(), c.get_z(), pl.get_intensity().max(0.0)],
                    [0.0, -1.0, 0.0, 0.0],
                    [-1.0, -1.0, 0.0, 0.0],
                ));
            }
            for sl in self.get_spot_lights().iter() {
                if dst_lights.len() >= PBR_MAX_LOCAL_LIGHTS {
                    break;
                }
                let p: Vec3 = sl.get_position();
                let c: Vec3 = sl.get_color();
                let d: Vec3 = sl.get_direction().normalize();
                dst_lights.push(GpuPackedLocalLight::new(
                    [p.get_x(), p.get_y(), p.get_z(), sl.get_range().max(0.1)],
                    [c.get_x(), c.get_y(), c.get_z(), sl.get_intensity().max(0.0)],
                    [d.get_x(), d.get_y(), d.get_z(), 1.0],
                    [sl.get_inner_cos(), sl.get_outer_cos(), 0.0, 0.0],
                ));
            }
            for al in self.get_area_lights().iter() {
                if dst_lights.len() >= PBR_MAX_LOCAL_LIGHTS {
                    break;
                }
                let p: Vec3 = al.get_position();
                let c: Vec3 = al.get_color();
                let d: Vec3 = al.get_direction().normalize();
                dst_lights.push(GpuPackedLocalLight::new(
                    [p.get_x(), p.get_y(), p.get_z(), al.get_range().max(0.1)],
                    [c.get_x(), c.get_y(), c.get_z(), al.get_intensity().max(0.0)],
                    [d.get_x(), d.get_y(), d.get_z(), 2.0],
                    [0.0, -1.0, al.get_width(), al.get_height()],
                ));
            }
            scratch.lights_repack_count = scratch.lights_repack_count.saturating_add(1);
            out.set_lights_revision(world_lights_rev);
        }
        let sun: DirectionalLight3D = self.get_sun();
        let sun_dir: Vec3 = sun.get_direction().normalize();
        let sun_col: Vec3 = sun.get_color();
        let sky_hor: Vec3 = sun.get_sky_horizon();
        let sky_zen: Vec3 = sun.get_sky_zenith();
        let ibl_sh: [[f32; 4]; 9] = if let Some(env) = self.environment_ibl() {
            let raw: [[f32; 3]; 9] = env.get_sh_irradiance();
            let mut packed: [[f32; 4]; 9] = [[0.0; 4]; 9];
            for (dst, src) in packed.iter_mut().zip(raw.iter()) {
                *dst = [src[0], src[1], src[2], 0.0];
            }
            packed
        } else {
            let mut packed: [[f32; 4]; 9] = [[0.0; 4]; 9];
            let avg_r: f32 = (sky_hor.get_x() + sky_zen.get_x()) * 0.5;
            let avg_g: f32 = (sky_hor.get_y() + sky_zen.get_y()) * 0.5;
            let avg_b: f32 = (sky_hor.get_z() + sky_zen.get_z()) * 0.5;
            packed[0] = [avg_r * 1.35, avg_g * 1.35, avg_b * 1.35, 0.0];
            packed[1] = [
                (sky_zen.get_x() - sky_hor.get_x()) * 0.35,
                (sky_zen.get_y() - sky_hor.get_y()) * 0.35,
                (sky_zen.get_z() - sky_hor.get_z()) * 0.35,
                0.0,
            ];
            packed
        };
        let frustum: Frustum3D = Frustum3D::from_view_proj(&view_proj_mat);
        let frustum_planes: [[f32; 4]; 6] = frustum.get_planes();
        let half_h: f32 = (cam_fov_deg.clamp(12.0, 120.0).to_radians() * 0.5)
            .tan()
            .max(0.05);
        let focal_px: f32 = (target_height.max(1) as f32) * 0.5 / half_h;
        let draw_dist: f32 = quality.get_draw_distance().max(1.0);
        let draw_dist_sq: f32 = draw_dist * draw_dist;
        let frustum_on: bool = quality.get_frustum_culling();
        let chunk_on: bool = quality.get_chunk_streaming();
        let lod_bias: f32 = quality.get_lod_bias();
        let inv_far: f32 = 1.0 / cam_far.max(draw_dist).max(1.0);
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let cockpit_override: Option<(usize, usize)> = self.active_cockpit_mesh_override();
        let scene_graph: &SceneGraph3D = self.get_scene_graph();
        let skins: &[Skin3D] = self.get_skins().as_slice();
        let total_objs: usize = objects.len();
        scratch.batcher.get_mut_entries().clear();
        if scratch.batcher.get_entries().capacity() < total_objs {
            let need: usize = total_objs - scratch.batcher.get_entries().len();
            scratch.batcher.get_mut_entries().reserve(need);
        }
        let mut meshlets_tested: u32 = 0;
        let mut meshlets_culled: u32 = 0;
        let mut lod_counts: [u32; 4] = [0; 4];
        scratch.visible_object_indices.clear();
        if !force_flat_cull && total_objs >= OBJECT_BVH4_MIN_OBJECTS {
            scratch.mesh_base_meshlets.clear();
            if scratch.mesh_base_meshlets.capacity() < mesh_lib.len() {
                scratch
                    .mesh_base_meshlets
                    .reserve(mesh_lib.len() - scratch.mesh_base_meshlets.len());
            }
            for chain in mesh_lib.iter() {
                let mcount: u32 = chain.get_levels().first().map_or(0, |base_mesh: &Mesh3D| {
                    base_mesh.get_meshlets().len().max(1) as u32
                });
                scratch.mesh_base_meshlets.push(mcount);
            }
            let World3dPbrPassScratch {
                object_bvh,
                visible_object_indices,
                mesh_base_meshlets,
                ..
            } = scratch;
            let base_mcounts: &[u32] = mesh_base_meshlets.as_slice();
            object_bvh.sync_from_bounds(
                total_objs,
                |obj_idx: usize| -> (AxisAlignedBox3D, bool, u32) {
                    let is_vis: bool = self.is_object_visible(obj_idx);
                    let obj: &SceneObject3D = &objects[obj_idx];
                    let mesh_id: usize = match cockpit_override {
                        Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                        _ => obj.get_mesh_id(),
                    };
                    let m_weight: u32 = if is_vis {
                        base_mcounts.get(mesh_id).copied().unwrap_or(0)
                    } else {
                        0
                    };
                    (obj.get_world_bounds(), is_vis, m_weight)
                },
            );
            let rejected: u32 = object_bvh.cull_pbr_frustum_distance(
                (
                    &frustum_planes,
                    cam_pos,
                    draw_dist_sq,
                    (frustum_on, chunk_on),
                ),
                objects,
                |obj_idx: usize| -> (bool, u32) {
                    let is_vis: bool = self.is_object_visible(obj_idx);
                    let mesh_id: usize = match cockpit_override {
                        Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                        _ => objects[obj_idx].get_mesh_id(),
                    };
                    let m_weight: u32 = if is_vis {
                        base_mcounts.get(mesh_id).copied().unwrap_or(0)
                    } else {
                        0
                    };
                    (is_vis, m_weight)
                },
                visible_object_indices,
            );
            meshlets_tested = rejected;
            meshlets_culled = rejected;
        } else {
            let mut base_idx: usize = 0;
            while base_idx < total_objs {
                let chunk: usize = (total_objs - base_idx).min(4);
                let mut min_x: [f32; 4] = [0.0; 4];
                let mut min_y: [f32; 4] = [0.0; 4];
                let mut min_z: [f32; 4] = [0.0; 4];
                let mut max_x: [f32; 4] = [0.0; 4];
                let mut max_y: [f32; 4] = [0.0; 4];
                let mut max_z: [f32; 4] = [0.0; 4];
                let mut vis_flags: u8 = 0;
                for lane in 0..chunk {
                    let obj_idx: usize = base_idx + lane;
                    if !self.is_object_visible(obj_idx) {
                        continue;
                    }
                    let wb: AxisAlignedBox3D = objects[obj_idx].get_world_bounds();
                    let dist_sq: f32 = wb.center().sub(cam_pos).length_sq();
                    if chunk_on && dist_sq > draw_dist_sq {
                        continue;
                    }
                    let bmin: Vec3 = wb.get_min();
                    let bmax: Vec3 = wb.get_max();
                    min_x[lane] = bmin.get_x();
                    min_y[lane] = bmin.get_y();
                    min_z[lane] = bmin.get_z();
                    max_x[lane] = bmax.get_x();
                    max_y[lane] = bmax.get_y();
                    max_z[lane] = bmax.get_z();
                    vis_flags |= 1u8 << lane;
                }
                let frustum_mask: u8 = if frustum_on && vis_flags != 0 {
                    let aabb4: SimdAabbBatch4 =
                        SimdAabbBatch4::new(min_x, min_y, min_z, max_x, max_y, max_z);
                    cull_aabb_batch4_simd(&frustum_planes, &aabb4)
                } else {
                    0x0F
                };
                let active_mask: u8 = vis_flags & frustum_mask;
                for lane in 0..chunk {
                    let obj_idx: usize = base_idx + lane;
                    let obj: &SceneObject3D = &objects[obj_idx];
                    let mesh_id: usize = match cockpit_override {
                        Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                        _ => obj.get_mesh_id(),
                    };
                    let Some(chain) = mesh_lib.get(mesh_id) else {
                        continue;
                    };
                    if ((active_mask >> lane) & 1) == 0 {
                        if self.is_object_visible(obj_idx)
                            && let Some(base_mesh) = chain.get_levels().first()
                        {
                            let mcount: u32 = base_mesh.get_meshlets().len().max(1) as u32;
                            meshlets_tested = meshlets_tested.saturating_add(mcount);
                            meshlets_culled = meshlets_culled.saturating_add(mcount);
                        }
                        continue;
                    }
                    scratch.visible_object_indices.push(obj_idx as u32);
                }
                base_idx += 4;
            }
        }
        let vis_len: usize = scratch.visible_object_indices.len();
        for vis_cursor in 0..vis_len {
            let obj_idx: usize = scratch.visible_object_indices[vis_cursor] as usize;
            let obj: &SceneObject3D = &objects[obj_idx];
            let mesh_id: usize = match cockpit_override {
                Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
                _ => obj.get_mesh_id(),
            };
            let Some(chain) = mesh_lib.get(mesh_id) else {
                continue;
            };
            let wb: AxisAlignedBox3D = obj.get_world_bounds();
            let dist: f32 = wb.center().sub(cam_pos).length();
            let (selected_mesh, raw_lod): (&Mesh3D, usize) =
                chain.select_screen_error(dist, wb.radius(), focal_px, lod_bias);
            let lod_idx: usize = raw_lod.min(3);
            let Some(lod_arr) = scratch.cached_lod_ranges.get(mesh_id) else {
                continue;
            };
            let lod_range: CachedPbrLodRange = lod_arr[lod_idx];
            if lod_range.index_count == 0 {
                continue;
            }
            let model_mat: Mat4 = obj.get_transform().to_mat4();
            let (m_tested, m_culled): (u32, u32) = if !selected_mesh.get_meshlets().is_empty() {
                cull_meshlets_simd(
                    selected_mesh.get_meshlets().as_slice(),
                    &model_mat,
                    &frustum,
                    cam_pos,
                    selected_mesh.get_is_closed(),
                )
            } else {
                (1, 0)
            };
            meshlets_tested = meshlets_tested.saturating_add(m_tested);
            meshlets_culled = meshlets_culled.saturating_add(m_culled);
            if selected_mesh.get_is_closed() && m_tested > 0 && m_culled >= m_tested {
                continue;
            }
            lod_counts[lod_idx] = lod_counts[lod_idx].saturating_add(1);
            let mat_slot: u32 = if let Some(pid) = obj.try_get_principled_material_id()
                && (pid as usize) < fallback_mat_base
            {
                pid
            } else {
                Self::resolve_fallback_gpu_material(
                    obj.get_material(),
                    fallback_mat_base,
                    out.get_mut_materials(),
                )
            };
            let mut base_inst_flags: u32 = 0;
            let mut bone_off: u32 = 0;
            let mut base_pso_variant: u8 = PBR_PSO_VARIANT_OPAQUE;
            if let Some(skin_id) = obj.try_get_skin_id()
                && let Some(skin_ref) = skins.get(skin_id as usize)
            {
                bone_off = out.get_bone_matrices().len() as u32;
                skin_ref.compute_skin_matrices_into(model_mat, scene_graph, skin_scratch);
                let palette: &[Mat4] = skin_scratch.get_skin_matrices().as_slice();
                let dst_bones: &mut Vec<[f32; 16]> = out.get_mut_bone_matrices();
                if dst_bones.capacity() < dst_bones.len() + palette.len() {
                    dst_bones.reserve(palette.len());
                }
                for bm in palette.iter() {
                    dst_bones.push(bm.get_elements());
                }
                base_inst_flags |= PBR_INST_FLAG_SKINNED;
                if skin_ref.get_skinning_mode() == SkinningMode::DualQuaternion {
                    base_inst_flags |= PBR_INST_FLAG_DQS;
                }
                base_pso_variant = PBR_PSO_VARIANT_SKINNED;
            }
            let mut morph_off: u32 = 0;
            if lod_range.has_morphs
                && let Some(node_id) = obj.try_get_node_id()
            {
                let mweights: &[f32] = scene_graph.morph_weights_for_node(node_id);
                if !mweights.is_empty() {
                    morph_off = out.get_morph_weights().len() as u32;
                    let dst_mw: &mut Vec<f32> = out.get_mut_morph_weights();
                    for k in 0..4 {
                        dst_mw.push(mweights.get(k).copied().unwrap_or(0.0));
                    }
                    base_inst_flags |= PBR_INST_FLAG_MORPHED;
                }
            }
            let depth_q16: u16 = ((dist * inv_far).clamp(0.0, 1.0) * 65_535.0).round() as u16;
            let mut q_origin: [f32; 4] = lod_range.bounds_min;
            q_origin[3] = f32::from_bits(obj_idx as u32);
            let mut q_extent: [f32; 4] = lod_range.bounds_extent;
            q_extent[3] = lod_idx as f32;
            if lod_range.sub_range_count == 0 {
                let mat_flags: u32 = out
                    .get_materials()
                    .get(mat_slot as usize)
                    .map_or(0, |m: &GpuMaterialData3D| m.get_flags_volume()[0]);
                let is_alpha_blend: bool = (mat_flags & GPU_MATERIAL_FLAG_ALPHA_BLEND) != 0;
                let mut pso_variant: u8 = base_pso_variant;
                let mut inst_flags: u32 = base_inst_flags;
                let alpha_pass: u8 = if is_alpha_blend {
                    pso_variant = PBR_PSO_VARIANT_ALPHA_BLEND;
                    inst_flags |= PBR_INST_FLAG_ALPHA_BLEND;
                    1
                } else {
                    0
                };
                let sort_key: u64 = pack_pbr_sort_key(
                    alpha_pass,
                    pso_variant,
                    mat_slot,
                    mesh_id as u32,
                    lod_idx as u8,
                    depth_q16,
                );
                let instance: GpuPbrInstance3D = GpuPbrInstance3D::new(
                    model_mat.get_elements(),
                    q_origin,
                    q_extent,
                    [mat_slot, bone_off, morph_off, inst_flags],
                );
                scratch.batcher.get_mut_entries().push(PbrSortEntry3D {
                    sort_key,
                    index_start: lod_range.index_start,
                    index_count: lod_range.index_count,
                    base_vertex: 0,
                    material_index: mat_slot,
                    pso_variant,
                    lod_level: lod_idx as u8,
                    instance,
                });
            } else {
                let sub_mats: &[PbrMaterial] = selected_mesh.get_sub_materials().as_slice();
                let sr_start: usize = lod_range.sub_range_start as usize;
                let sr_end: usize = sr_start
                    .saturating_add(lod_range.sub_range_count as usize)
                    .min(scratch.cached_sub_ranges.len());
                for sr_idx in sr_start..sr_end {
                    let sub_range: CachedPbrSubRange = scratch.cached_sub_ranges[sr_idx];
                    if sub_range.index_count == 0 {
                        continue;
                    }
                    let sub_mat_slot: u32 = if sub_range.mat_slot == 0 {
                        mat_slot
                    } else if let Some(&sub_mat) =
                        sub_mats.get((sub_range.mat_slot as usize).saturating_sub(1))
                    {
                        Self::resolve_fallback_gpu_material(
                            sub_mat,
                            fallback_mat_base,
                            out.get_mut_materials(),
                        )
                    } else {
                        mat_slot
                    };
                    let sub_mat_flags: u32 = out
                        .get_materials()
                        .get(sub_mat_slot as usize)
                        .map_or(0, |m: &GpuMaterialData3D| m.get_flags_volume()[0]);
                    let is_alpha_blend: bool = (sub_mat_flags & GPU_MATERIAL_FLAG_ALPHA_BLEND) != 0;
                    let mut pso_variant: u8 = base_pso_variant;
                    let mut inst_flags: u32 = base_inst_flags;
                    let alpha_pass: u8 = if is_alpha_blend {
                        pso_variant = PBR_PSO_VARIANT_ALPHA_BLEND;
                        inst_flags |= PBR_INST_FLAG_ALPHA_BLEND;
                        1
                    } else {
                        0
                    };
                    let sort_key: u64 = pack_pbr_sort_key(
                        alpha_pass,
                        pso_variant,
                        sub_mat_slot,
                        mesh_id as u32,
                        lod_idx as u8,
                        depth_q16,
                    );
                    let instance: GpuPbrInstance3D = GpuPbrInstance3D::new(
                        model_mat.get_elements(),
                        q_origin,
                        q_extent,
                        [sub_mat_slot, bone_off, morph_off, inst_flags],
                    );
                    scratch.batcher.get_mut_entries().push(PbrSortEntry3D {
                        sort_key,
                        index_start: sub_range.index_start,
                        index_count: sub_range.index_count,
                        base_vertex: 0,
                        material_index: sub_mat_slot,
                        pso_variant,
                        lod_level: lod_idx as u8,
                        instance,
                    });
                }
            }
        }
        if reuse_mats {
            let curr_fallback_hash: u64 =
                Self::hash_gpu_materials(&out.get_materials()[fallback_mat_base..]);
            if curr_fallback_hash != prev_fallback_hash {
                let next_rev: u64 = NEXT_GPU_PBR_MATERIALS_REVISION.fetch_add(1, Ordering::Relaxed);
                scratch.last_emitted_materials_revision = next_rev;
                out.set_materials_revision(next_rev);
            }
        }
        out.set_tables_revision_valid(true);
        let draw_call_count: u32 = {
            let GpuPbrScenePass {
                instances,
                draw_batches,
                ..
            } = out;
            coalesce_pbr_batches_into(&mut scratch.batcher, instances, draw_batches)
        };
        let textures: &[Texture2D3D] = self.get_textures().as_slice();
        let active_ctx_epoch: u64 = Self::gpu_context_epoch();
        if scratch.uploaded_texture_context_epoch != active_ctx_epoch {
            for watermark in scratch.uploaded_texture_min_mip.iter_mut() {
                *watermark = u8::MAX;
            }
            scratch.uploaded_texture_context_epoch = active_ctx_epoch;
        }
        if scratch.uploaded_texture_min_mip.len() < textures.len() {
            scratch
                .uploaded_texture_min_mip
                .resize(textures.len(), u8::MAX);
        }
        for (slot_idx, tex) in textures.iter().enumerate() {
            let mips: &[TextureMipLevel3D] = tex.get_mips().as_slice();
            if mips.is_empty() {
                continue;
            }
            let current_min: u8 = scratch.uploaded_texture_min_mip[slot_idx];
            if current_min == 0 {
                continue;
            }
            let total_mips: u8 = mips.len().min(16) as u8;
            let (target_mip, priority): (u8, StreamPriority) = if current_min == u8::MAX {
                (total_mips.saturating_sub(1), StreamPriority::Critical)
            } else {
                let next_mip: u8 = current_min.saturating_sub(1);
                let prio: StreamPriority = if next_mip > 0 {
                    StreamPriority::VisibleHigh
                } else {
                    StreamPriority::PrefetchMedium
                };
                (next_mip, prio)
            };
            if let Some(mip_data) = mips.get(target_mip as usize) {
                let upload: GpuTextureMipUpload = GpuTextureMipUpload {
                    texture_slot: slot_idx as u32,
                    mip_level: target_mip,
                    total_mip_levels: total_mips,
                    is_srgb: tex.get_color_space() == TextureColorSpace::Srgb,
                    min_lod_clamp: target_mip,
                    width: mip_data.get_width(),
                    height: mip_data.get_height(),
                    rgba8: mip_data.get_pixels().clone(),
                };
                let _: GpuUploadTicket = belt.enqueue_mip_upload(priority, upload);
            }
        }
        let _: usize = belt.drain_mip_uploads_into(out.get_mut_texture_uploads());
        for uploaded in out.get_texture_uploads().iter() {
            let slot_idx: usize = uploaded.get_texture_slot() as usize;
            if let Some(watermark) = scratch.uploaded_texture_min_mip.get_mut(slot_idx) {
                *watermark = (*watermark).min(uploaded.get_mip_level());
            }
        }
        let fog_density: f32 = self.effective_fog_density(quality.get_volumetric_fog());
        let (ambient_strength, exposure_val): (f32, f32) = {
            let Self {
                weather_ambient_strength,
                weather_exposure,
                ..
            } = self;
            (*weather_ambient_strength, *weather_exposure)
        };
        let agx_flag: f32 = if self.get_use_agx_tonemap() { 1.0 } else { 0.0 };
        out.set_target_width(target_width);
        out.set_target_height(target_height);
        out.set_prev_view_proj(prev_vp);
        out.set_view_proj(view_proj_mat.get_elements());
        out.set_camera_pos_exposure([
            cam_pos.get_x(),
            cam_pos.get_y(),
            cam_pos.get_z(),
            exposure_val,
        ]);
        out.set_sun_dir_fog([
            sun_dir.get_x(),
            sun_dir.get_y(),
            sun_dir.get_z(),
            fog_density,
        ]);
        out.set_sun_color_ambient([
            sun_col.get_x(),
            sun_col.get_y(),
            sun_col.get_z(),
            ambient_strength,
        ]);
        out.set_sky_horizon_tod([
            sky_hor.get_x(),
            sky_hor.get_y(),
            sky_hor.get_z(),
            sun.get_time_of_day(),
        ]);
        out.set_sky_zenith_agx([sky_zen.get_x(), sky_zen.get_y(), sky_zen.get_z(), agx_flag]);
        out.set_ibl_sh(ibl_sh);
        out.set_mesh_buffer(Arc::clone(&scratch.cached_mesh_buffer));
        let stats: GpuPbrCullStats = GpuPbrCullStats::new(
            meshlets_tested,
            meshlets_culled,
            lod_counts,
            draw_call_count,
            belt.get_frame_bytes_used(),
            belt.get_frame_time_us_used(),
        );
        out.set_stats(stats);
    }

    /// Returns the process-wide GPU texture context epoch incremented whenever a graphics context is restored and requires PBR mipmap re-upload.
    ///
    /// # Returns
    ///
    /// - `u64` - Current monotonic GPU texture context epoch.
    #[must_use]
    pub fn gpu_context_epoch() -> u64 {
        GPU_PBR_TEXTURE_CONTEXT_EPOCH.load(Ordering::Acquire)
    }

    /// Signals that the active GPU graphics context was lost and restored (for example WebGL2 `webglcontextrestored`), invalidating all resident `World3D` PBR mipmap watermarks so textures re-upload on the next frame.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly incremented GPU texture context epoch.
    pub fn notify_gpu_context_restored() -> u64 {
        GPU_PBR_TEXTURE_CONTEXT_EPOCH
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1)
    }

    /// Populates a recycled `GpuPbrScenePass` in-place with quantized 24-byte PBR geometry, SIMD frustum and meshlet normal-cone culling, 64-bit instanced sorting, LBS/DQS skinning, morph weights, local lights, SH9 IBL, and budget-capped incremental mip uploads with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `(u32, u32)` - Target physical framebuffer `(width, height)`.
    /// - `&RenderQualityConfig` - Active quality settings controlling draw distance, culling, LOD bias, and fog.
    /// - `&mut GpuUploadBelt` - Frame-budgeted GPU staging belt enforcing `<= 4 MiB` and `<= 1.5 ms` ceilings.
    /// - `&mut GpuPbrScenePass` - Recycled PBR scene pass destination populated in-place.
    pub fn build_gpu_pbr_scene_pass_into(
        &mut self,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        belt: &mut GpuUploadBelt,
        out: &mut GpuPbrScenePass,
    ) {
        let (mut pbr_work, mut skin_work): (World3dPbrPassScratch, SkinPaletteScratch3D) = {
            let Self {
                pbr_pass_scratch,
                skin_scratch,
                ..
            } = self;
            (take(pbr_pass_scratch), take(skin_scratch))
        };
        self.populate_gpu_pbr_scene_pass_with_scratch(
            viewport,
            quality,
            belt,
            (&mut pbr_work, &mut skin_work),
            out,
            false,
        );
        let Self {
            pbr_pass_scratch,
            skin_scratch,
            ..
        } = self;
        *pbr_pass_scratch = pbr_work;
        *skin_scratch = skin_work;
    }

    /// Populates `out` using the flat 4-lane frustum culling loop directly so tests can verify bit-exact parity against `ObjectBvh4`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world reference.
    /// - `(u32, u32)` - Target physical framebuffer `(width, height)`.
    /// - `&RenderQualityConfig` - Active quality settings controlling draw distance, culling, LOD bias, and fog.
    /// - `&mut GpuUploadBelt` - Frame-budgeted GPU staging belt.
    /// - `&mut GpuPbrScenePass` - Destination PBR scene pass populated via flat culling.
    #[cfg(test)]
    pub(crate) fn build_gpu_pbr_scene_pass_flat_into(
        &mut self,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        belt: &mut GpuUploadBelt,
        out: &mut GpuPbrScenePass,
    ) {
        let (mut pbr_work, mut skin_work): (World3dPbrPassScratch, SkinPaletteScratch3D) = {
            let Self {
                pbr_pass_scratch,
                skin_scratch,
                ..
            } = self;
            (take(pbr_pass_scratch), take(skin_scratch))
        };
        self.populate_gpu_pbr_scene_pass_with_scratch(
            viewport,
            quality,
            belt,
            (&mut pbr_work, &mut skin_work),
            out,
            true,
        );
        let Self {
            pbr_pass_scratch,
            skin_scratch,
            ..
        } = self;
        *pbr_pass_scratch = pbr_work;
        *skin_scratch = skin_work;
    }

    /// Builds a hardware GPU 3D scene pass by frustum-culling visible objects and grouping instanced transforms by `mesh_id` with zero `Vec<Vec<_>>` allocations and O(1) dynamic pose lookup.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `&DoubleBufferedSnapshot<World3DSnapshot>` - Double-buffered dynamic object and camera snapshots.
    /// - `f32` - Render interpolation alpha in `[0.0, 1.0]`.
    /// - `(u32, u32)` - Target physical framebuffer `(width, height)`.
    /// - `&RenderQualityConfig` - Active quality settings controlling draw distance, culling, and fog.
    /// - `(&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)])` - Cached static mesh buffer and per-mesh `(vertex_start, vertex_count)` ranges.
    ///
    /// # Returns
    ///
    /// - `GpuWorld3dScenePass` - Hardware instanced 3D scene pass descriptor ready for Metal, GLES3, D3D11, or WebGL2.
    #[must_use]
    pub fn build_gpu_scene_pass(
        &self,
        snapshots: &DoubleBufferedSnapshot<World3DSnapshot>,
        alpha: f32,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        mesh_cache: (&Arc<GpuWorld3dMeshBuffer>, &[(u32, u32)]),
    ) -> GpuWorld3dScenePass {
        let mut out: GpuWorld3dScenePass = GpuWorld3dScenePass::default();
        let used_tls: bool = WORLD3D_GPU_PASS_SCRATCH
            .try_with(|cell: &RefCell<World3dGpuPassScratch>| -> bool {
                if let Ok(mut scratch) = cell.try_borrow_mut() {
                    self.populate_gpu_scene_pass_with_scratch(
                        snapshots,
                        alpha,
                        viewport,
                        quality,
                        mesh_cache,
                        (&mut scratch, &mut out),
                    );
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if !used_tls {
            let mut local_scratch: World3dGpuPassScratch = World3dGpuPassScratch::default();
            self.populate_gpu_scene_pass_with_scratch(
                snapshots,
                alpha,
                viewport,
                quality,
                mesh_cache,
                (&mut local_scratch, &mut out),
            );
        }
        out
    }
}

/// Perspective and Orthographic projection matrix builders for `SceneCamera3D`.
impl SceneCamera3D {
    /// Builds a `SceneCamera3D` from an imported glTF/Blender `ImportedCamera3D` and node world pose.
    ///
    /// # Arguments
    ///
    /// - `&ImportedCamera3D` - Imported camera parameters.
    /// - `Option<u32>` - Optional owning scene-graph node index.
    /// - `Vec3` - World-space camera eye position.
    /// - `Quat` - World-space camera orientation quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed multi-camera entry.
    #[must_use]
    pub fn from_imported(
        imported: &ImportedCamera3D,
        node_id: Option<u32>,
        position: Vec3,
        rotation: Quat,
    ) -> Self {
        Self {
            name: imported.get_name().clone(),
            node_id,
            position,
            rotation: rotation.normalize(),
            projection: imported.get_projection(),
        }
    }

    /// Returns the unit world-space forward direction along glTF local `-Z`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit forward vector.
    #[must_use]
    pub fn forward(&self) -> Vec3 {
        self.get_rotation()
            .rotate_vec3(Vec3::new(0.0, 0.0, -1.0))
            .normalize()
    }

    /// Returns the unit world-space right direction along glTF local `+X`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit right vector.
    #[must_use]
    pub fn right(&self) -> Vec3 {
        self.get_rotation()
            .rotate_vec3(Vec3::new(1.0, 0.0, 0.0))
            .normalize()
    }

    /// Returns the unit world-space up direction along glTF local `+Y`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit up vector.
    #[must_use]
    pub fn up(&self) -> Vec3 {
        self.get_rotation()
            .rotate_vec3(Vec3::new(0.0, 1.0, 0.0))
            .normalize()
    }

    /// Returns `true` when this camera uses orthographic projection.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether projection is orthographic.
    #[must_use]
    pub fn is_orthographic(&self) -> bool {
        matches!(
            self.get_projection(),
            GltfCameraProjection::Orthographic { .. }
        )
    }

    /// Computes the combined `projection * view` matrix supporting both Perspective and Orthographic projections.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene camera reference.
    /// - `f32` - Active viewport aspect ratio `width / height`.
    ///
    /// # Returns
    ///
    /// - `Mat4` - Combined view-projection matrix.
    #[must_use]
    pub fn view_projection(&self, viewport_aspect: f32) -> Mat4 {
        let pos: Vec3 = self.get_position();
        let view: Mat4 = Mat4::look_at(pos, pos.add(self.forward()), self.up());
        let proj: Mat4 = match self.get_projection() {
            GltfCameraProjection::Perspective {
                yfov_rad,
                aspect_ratio,
                znear,
                zfar,
            } => Mat4::perspective(
                yfov_rad.clamp(0.15, 2.6),
                aspect_ratio.unwrap_or(viewport_aspect).max(0.1),
                znear.max(0.02),
                zfar.unwrap_or(480.0).max(znear + 1.0),
            ),
            GltfCameraProjection::Orthographic {
                xmag,
                ymag,
                znear,
                zfar,
            } => Mat4::orthographic_mag(xmag, ymag, znear.max(0.01), zfar.max(znear + 1.0)),
        };
        proj.mul(view)
    }

    /// Projects this scene camera to a compatible `Camera3D` for primary viewport synchronization.
    ///
    /// # Returns
    ///
    /// - `Camera3D` - Equivalent perspective viewport camera descriptor.
    #[must_use]
    pub fn to_camera3d(&self) -> Camera3D {
        let fwd: Vec3 = self.forward();
        let yaw_val: f32 = fwd.get_z().atan2(fwd.get_x());
        let pitch_val: f32 = fwd.get_y().clamp(-0.98, 0.98).asin();
        let (fov_deg, near_val, far_val): (f32, f32, f32) = match self.get_projection() {
            GltfCameraProjection::Perspective {
                yfov_rad,
                znear,
                zfar,
                ..
            } => (
                yfov_rad.to_degrees().clamp(12.0, 120.0),
                znear.max(0.05),
                zfar.unwrap_or(480.0).max(10.0),
            ),
            GltfCameraProjection::Orthographic { znear, zfar, .. } => {
                (45.0, znear.max(0.05), zfar.max(10.0))
            }
        };
        let mut cam: Camera3D = Camera3D::default();
        cam.set_position(self.get_position());
        cam.set_yaw(yaw_val);
        cam.set_pitch(pitch_val);
        cam.set_fov_deg(fov_deg);
        cam.set_near(near_val);
        cam.set_far(far_val);
        cam
    }
}
