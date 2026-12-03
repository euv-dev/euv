use super::*;

/// Default identity `Transform3D`.
impl Default for Transform3D {
    /// Returns identity transform at origin with unit scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity `Transform3D`.
    fn default() -> Self {
        Self {
            position: Vec3::zero(),
            yaw_rad: 0.0,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            scale: Vec3::splat(1.0),
        }
    }
}

/// Matrix and point transformation helpers for `Transform3D`.
impl Transform3D {
    /// Constructs a `Transform3D` from position, Y-axis yaw, and non-uniform scale.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space translation.
    /// - `f32` - Horizontal Y-axis yaw rotation in radians.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed 3D transform.
    #[must_use]
    pub const fn new(position: Vec3, yaw_rad: f32, scale: Vec3) -> Self {
        Self {
            position,
            yaw_rad,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            scale,
        }
    }

    /// Returns a copy of this transform with full yaw, pitch, and roll Euler rotation in radians.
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
        self.set_yaw_rad(yaw_rad);
        self.set_pitch_rad(pitch_rad);
        self.set_roll_rad(roll_rad);
        self
    }

    /// Linearly interpolates position, Euler angles, and scale between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start transform.
    /// - `Self` - End transform.
    /// - `f32` - Interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated transform.
    #[must_use]
    pub fn lerp(self, other: Self, blend_factor: f32) -> Self {
        let entry_index: f32 = blend_factor.clamp(0.0, 1.0);
        Self {
            position: self.get_position().lerp(other.get_position(), entry_index),
            yaw_rad: self.get_yaw_rad() + (other.get_yaw_rad() - self.get_yaw_rad()) * entry_index,
            pitch_rad: self.get_pitch_rad()
                + (other.get_pitch_rad() - self.get_pitch_rad()) * entry_index,
            roll_rad: self.get_roll_rad()
                + (other.get_roll_rad() - self.get_roll_rad()) * entry_index,
            scale: self.get_scale().lerp(other.get_scale(), entry_index),
        }
    }

    /// Interpolates position, scale, and shortest-arc Euler angles between `self` and `other` for render-time snapshot blending.
    ///
    /// # Arguments
    ///
    /// - `Self` - Previous fixed-step transform.
    /// - `Self` - Current fixed-step transform.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Shortest-arc interpolated transform.
    #[must_use]
    pub fn lerp_shortest_angle(self, other: Self, blend_factor: f32) -> Self {
        let entry_index: f32 = blend_factor.clamp(0.0, 1.0);
        Self {
            position: self.get_position().lerp(other.get_position(), entry_index),
            yaw_rad: Self::lerp_angle_rad(self.get_yaw_rad(), other.get_yaw_rad(), entry_index),
            pitch_rad: Self::lerp_angle_rad(
                self.get_pitch_rad(),
                other.get_pitch_rad(),
                entry_index,
            ),
            roll_rad: Self::lerp_angle_rad(self.get_roll_rad(), other.get_roll_rad(), entry_index),
            scale: self.get_scale().lerp(other.get_scale(), entry_index),
        }
    }

    /// Interpolates two angles along the shortest signed angular arc in radians.
    ///
    /// # Arguments
    ///
    /// - `f32` - Starting angle in radians.
    /// - `f32` - Target angle in radians.
    /// - `f32` - Clamped interpolation weight in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Interpolated angle in radians.
    #[must_use]
    fn lerp_angle_rad(alpha_val: f32, blue_val: f32, entry_index: f32) -> f32 {
        let diff: f32 = blue_val - alpha_val;
        let raw: f32 = diff - (diff / TAU).floor() * TAU;
        let delta: f32 = if raw > PI { raw - TAU } else { raw };
        alpha_val + delta * entry_index
    }

    /// Converts this TRS transform into a column-major `Mat4`.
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
        Mat4::from_trs_euler(
            self.get_position(),
            self.get_yaw_rad(),
            self.get_pitch_rad(),
            self.get_roll_rad(),
            self.get_scale(),
        )
    }

    /// Computes the exact analytical inverse TRS matrix (`S^-1 * R^T * T^-1`) for object-space raytracing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    ///
    /// # Returns
    ///
    /// - `Mat4` - Inverse model matrix mapping world space back to local object space.
    #[must_use]
    pub fn to_inv_mat4(&self) -> Mat4 {
        Mat4::inverse_trs_euler(
            self.get_position(),
            self.get_yaw_rad(),
            self.get_pitch_rad(),
            self.get_roll_rad(),
            self.get_scale(),
        )
    }

    /// Precomputes the inverse-transpose 3x3 normal basis `[col_x, col_y, col_z]` once per object.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transform reference.
    ///
    /// # Returns
    ///
    /// - `[Vec3; 3]` - Inverse-transpose 3x3 normal basis columns.
    #[must_use]
    pub fn normal_mat3(&self) -> [Vec3; 3] {
        Mat4::normal_basis_from_euler_scale(
            self.get_yaw_rad(),
            self.get_pitch_rad(),
            self.get_roll_rad(),
            self.get_scale(),
        )
    }

    /// Rotates vector `v` by this transform's `(yaw, pitch, roll)` Euler orientation.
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
        let pitch: f32 = self.get_pitch_rad();
        let roll: f32 = self.get_roll_rad();
        let yaw: f32 = self.get_yaw_rad();
        let (cy, sy): (f32, f32) = (yaw.cos(), yaw.sin());
        if pitch.abs() < 1e-6 && roll.abs() < 1e-6 {
            return Vec3::new(
                vec_value.get_x() * cy + vec_value.get_z() * sy,
                vec_value.get_y(),
                -vec_value.get_x() * sy + vec_value.get_z() * cy,
            );
        }
        let (cr, sr): (f32, f32) = (roll.cos(), roll.sin());
        let x1: f32 = vec_value.get_x() * cr - vec_value.get_y() * sr;
        let y1: f32 = vec_value.get_x() * sr + vec_value.get_y() * cr;
        let z1: f32 = vec_value.get_z();
        let (cp, sp): (f32, f32) = (pitch.cos(), pitch.sin());
        let x2: f32 = x1;
        let y2: f32 = y1 * cp - z1 * sp;
        let z2: f32 = y1 * sp + z1 * cp;
        Vec3::new(x2 * cy + z2 * sy, y2, -x2 * sy + z2 * cy)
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
}

/// Conversion helpers for `CameraMode3D`.
impl CameraMode3D {
    /// Converts a numeric mode index (`0..=5`) into a typed `CameraMode3D`.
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
            _ => Self::Chase,
        }
    }

    /// Converts this `CameraMode3D` into its stable numeric index (`0..=5`).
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
            spin_speed: 0.0,
            is_dynamic: false,
        }
    }

    /// Sets the world-space transform for the spawned object.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `Transform3D` - World-space transform.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_transform(mut self, transform: Transform3D) -> Self {
        self.set_transform(transform);
        self
    }

    /// Sets the PBR surface material override for the spawned object.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `PbrMaterial` - PBR material.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_material(mut self, material: PbrMaterial) -> Self {
        self.set_material(material);
        self
    }

    /// Sets whether this object casts BVH shadows and appears in reflections.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `bool` - Ray-trace caster toggle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_ray_trace(mut self, ray_trace_caster: bool) -> Self {
        self.set_ray_trace_caster(ray_trace_caster);
        self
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

    /// Explicitly marks whether this object belongs in the incrementally refitted dynamic BVH.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `bool` - Dynamic caster flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_dynamic(mut self, is_dynamic: bool) -> Self {
        self.set_is_dynamic(is_dynamic);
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

    /// Sets the placement transform for the imported model.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `Transform3D` - Placement transform.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_transform(mut self, transform: Transform3D) -> Self {
        self.set_transform(transform);
        self
    }

    /// Sets the fallback PBR material when source omits material metadata.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base descriptor.
    /// - `PbrMaterial` - Fallback PBR material.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated descriptor.
    #[must_use]
    pub fn with_material(mut self, fallback_material: PbrMaterial) -> Self {
        self.set_fallback_material(fallback_material);
        self
    }

    /// Sets continuous Y-axis turntable spin speed in radians per second.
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
        self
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
                color: Vec3::new(0.52, 0.68, 1.22),
                sky_zenith: Vec3::new(0.012, 0.022, 0.068),
                sky_horizon: Vec3::new(0.068, 0.115, 0.235),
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
            mesh_library: Vec::new(),
            objects: Vec::new(),
            camera: Camera3D::default(),
            sun: DirectionalLight3D::default(),
            bvh: Bvh3D::default(),
            dynamic_bvh: Bvh3D::default(),
            mesh_local_bvhs: Vec::new(),
            dynamic_instances: Vec::new(),
            bvh_dirty: true,
            dynamic_bvh_dirty: true,
            dynamic_topology_dirty: true,
            static_bvh_rebuilds: 0,
            dynamic_bvh_refits: 0,
            dynamic_bvh_rebuilds: 0,
            world_revision: 1,
            dynamic_tris_scratch: Vec::new(),
            chunk_size: 64.0,
            player_vehicle_index: None,
            imported_model_count: 0,
            camera_mode: 0,
            camera_orbit_rad: 0.4,
            point_lights: Vec::new(),
            spot_lights: Vec::new(),
            niagara: NiagaraSystem3D::default(),
            atmosphere_preset: 0,
            traffic_vehicles: Vec::new(),
            world_time_secs: 0.0,
        }
    }
}

/// Open-world construction, model importing, BVH rebuild, and live vehicle/camera simulation for `World3D`.
impl World3D {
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
            spin_speed: 0.0,
            is_dynamic: false,
            teleport_epoch: 0,
        });
        if ray_trace_caster {
            self.set_bvh_dirty(true);
        }
        self.bump_world_revision();
        idx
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
            let Some(mesh) = chain.get_levels().first() else {
                continue;
            };
            let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
            let model_m: Mat4 = obj.get_transform().to_mat4();
            let mat: PbrMaterial = obj.get_material();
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
        if self.get_bvh_dirty() {
            let mut static_tris: Vec<BvhTriangle> = Vec::new();
            Self::collect_caster_triangles(
                self.get_objects().as_slice(),
                self.get_mesh_library().as_slice(),
                false,
                &mut static_tris,
            );
            self.set_bvh(Bvh3D::build(static_tris));
            self.set_bvh_dirty(false);
            let next_static: u64 = self.get_static_bvh_rebuilds().saturating_add(1);
            self.set_static_bvh_rebuilds(next_static);
        }
        if self.get_dynamic_bvh_dirty() {
            let topology_dirty: bool = self.get_dynamic_topology_dirty();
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
            if dynamic_tris_scratch.is_empty() {
                dynamic_bvh.rebuild_in_place(&[]);
            } else if !topology_dirty
                && dynamic_bvh.refit_from_source(dynamic_tris_scratch.as_slice())
            {
                let check_degraded: bool = ((*dynamic_bvh_refits + 1) & 15) == 0;
                if check_degraded && dynamic_bvh.needs_rebuild_after_refit(3.5) {
                    dynamic_bvh.rebuild_in_place(dynamic_tris_scratch.as_slice());
                    *dynamic_bvh_rebuilds = dynamic_bvh_rebuilds.saturating_add(1);
                } else {
                    *dynamic_bvh_refits = dynamic_bvh_refits.saturating_add(1);
                }
            } else {
                dynamic_bvh.rebuild_in_place(dynamic_tris_scratch.as_slice());
                *dynamic_bvh_rebuilds = dynamic_bvh_rebuilds.saturating_add(1);
            }
            *dynamic_bvh_dirty = false;
            *dynamic_topology_dirty = false;
        }
        self.sync_dynamic_ray_instances();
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
            ..
        } = self;
        if mesh_local_bvhs.len() < mesh_library.len() {
            mesh_local_bvhs.resize_with(mesh_library.len(), || None);
        }
        dynamic_instances.clear();
        for (obj_idx, obj) in objects.iter().enumerate() {
            if !obj.get_ray_trace_caster() || !obj.get_is_dynamic() {
                continue;
            }
            let mesh_id: usize = obj.get_mesh_id();
            let Some(chain) = mesh_library.get(mesh_id) else {
                continue;
            };
            let Some(mesh) = chain.get_levels().first() else {
                continue;
            };
            if mesh_local_bvhs[mesh_id].is_none() {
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
                mesh_local_bvhs[mesh_id] = Some(Bvh3D::build(local_tris));
            }
            let transform_val: Transform3D = obj.get_transform();
            dynamic_instances.push(DynamicRayInstance {
                obj_idx,
                mesh_id,
                world_bounds: obj.get_world_bounds(),
                inv_model: transform_val.to_inv_mat4(),
                normal_basis: transform_val.normal_mat3(),
                material: obj.get_material(),
            });
        }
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
            dynamic_instances, ..
        } = self;
        for inst in dynamic_instances.iter_mut() {
            if inst.obj_idx == obj_idx {
                inst.world_bounds = world_bounds;
                inst.inv_model = transform.to_inv_mat4();
                inst.normal_basis = transform.normal_mat3();
                return;
            }
        }
    }

    /// Traces a shadow ray against object-space dynamic instances via inverse interpolated `Mat4` with zero dynamic BVH rebuilds.
    ///
    /// # Arguments
    ///
    /// - `&[DynamicRayInstance]` - Active dynamic raytracing instances.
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
        instances: &[DynamicRayInstance],
        local_bvhs: &[Option<Bvh3D>],
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
        dyn_cache: &mut u32,
    ) -> bool {
        let (origin, dir, inv_dir): (Vec3, Vec3, Vec3) = ray;
        let (t_min, t_max): (f32, f32) = bounds;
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
    /// - `&[DynamicRayInstance]` - Active object-space dynamic instances.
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
        instances: &[DynamicRayInstance],
        local_bvhs: &[Option<Bvh3D>],
        pkt: &RayPacket4,
        active_mask: u8,
        bounds: (f32, f32),
        caches: (&mut u32, &mut u32),
    ) -> u8 {
        let (t_min, t_max): (f32, f32) = bounds;
        let (static_cache, dyn_cache): (&mut u32, &mut u32) = caches;
        let mut occluded: u8 =
            static_bvh.trace_any_shadow_packet4(pkt, active_mask, t_min, t_max, static_cache);
        let mut rem: u8 = active_mask & !occluded;
        if rem == 0 || instances.is_empty() {
            return occluded;
        }
        for inst in instances.iter() {
            let Some(Some(local_bvh)) = local_bvhs.get(inst.mesh_id) else {
                continue;
            };
            let mut hit_box_mask: u8 = 0;
            let mut check: u8 = rem;
            while check != 0 {
                let red_val: usize = check.trailing_zeros() as usize;
                check &= check - 1;
                let orig_r: Vec3 = Vec3::new(pkt.ox[red_val], pkt.oy[red_val], pkt.oz[red_val]);
                let inv_r: Vec3 = Vec3::new(pkt.ix[red_val], pkt.iy[red_val], pkt.iz[red_val]);
                if inst
                    .world_bounds
                    .intersect_ray_near(orig_r, inv_r, t_min, t_max)
                    .is_finite()
                {
                    hit_box_mask |= 1_u8 << red_val;
                }
            }
            if hit_box_mask == 0 {
                continue;
            }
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
            let dyn_occ: u8 = local_bvh.trace_any_shadow_packet4(
                &local_pkt,
                hit_box_mask,
                t_min,
                t_max,
                dyn_cache,
            );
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
    /// - `&[DynamicRayInstance]` - Active dynamic raytracing instances.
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
        instances: &[DynamicRayInstance],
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
        if !instances.is_empty() {
            return Self::trace_any_shadow_dynamic_instances(
                instances, local_bvhs, ray, bounds, dyn_cache,
            );
        }
        false
    }

    /// Traces a reflection/GI ray across static BVH and object-space inverse-interpolated dynamic instances, returning `(distance, world_normal, material)`.
    ///
    /// # Arguments
    ///
    /// - `&Bvh3D` - Static world BVH.
    /// - `&[DynamicRayInstance]` - Active object-space dynamic instances.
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
        instances: &[DynamicRayInstance],
        local_bvhs: &[Option<Bvh3D>],
        ray: (Vec3, Vec3, Vec3),
        bounds: (f32, f32),
    ) -> Option<(f32, Vec3, PbrMaterial)> {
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
    /// - `&[DynamicRayInstance]` - Active object-space dynamic instances.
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
        instances: &[DynamicRayInstance],
        local_bvhs: &[Option<Bvh3D>],
        pkt: &RayPacket4,
        active_mask: u8,
        bounds: (f32, f32),
    ) -> [Option<(f32, Vec3, PbrMaterial)>; 4] {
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
        for inst in instances.iter() {
            let Some(Some(local_bvh)) = local_bvhs.get(inst.mesh_id) else {
                continue;
            };
            let mut hit_box_mask: u8 = 0;
            let mut check: u8 = active_mask;
            while check != 0 {
                let radius_val: usize = check.trailing_zeros() as usize;
                check &= check - 1;
                if inst
                    .world_bounds
                    .intersect_ray_near(
                        Vec3::new(pkt.ox[radius_val], pkt.oy[radius_val], pkt.oz[radius_val]),
                        Vec3::new(pkt.ix[radius_val], pkt.iy[radius_val], pkt.iz[radius_val]),
                        t_min,
                        best_t[radius_val],
                    )
                    .is_finite()
                {
                    hit_box_mask |= 1_u8 << radius_val;
                }
            }
            if hit_box_mask == 0 {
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
            mesh_local_bvhs,
            ..
        } = self;
        let mut scale_factor: u32 = u32::MAX;
        let mut dc: u32 = u32::MAX;
        Self::trace_any_shadow_with_instances(
            bvh,
            dynamic_instances.as_slice(),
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
            mesh_local_bvhs,
            ..
        } = self;
        let raw: [Option<(f32, Vec3, PbrMaterial)>; 4] = Self::trace_closest_packet4_with_instances(
            bvh,
            dynamic_instances.as_slice(),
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
            mesh_local_bvhs,
            ..
        } = self;
        let (blend_factor, normal, material): (f32, Vec3, PbrMaterial) =
            Self::trace_closest_with_instances(
                bvh,
                dynamic_instances.as_slice(),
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

    /// Builds a GTA-inspired open-world neon downtown city with reflective wet asphalt, glass towers, and a drivable sports car.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated open-world 3D city ready for real-time PBR + Ray Tracing.
    #[must_use]
    pub fn create_open_world_city() -> Self {
        let mut world: Self = Self::default();
        let island_w: f32 = CITY_ISLAND_HALF_X * 2.0;
        let island_d: f32 = CITY_ISLAND_Z_MAX - CITY_ISLAND_Z_MIN;
        let island_z_center: f32 = (CITY_ISLAND_Z_MIN + CITY_ISLAND_Z_MAX) * 0.5;
        let asphalt_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E131C), 0.08, 0.24, 0.62)
            .with_surface_detail(SurfaceDetailMode::RoadSurface);
        let road_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::ground_plane(
            "wet_asphalt_boulevard",
            island_w,
            island_d,
            24,
            asphalt_mat,
        )));
        let _: usize = world.spawn_object(
            "city_ground",
            road_mesh,
            Transform3D::new(Vec3::new(0.0, 0.0, island_z_center), 0.0, Vec3::splat(1.0)),
            asphalt_mat,
            false,
        );
        let ocean_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x063846), 0.05, 0.06, 0.86)
            .with_surface_detail(SurfaceDetailMode::OceanWater);
        let ocean_mesh: usize =
            world.register_mesh(MeshLodChain::from_mesh(Mesh3D::coastal_ocean_ring(
                CITY_OCEAN_MESH_NAME,
                CITY_OCEAN_SPAN_M,
                CITY_ISLAND_HALF_X,
                island_d * 0.5,
                24,
                ocean_mat,
            )));
        let _: usize = world.spawn_object(
            CITY_OCEAN_MESH_NAME,
            ocean_mesh,
            Transform3D::new(
                Vec3::new(0.0, CITY_OCEAN_SURFACE_Y, island_z_center),
                0.0,
                Vec3::splat(1.0),
            ),
            ocean_mat,
            false,
        );
        let stud_mat: PbrMaterial = PbrMaterial::neon(Color::hex(0xFBBF24), 0.90);
        let stud_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            "lane_stripe",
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
                    Vec3::new(0.0, 0.008, (iz as f32) * 12.0),
                    0.0,
                    Vec3::splat(1.0),
                ),
                stud_mat,
                false,
            );
        }
        let tower_unit: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            "city_skyscraper",
            1.0,
            1.0,
            1.0,
            true,
            PbrMaterial::default(),
        )));
        let neon_unit: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            "neon_sign",
            1.0,
            1.0,
            1.0,
            true,
            PbrMaterial::neon(Color::hex(0x38BDF8), 1.8),
        )));
        let tower_palettes: [PbrMaterial; 4] = [
            PbrMaterial::pbr(Color::hex(0x1E293B), 0.72, 0.16, 0.65)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            PbrMaterial::pbr(Color::hex(0x334155), 0.55, 0.24, 0.45)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            PbrMaterial::pbr(Color::hex(0x0F172A), 0.85, 0.10, 0.78)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            PbrMaterial::pbr(Color::hex(0x475569), 0.40, 0.35, 0.35)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        ];
        let neon_colors: [Color; 4] = [
            Color::hex(0x38BDF8),
            Color::hex(0xF43F5E),
            Color::hex(0xA855F7),
            Color::hex(0x34D399),
        ];
        let mut idx_counter: usize = 0;
        for side in [-1.0_f32, 1.0_f32] {
            for row in -4..=4 {
                let pos_z: f32 = (row as f32) * 20.0 - 12.0;
                let pos_x: f32 = side * (16.5 + ((idx_counter % 3) as f32) * 3.0);
                let height_val: f32 = 16.0 + ((idx_counter * 7) % 5) as f32 * 8.5;
                let width_val: f32 = 9.0 + ((idx_counter % 2) as f32) * 3.0;
                let mat: PbrMaterial = tower_palettes[idx_counter % tower_palettes.len()];
                let _: usize = world.spawn_object(
                    &format!("tower_{idx_counter}"),
                    tower_unit,
                    Transform3D::new(
                        Vec3::new(pos_x, 0.0, pos_z),
                        0.0,
                        Vec3::new(width_val, height_val, 11.0),
                    ),
                    mat,
                    true,
                );
                let neon_mat: PbrMaterial =
                    PbrMaterial::neon(neon_colors[idx_counter % neon_colors.len()], 1.9);
                let _: usize = world.spawn_object(
                    &format!("crown_{idx_counter}"),
                    neon_unit,
                    Transform3D::new(
                        Vec3::new(
                            pos_x - side * (width_val * 0.5 + 0.28),
                            height_val * 0.72,
                            pos_z,
                        ),
                        0.0,
                        Vec3::new(0.36, 1.4, 8.2),
                    ),
                    neon_mat,
                    true,
                );
                if idx_counter.is_multiple_of(2) {
                    let awning_mat: PbrMaterial =
                        PbrMaterial::pbr(Color::hex(0x111827), 0.72, 0.22, 0.45);
                    let _: usize = world.spawn_object(
                        &format!("awning_{idx_counter}"),
                        tower_unit,
                        Transform3D::new(
                            Vec3::new(pos_x - side * (width_val * 0.5 + 0.65), 3.45, pos_z),
                            0.0,
                            Vec3::new(1.35, 0.28, 9.6),
                        ),
                        awning_mat,
                        false,
                    );
                    let sign_mat: PbrMaterial =
                        PbrMaterial::neon(neon_colors[(idx_counter + 1) % neon_colors.len()], 2.4);
                    let _: usize = world.spawn_object(
                        &format!("blade_sign_{idx_counter}"),
                        neon_unit,
                        Transform3D::new(
                            Vec3::new(pos_x - side * (width_val * 0.5 + 0.72), 7.2, pos_z + 2.4),
                            0.0,
                            Vec3::new(0.24, 5.2, 1.35),
                        ),
                        sign_mat,
                        false,
                    );
                }
                if height_val >= 28.0 {
                    let spire_mat: PbrMaterial =
                        PbrMaterial::pbr(Color::hex(0x1E293B), 0.85, 0.14, 0.75);
                    let _: usize = world.spawn_object(
                        &format!("penthouse_{idx_counter}"),
                        tower_unit,
                        Transform3D::new(
                            Vec3::new(pos_x, height_val, pos_z),
                            0.0,
                            Vec3::new(width_val * 0.52, 4.2, 5.8),
                        ),
                        spire_mat,
                        false,
                    );
                    let _: usize = world.spawn_object(
                        &format!("spire_{idx_counter}"),
                        neon_unit,
                        Transform3D::new(
                            Vec3::new(pos_x, height_val + 4.2, pos_z),
                            0.0,
                            Vec3::new(0.45, 7.5, 0.45),
                        ),
                        neon_mat,
                        false,
                    );
                }
                idx_counter += 1;
            }
        }
        let palm_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::palm_tree(
            CITY_PALM_MESH_NAME,
        )));
        let palm_bark_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x4E392B), 0.88);
        let palm_z_positions: [f32; 6] = [1.0, -15.0, -31.0, -47.0, -63.0, -79.0];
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
                        Vec3::new(side_sign * 11.45, 0.0, palm_z + (side_idx as f32) * 4.5),
                        yaw_palm,
                        Vec3::splat(scale_palm),
                    ),
                    palm_bark_mat,
                    false,
                );
            }
        }
        let skyline_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0B1120), 0.65, 0.22, 0.48)
            .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade);
        let skyline_specs: [(f32, f32, f32, f32); 6] = [
            (-38.0, -95.0, 13.0, 52.0),
            (-24.0, -96.0, 12.0, 62.0),
            (24.0, -96.0, 12.0, 60.0),
            (38.0, -95.0, 13.0, 54.0),
            (-38.0, -46.0, 13.0, 48.0),
            (38.0, -46.0, 13.0, 50.0),
        ];
        for (sky_idx, &(sx, sz, sw, sh)) in skyline_specs.iter().enumerate() {
            let _: usize = world.spawn_object(
                &format!("{CITY_SKYLINE_MESH_NAME}_{sky_idx}"),
                tower_unit,
                Transform3D::new(Vec3::new(sx, 0.0, sz), 0.0, Vec3::new(sw, sh, 12.0)),
                skyline_mat,
                false,
            );
        }
        let seawall_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x334155), 0.14, 0.62, 0.18);
        let seawall_specs: [(f32, f32, f32, f32); 4] = [
            (0.0, CITY_ISLAND_Z_MIN + 0.75, island_w, 1.5),
            (0.0, CITY_ISLAND_Z_MAX - 0.75, island_w, 1.5),
            (-CITY_ISLAND_HALF_X + 0.75, island_z_center, 1.5, island_d),
            (CITY_ISLAND_HALF_X - 0.75, island_z_center, 1.5, island_d),
        ];
        for (wall_idx, &(wx, wz, ww, wd)) in seawall_specs.iter().enumerate() {
            let _: usize = world.spawn_object(
                &format!("{CITY_SEAWALL_MESH_NAME}_{wall_idx}"),
                tower_unit,
                Transform3D::new(Vec3::new(wx, -1.25, wz), 0.0, Vec3::new(ww, 1.51, wd)),
                seawall_mat,
                true,
            );
        }
        let arch_frame_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0F172A), 0.82, 0.18, 0.60);
        for (arch_idx, &arch_z) in [-22.0_f32, -58.0_f32, -92.0_f32].iter().enumerate() {
            let arch_neon: PbrMaterial =
                PbrMaterial::neon(neon_colors[arch_idx % neon_colors.len()], 2.1);
            let _: usize = world.spawn_object(
                &format!("arch_beam_{arch_idx}"),
                tower_unit,
                Transform3D::new(
                    Vec3::new(0.0, 13.4, arch_z),
                    0.0,
                    Vec3::new(22.4, 0.58, 0.72),
                ),
                arch_frame_mat,
                false,
            );
            let _: usize = world.spawn_object(
                &format!("arch_glow_{arch_idx}"),
                neon_unit,
                Transform3D::new(
                    Vec3::new(0.0, 13.08, arch_z),
                    0.0,
                    Vec3::new(20.6, 0.24, 0.34),
                ),
                arch_neon,
                false,
            );
            for side in [-1.0_f32, 1.0_f32] {
                let _: usize = world.spawn_object(
                    &format!("arch_pillar_{arch_idx}_{}", if side < 0.0 { 0 } else { 1 }),
                    tower_unit,
                    Transform3D::new(
                        Vec3::new(side * 10.9, 0.0, arch_z),
                        0.0,
                        Vec3::new(0.58, 13.6, 0.68),
                    ),
                    arch_frame_mat,
                    false,
                );
            }
        }
        let car_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xDC143C), 0.86, 0.11, 0.76);
        let car_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::sports_car(
            "hero_gt", car_mat,
        )));
        let car_idx: usize = world.spawn_object(
            "player_gt_car",
            car_mesh,
            Transform3D::new(Vec3::new(0.0, 0.0, 6.0), 0.0, Vec3::splat(1.1)),
            car_mat,
            true,
        );
        let _: bool = world.set_object_dynamic(car_idx, true);
        world.set_player_vehicle_index(Some(car_idx));
        let _: usize = world.add_point_light(PointLight3D::new(
            Vec3::new(0.0, 0.95, 9.2),
            Color::hex(0xFF1744),
            1.85,
            8.5,
        ));
        let traffic_specs: [(f32, f32, f32, f32, Color); 4] = [
            (-5.6, -16.0, PI, 11.5, Color::hex(0x38BDF8)),
            (-5.6, -56.0, PI, 10.0, Color::hex(0xA855F7)),
            (5.6, -24.0, 0.0, -13.0, Color::hex(0x34D399)),
            (5.6, -68.0, 0.0, -11.0, Color::hex(0xF59E0B)),
        ];
        for (t_idx, &(tx, tz, tyaw, tvel, tcol)) in traffic_specs.iter().enumerate() {
            let tmat: PbrMaterial = PbrMaterial::pbr(tcol, 0.86, 0.14, 0.74);
            let obj_id: usize = world.spawn_object(
                &format!("ai_traffic_{t_idx}"),
                car_mesh,
                Transform3D::new(Vec3::new(tx, 0.0, tz), tyaw, Vec3::splat(1.04)),
                tmat,
                true,
            );
            let _: bool = world.set_object_dynamic(obj_id, true);
            let Self {
                traffic_vehicles, ..
            } = &mut world;
            traffic_vehicles.push((obj_id, tvel, -94.0, 68.0));
        }
        let lamp_palette: [Color; 4] = [
            Color::hex(0x38BDF8),
            Color::hex(0xF43F5E),
            Color::hex(0xA855F7),
            Color::hex(0x34D399),
        ];
        for lamp_idx in 0..8usize {
            let side: f32 = if lamp_idx % 2 == 0 { -1.0 } else { 1.0 };
            let z_pos: f32 = -42.0 + ((lamp_idx / 2) as f32) * 24.0;
            let lamp_color: Color = lamp_palette[lamp_idx % lamp_palette.len()];
            let _: usize = world.spawn_object(
                &format!("lamp_pole_{lamp_idx}"),
                tower_unit,
                Transform3D::new(
                    Vec3::new(side * 10.35, 0.0, z_pos),
                    0.0,
                    Vec3::new(0.20, 6.2, 0.20),
                ),
                arch_frame_mat,
                false,
            );
            let _: usize = world.spawn_object(
                &format!("lamp_head_{lamp_idx}"),
                neon_unit,
                Transform3D::new(
                    Vec3::new(side * 9.85, 6.1, z_pos),
                    0.0,
                    Vec3::new(1.1, 0.18, 0.28),
                ),
                PbrMaterial::neon(lamp_color, 2.2),
                false,
            );
            let _: usize = world.add_point_light(PointLight3D::new(
                Vec3::new(side * 9.5, 6.2, z_pos),
                lamp_color,
                2.35,
                16.5,
            ));
        }
        let _: usize = world.add_spot_light(SpotLight3D::new(
            Vec3::new(-0.85, 0.95, 3.8),
            Vec3::new(0.0, -0.14, -1.0),
            Color::hex(0xFEF3C7),
            2.8,
            24.0,
            (14.0, 26.0),
        ));
        let _: usize = world.add_spot_light(SpotLight3D::new(
            Vec3::new(0.85, 0.95, 3.8),
            Vec3::new(0.0, -0.14, -1.0),
            Color::hex(0xFEF3C7),
            2.8,
            24.0,
            (14.0, 26.0),
        ));
        world.set_camera(Camera3D {
            position: Vec3::new(0.0, 4.25, 15.8),
            yaw: -FRAC_PI_2,
            pitch: -0.068,
            fov_deg: 60.0,
            near: 0.3,
            far: 480.0,
        });
        world.ensure_bvh();
        world
    }

    /// Returns the number of autonomous cruising traffic vehicles registered in this world.
    ///
    /// # Returns
    ///
    /// - `usize` - Active cruising traffic vehicle count.
    #[must_use]
    pub fn traffic_vehicle_count(&self) -> usize {
        let Self {
            traffic_vehicles, ..
        } = self;
        traffic_vehicles.len()
    }

    /// Applies an atmospheric mood preset (`0=Sunset, 1=RainyNight, 2=Noon, 3=Midnight`), updating sun lighting and ambient Niagara rain streaks.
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
        let hour: f32 = match clamped {
            1 => ATMOSPHERE_HOUR_RAINY_NIGHT,
            2 => ATMOSPHERE_HOUR_NOON,
            3 => ATMOSPHERE_HOUR_MIDNIGHT,
            _ => ATMOSPHERE_HOUR_SUNSET,
        };
        self.set_atmosphere_preset(clamped);
        let sun_light: DirectionalLight3D = match clamped {
            1 => DirectionalLight3D {
                direction: Vec3::new(-0.32, 0.48, -0.82).normalize(),
                color: Vec3::new(0.56, 0.78, 1.24),
                sky_zenith: Vec3::new(0.015, 0.038, 0.105),
                sky_horizon: Vec3::new(0.078, 0.155, 0.275),
                time_of_day: hour,
            },
            3 => DirectionalLight3D {
                direction: Vec3::new(-0.42, 0.62, -0.66).normalize(),
                color: Vec3::new(0.36, 0.34, 0.88),
                sky_zenith: Vec3::new(0.007, 0.005, 0.024),
                sky_horizon: Vec3::new(0.135, 0.036, 0.215),
                time_of_day: hour,
            },
            _ => DirectionalLight3D::from_time_of_day(hour),
        };
        self.set_sun(sun_light);
        if clamped == 1 && self.get_niagara().get_active_count() < RAINY_NIGHT_MAX_PARTICLES {
            let cam_pos: Vec3 = self.get_camera().get_position();
            let mut rain_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
            rain_cfg.set_origin(cam_pos.add(Vec3::new(0.0, 4.5, -14.0)));
            rain_cfg.set_base_velocity(Vec3::new(-0.4, -17.0, 0.3));
            rain_cfg.set_velocity_spread(2.4);
            rain_cfg.set_start_color(Color::rgba(175, 222, 255, 165));
            rain_cfg.set_end_color(Color::rgba(92, 162, 235, 42));
            rain_cfg.set_start_size_m(0.042);
            rain_cfg.set_end_size_m(0.016);
            rain_cfg.set_min_lifetime(0.55);
            rain_cfg.set_max_lifetime(0.95);
            rain_cfg.set_emissive_boost(0.85);
            self.get_mut_niagara().emit_burst(8, &rain_cfg);
        }
        self.bump_world_revision();
        hour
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
        let tower_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            DENSE_TOWER_MESH_NAME,
            1.0,
            1.0,
            1.0,
            true,
            PbrMaterial::default(),
        )));
        let facades: [PbrMaterial; 4] = [
            PbrMaterial::pbr(Color::hex(0x1E293B), 0.72, 0.16, 0.65)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            PbrMaterial::pbr(Color::hex(0x334155), 0.55, 0.24, 0.45)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            PbrMaterial::pbr(Color::hex(0x0F172A), 0.85, 0.10, 0.78)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
            PbrMaterial::pbr(Color::hex(0x475569), 0.40, 0.35, 0.35)
                .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        ];
        let neon_palette: [Color; 4] = [
            Color::hex(0x38BDF8),
            Color::hex(0xF43F5E),
            Color::hex(0xA855F7),
            Color::hex(0x34D399),
        ];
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
                    let height_m: f32 = 14.0 + (((serial * 11 + sub * 7) % 6) as f32) * 7.5;
                    let width_m: f32 = 7.5 + ((serial % 3) as f32) * 1.4;
                    let mat: PbrMaterial = facades[serial % facades.len()];
                    let _: usize = world.spawn_object(
                        &format!("dense_bldg_{serial}"),
                        tower_mesh,
                        Transform3D::new(
                            Vec3::new(center_x + off_x, 0.0, center_z + off_z),
                            0.0,
                            Vec3::new(width_m, height_m, 8.5),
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

    /// Cycles the active 3D camera perspective (`Chase` -> `Hood` -> `Orbit` -> `Aerial`) safely without clipping.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    ///
    /// # Returns
    ///
    /// - `u8` - New active camera mode index.
    pub fn cycle_camera_mode(&mut self) -> u8 {
        let next: u8 = (self.get_camera_mode() + 1) % 4;
        self.set_camera_mode(next);
        next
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

    /// Tests a world-space `OrientedBox3D` against every solid (`ray_trace_caster == true`) model's real mesh triangles (excluding `ignore_idx`), returning the deepest penetration hit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - World reference.
    /// - `OrientedBox3D` - Candidate oriented bounding box in world space.
    /// - `Option<usize>` - Optional scene object index to exclude (self).
    ///
    /// # Returns
    ///
    /// - `Option<MeshCollisionHit3D>` - Deepest real-mesh triangle collision contact, or `None` when clear.
    #[must_use]
    pub fn mesh_oriented_box_collision(
        &self,
        candidate: OrientedBox3D,
        ignore_idx: Option<usize>,
    ) -> Option<MeshCollisionHit3D> {
        let query_bounds: AxisAlignedBox3D = candidate.to_world_bounds();
        let mut deepest: Option<MeshCollisionHit3D> = None;
        let objects: &[SceneObject3D] = self.get_objects().as_slice();
        let mesh_lib: &[MeshLodChain] = self.get_mesh_library().as_slice();
        for (idx, obj) in objects.iter().enumerate() {
            if ignore_idx == Some(idx) || !obj.get_ray_trace_caster() {
                continue;
            }
            if !Self::boxes_overlap(query_bounds, obj.get_world_bounds()) {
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
            let obj_tr: Transform3D = obj.get_transform();
            let model_mat: Mat4 = obj_tr.to_mat4();
            let meshlets: &[Meshlet3D] = mesh.get_meshlets().as_slice();
            if meshlets.is_empty() {
                for tri in indices.iter() {
                    let (i0, i1, i2): (usize, usize, usize) =
                        (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    if i0 < verts.len() && i1 < verts.len() && i2 < verts.len() {
                        let w0: Vec3 = model_mat.mul_point3(verts[i0].get_position());
                        let w1: Vec3 = model_mat.mul_point3(verts[i1].get_position());
                        let w2: Vec3 = model_mat.mul_point3(verts[i2].get_position());
                        if let Some((normal, pen, contact)) =
                            candidate.intersect_triangle_world(w0, w1, w2)
                        {
                            let replace: bool = deepest
                                .map(|delta_val: MeshCollisionHit3D| {
                                    pen > delta_val.get_penetration()
                                })
                                .unwrap_or(true);
                            if replace {
                                deepest = Some(MeshCollisionHit3D::new(idx, normal, pen, contact));
                            }
                        }
                    }
                }
            } else {
                for ml in meshlets.iter() {
                    let ml_bounds: AxisAlignedBox3D = model_mat.transform_bounds(ml.get_bounds());
                    if !Self::boxes_overlap(query_bounds, ml_bounds) {
                        continue;
                    }
                    let start: usize = ml.get_first_tri() as usize;
                    let end: usize = start
                        .saturating_add(ml.get_tri_count() as usize)
                        .min(indices.len());
                    for tri in indices[start..end].iter() {
                        let (i0, i1, i2): (usize, usize, usize) =
                            (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                        if i0 < verts.len() && i1 < verts.len() && i2 < verts.len() {
                            let w0: Vec3 = model_mat.mul_point3(verts[i0].get_position());
                            let w1: Vec3 = model_mat.mul_point3(verts[i1].get_position());
                            let w2: Vec3 = model_mat.mul_point3(verts[i2].get_position());
                            if let Some((normal, pen, contact)) =
                                candidate.intersect_triangle_world(w0, w1, w2)
                            {
                                let replace: bool = deepest
                                    .map(|distance_val: MeshCollisionHit3D| {
                                        pen > distance_val.get_penetration()
                                    })
                                    .unwrap_or(true);
                                if replace {
                                    deepest =
                                        Some(MeshCollisionHit3D::new(idx, normal, pen, contact));
                                }
                            }
                        }
                    }
                }
            }
        }
        deepest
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
            if ignore_idx == Some(idx) || !obj.get_ray_trace_caster() {
                continue;
            }
            if use_static_bvh && !obj.get_is_dynamic() {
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

    /// Advances drivable vehicle/camera controls with continuous real-mesh oriented bounding box-vs-triangle collision, wall sliding, raycast camera boom, and synchronized spinning bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable world.
    /// - `f32` - Delta time in seconds.
    /// - `&InputState` - Real-time polled keyboard/pointer input.
    /// - `&ActionMap` - Action bindings for WASD/Arrows movement.
    pub fn step_simulation(&mut self, dt: f32, input: &InputState, actions: &ActionMap) {
        if dt > 0.0 {
            self.set_world_time_secs(self.get_world_time_secs() + dt);
        }
        let move_vec: Point = actions.movement_vector(input);
        let steer: f32 = move_vec.get_x();
        let throttle: f32 = -move_vec.get_y();
        let mut any_dynamic_moved: bool = false;
        let mut any_static_moved: bool = false;
        let ground_limits: Option<(f32, f32, f32, f32)> = self.ground_play_bounds();
        let car_opt: Option<usize> = self.vehicle_index();
        if let Some(car_idx) = car_opt
            && let Some((mut transform_val, mesh_id, car_is_dynamic)) =
                self.get_objects().get(car_idx).map(|car: &SceneObject3D| {
                    (car.get_transform(), car.get_mesh_id(), car.get_is_dynamic())
                })
        {
            let mut car_moved: bool = false;
            let mesh_bounds: AxisAlignedBox3D = self
                .get_mesh_library()
                .get(mesh_id)
                .and_then(|char_item: &MeshLodChain| char_item.get_levels().first())
                .map(Mesh3D::get_bounds)
                .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-2.0), Vec3::splat(2.0)));
            if steer.abs() > 0.05 {
                let total_yaw: f32 = -steer * 1.85 * dt;
                let rot_steps: usize = ((total_yaw.abs() / 0.12).ceil() as usize).clamp(1, 12);
                let step_yaw: f32 = total_yaw / (rot_steps as f32);
                for _ in 0..rot_steps {
                    let mut rotated: Transform3D = transform_val;
                    rotated.set_yaw_rad(transform_val.get_yaw_rad() + step_yaw);
                    if self
                        .collides_with_obstacles(rotated, mesh_bounds, car_idx)
                        .is_none()
                    {
                        transform_val = rotated;
                        car_moved = true;
                    } else {
                        break;
                    }
                }
            }
            if throttle.abs() > 0.05 {
                let fwd_x: f32 = -transform_val.get_yaw_rad().sin();
                let fwd_z: f32 = -transform_val.get_yaw_rad().cos();
                let total_disp: Vec3 = Vec3::new(fwd_x, 0.0, fwd_z).scale(24.0 * throttle * dt);
                let oriented_box_now: OrientedBox3D = transform_val.to_oriented_box(mesh_bounds);
                let min_half: f32 = oriented_box_now
                    .get_half_extents()
                    .get_x()
                    .min(oriented_box_now.get_half_extents().get_z())
                    .max(0.25);
                let max_step_len: f32 = (min_half * 0.35).min(0.20);
                let substeps: usize =
                    ((total_disp.length() / max_step_len).ceil() as usize).clamp(1, 32);
                let step_delta: Vec3 = total_disp.scale(1.0 / (substeps as f32));
                let ground_margin: f32 = oriented_box_now
                    .get_half_extents()
                    .get_x()
                    .max(oriented_box_now.get_half_extents().get_z());
                for _ in 0..substeps {
                    let cur: Vec3 = transform_val.get_position();
                    let mut next_pos: Vec3 = Vec3::new(
                        cur.get_x() + step_delta.get_x(),
                        cur.get_y(),
                        cur.get_z() + step_delta.get_z(),
                    );
                    if let Some((gx0, gx1, gz0, gz1)) = ground_limits {
                        let lo_x: f32 = (gx0 + ground_margin).min(gx1);
                        let hi_x: f32 = (gx1 - ground_margin).max(lo_x);
                        let lo_z: f32 = (gz0 + ground_margin).min(gz1);
                        let hi_z: f32 = (gz1 - ground_margin).max(lo_z);
                        next_pos.set_x(next_pos.get_x().clamp(lo_x, hi_x));
                        next_pos.set_z(next_pos.get_z().clamp(lo_z, hi_z));
                    }
                    let mut cand: Transform3D = transform_val;
                    cand.set_position(next_pos);
                    if let Some(hit) = self.collides_with_obstacles(cand, mesh_bounds, car_idx) {
                        let mut hn: Vec3 =
                            Vec3::new(hit.get_normal().get_x(), 0.0, hit.get_normal().get_z());
                        if hn.length_sq() > 1e-6 {
                            hn = hn.normalize();
                            let into: f32 = step_delta.dot(hn);
                            let slide_delta: Vec3 = if into < 0.0 {
                                step_delta.sub(hn.scale(into))
                            } else {
                                Vec3::zero()
                            };
                            if slide_delta.length_sq() > 1e-8 {
                                let mut slide_pos: Vec3 = Vec3::new(
                                    cur.get_x() + slide_delta.get_x(),
                                    cur.get_y(),
                                    cur.get_z() + slide_delta.get_z(),
                                );
                                if let Some((gx0, gx1, gz0, gz1)) = ground_limits {
                                    let lo_x: f32 = (gx0 + ground_margin).min(gx1);
                                    let hi_x: f32 = (gx1 - ground_margin).max(lo_x);
                                    let lo_z: f32 = (gz0 + ground_margin).min(gz1);
                                    let hi_z: f32 = (gz1 - ground_margin).max(lo_z);
                                    slide_pos.set_x(slide_pos.get_x().clamp(lo_x, hi_x));
                                    slide_pos.set_z(slide_pos.get_z().clamp(lo_z, hi_z));
                                }
                                let mut slide_tr: Transform3D = transform_val;
                                slide_tr.set_position(slide_pos);
                                if self
                                    .collides_with_obstacles(slide_tr, mesh_bounds, car_idx)
                                    .is_none()
                                {
                                    transform_val = slide_tr;
                                    car_moved = true;
                                    continue;
                                }
                            }
                        }
                        break;
                    } else {
                        transform_val = cand;
                        car_moved = true;
                    }
                }
            }
            if car_moved {
                let world_b: AxisAlignedBox3D = transform_val.transform_bounds(mesh_bounds);
                if let Some(car_mut) = self.get_mut_objects().get_mut(car_idx) {
                    car_mut.set_transform(transform_val);
                    car_mut.set_world_bounds(world_b);
                }
                if car_is_dynamic {
                    any_dynamic_moved = true;
                } else {
                    any_static_moved = true;
                }
                let car_yaw: f32 = transform_val.get_yaw_rad();
                let car_origin: Vec3 = transform_val.get_position();
                let car_fwd: Vec3 = Vec3::new(-car_yaw.sin(), 0.0, -car_yaw.cos());
                let car_right: Vec3 = Vec3::new(car_yaw.cos(), 0.0, -car_yaw.sin());
                let beam_dir: Vec3 = Vec3::new(car_fwd.get_x(), -0.14, car_fwd.get_z()).normalize();
                if self.get_spot_lights().len() >= 2 {
                    let front_center: Vec3 = car_origin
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
                    && tail_light.get_color().get_x() > 0.90
                    && tail_light.get_color().get_y() < 0.15
                {
                    let rear_pos: Vec3 = car_origin
                        .sub(car_fwd.scale(2.9))
                        .add(Vec3::new(0.0, 0.95, 0.0));
                    tail_light.set_position(rear_pos);
                }
                if throttle.abs() > 0.25
                    && (self.get_world_revision() & 3) == 0
                    && self.get_niagara().get_active_count() < 24
                {
                    let exhaust_pos: Vec3 = car_origin
                        .sub(car_fwd.scale(2.3))
                        .add(Vec3::new(0.0, 0.42, 0.0));
                    let mut spark_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                    spark_cfg.set_origin(exhaust_pos);
                    spark_cfg.set_base_velocity(car_fwd.scale(-4.5).add(Vec3::new(0.0, 1.1, 0.0)));
                    spark_cfg.set_start_size_m(0.11);
                    spark_cfg.set_end_size_m(0.03);
                    self.get_mut_niagara().emit_burst(1, &spark_cfg);
                }
            }
            let car_tr: Transform3D = self.get_objects()[car_idx].get_transform();
            let car_pos: Vec3 = car_tr.get_position();
            let yaw: f32 = car_tr.get_yaw_rad();
            let cam_mode: u8 = self.get_camera_mode();
            let (mut desired_eye, look_target): (Vec3, Vec3) = match cam_mode {
                1 => {
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() - yaw.sin() * 1.4,
                        2.15,
                        car_pos.get_z() - yaw.cos() * 1.4,
                    );
                    let tgt: Vec3 = Vec3::new(
                        car_pos.get_x() - yaw.sin() * 18.0,
                        1.8,
                        car_pos.get_z() - yaw.cos() * 18.0,
                    );
                    (eye, tgt)
                }
                2 => {
                    let orbit: f32 = self.get_camera_orbit_rad() + dt * 0.45;
                    self.set_camera_orbit_rad(orbit);
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + orbit.sin() * 10.5,
                        5.2,
                        car_pos.get_z() + orbit.cos() * 10.5,
                    );
                    (eye, Vec3::new(car_pos.get_x(), 1.6, car_pos.get_z()))
                }
                3 => {
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + yaw.sin() * 18.0,
                        18.5,
                        car_pos.get_z() + yaw.cos() * 18.0,
                    );
                    (eye, Vec3::new(car_pos.get_x(), 1.2, car_pos.get_z()))
                }
                4 => {
                    let cur_cam: Camera3D = self.get_camera();
                    let fwd: Vec3 = cur_cam.forward();
                    let right: Vec3 = cur_cam.right();
                    let moved: Vec3 = cur_cam
                        .get_position()
                        .add(fwd.scale(throttle * 18.0 * dt))
                        .add(right.scale(steer * 14.0 * dt));
                    let eye: Vec3 = Vec3::new(moved.get_x(), moved.get_y().max(1.5), moved.get_z());
                    (eye, eye.add(fwd.scale(16.0)))
                }
                5 => {
                    let orbit: f32 = self.get_camera_orbit_rad() + dt * 0.28;
                    self.set_camera_orbit_rad(orbit);
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + orbit.sin() * 7.8,
                        3.6 + (orbit * 1.5).sin() * 1.4,
                        car_pos.get_z() + orbit.cos() * 13.5,
                    );
                    (eye, Vec3::new(car_pos.get_x(), 1.8, car_pos.get_z() - 3.0))
                }
                _ => {
                    let eye: Vec3 = Vec3::new(
                        car_pos.get_x() + yaw.sin() * 9.8,
                        4.25,
                        car_pos.get_z() + yaw.cos() * 9.8,
                    );
                    let tgt: Vec3 = Vec3::new(
                        car_pos.get_x() - yaw.sin() * 16.0,
                        2.40,
                        car_pos.get_z() - yaw.cos() * 16.0,
                    );
                    (eye, tgt)
                }
            };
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
            let cam_probe: OrientedBox3D = OrientedBox3D::from_bounds(AxisAlignedBox3D::new(
                desired_eye.sub(Vec3::splat(0.45)),
                desired_eye.add(Vec3::splat(0.45)),
            ));
            if let Some(hit) = self.mesh_oriented_box_collision(cam_probe, Some(car_idx)) {
                desired_eye = desired_eye.add(hit.get_normal().scale(hit.get_penetration() + 0.1));
            }
            let prev_cam: Camera3D = self.get_camera();
            let mut cam: Camera3D = prev_cam;
            let smooth: f32 = (dt * 7.0).clamp(0.05, 1.0);
            cam.set_position(cam.get_position().lerp(desired_eye, smooth));
            let look_dir: Vec3 = look_target.sub(cam.get_position()).normalize();
            cam.set_yaw(look_dir.get_z().atan2(look_dir.get_x()));
            cam.set_pitch(look_dir.get_y().clamp(-0.92, 0.92).asin());
            self.set_camera(cam);
            if cam != prev_cam {
                self.bump_world_revision();
            }
        }
        let traffic_count: usize = self.traffic_vehicle_count();
        let bumper_clearance_m: f32 = 0.75;
        for slot_idx in 0..traffic_count {
            let (traffic_idx, vel_z, z_min, z_max): (usize, f32, f32, f32) = {
                let Self {
                    traffic_vehicles, ..
                } = self;
                traffic_vehicles[slot_idx]
            };
            let Some((mut tr, mesh_id, is_dynamic)) =
                self.get_objects()
                    .get(traffic_idx)
                    .map(|obj: &SceneObject3D| {
                        (obj.get_transform(), obj.get_mesh_id(), obj.get_is_dynamic())
                    })
            else {
                continue;
            };
            let local_bounds: AxisAlignedBox3D = self
                .get_mesh_library()
                .get(mesh_id)
                .and_then(|chain_item: &MeshLodChain| chain_item.get_levels().first())
                .map(Mesh3D::get_bounds)
                .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)));
            let total_dz: f32 = vel_z * dt;
            if total_dz.abs() <= 1e-6 {
                continue;
            }
            let dir_z: f32 = if vel_z >= 0.0 { 1.0 } else { -1.0 };
            let start_z: f32 = tr.get_position().get_z();
            let target_z: f32 = start_z + total_dz;
            let mut moved_traffic: bool = false;
            let mut wrapped: bool = false;
            if target_z < z_min || target_z > z_max {
                let wrap_z: f32 = if target_z < z_min { z_max } else { z_min };
                let mut wrap_tr: Transform3D = tr;
                let mut wrap_pos: Vec3 = wrap_tr.get_position();
                wrap_pos.set_z(wrap_z);
                wrap_tr.set_position(wrap_pos);
                let mut probe_tr: Transform3D = wrap_tr;
                let mut probe_pos: Vec3 = wrap_pos;
                probe_pos.set_z(wrap_z + dir_z * bumper_clearance_m);
                probe_tr.set_position(probe_pos);
                if self
                    .collides_with_obstacles(wrap_tr, local_bounds, traffic_idx)
                    .is_none()
                    && self
                        .collides_with_obstacles(probe_tr, local_bounds, traffic_idx)
                        .is_none()
                {
                    tr = wrap_tr;
                    moved_traffic = true;
                    wrapped = true;
                }
            } else {
                let substeps: usize = ((total_dz.abs() / 0.20).ceil() as usize).clamp(1, 32);
                let step_dz: f32 = total_dz / (substeps as f32);
                for _ in 0..substeps {
                    let cur_pos: Vec3 = tr.get_position();
                    let next_z: f32 = cur_pos.get_z() + step_dz;
                    let mut cand_tr: Transform3D = tr;
                    let mut cand_pos: Vec3 = cur_pos;
                    cand_pos.set_z(next_z);
                    cand_tr.set_position(cand_pos);
                    let mut probe_tr: Transform3D = cand_tr;
                    let mut probe_pos: Vec3 = cand_pos;
                    probe_pos.set_z(next_z + dir_z * bumper_clearance_m);
                    probe_tr.set_position(probe_pos);
                    let blocked: bool = self
                        .collides_with_obstacles(cand_tr, local_bounds, traffic_idx)
                        .is_some()
                        || self
                            .collides_with_obstacles(probe_tr, local_bounds, traffic_idx)
                            .is_some();
                    if blocked {
                        break;
                    }
                    tr = cand_tr;
                    moved_traffic = true;
                }
            }
            if moved_traffic {
                let world_b: AxisAlignedBox3D = tr.transform_bounds(local_bounds);
                if let Some(obj) = self.get_mut_objects().get_mut(traffic_idx) {
                    obj.set_transform(tr);
                    if wrapped {
                        obj.set_teleport_epoch(obj.get_teleport_epoch().wrapping_add(1));
                    }
                    obj.set_world_bounds(world_b);
                }
                if is_dynamic {
                    any_dynamic_moved = true;
                } else {
                    any_static_moved = true;
                }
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
        if self.get_atmosphere_preset() == 1
            && (self.get_world_revision() & 1) == 0
            && self.get_niagara().get_active_count() < RAINY_NIGHT_MAX_PARTICLES
        {
            let cam_pos: Vec3 = self.get_camera().get_position();
            let mut rain_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
            rain_cfg.set_origin(cam_pos.add(Vec3::new(0.0, 5.0, -14.0)));
            rain_cfg.set_base_velocity(Vec3::new(-0.5, -15.5, 0.3));
            rain_cfg.set_velocity_spread(3.6);
            rain_cfg.set_start_color(Color::rgba(150, 218, 255, 210));
            rain_cfg.set_end_color(Color::rgba(68, 152, 240, 60));
            rain_cfg.set_start_size_m(0.07);
            rain_cfg.set_end_size_m(0.03);
            rain_cfg.set_min_lifetime(0.6);
            rain_cfg.set_max_lifetime(0.95);
            rain_cfg.set_emissive_boost(1.4);
            self.get_mut_niagara().emit_burst(2, &rain_cfg);
        }
        if self.get_niagara().get_active_count() > 0 {
            let _: usize = self.get_mut_niagara().update(dt, 0.0);
        }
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
}
