use super::*;

/// Composable constructors, zero-allocation signed-distance evaluation, and analytic gradients for `SdfNode`.
impl SdfNode {
    /// Creates a sphere primitive centered at the origin.
    ///
    /// # Arguments
    ///
    /// - `f32` - Sphere radius.
    ///
    /// # Returns
    ///
    /// - `Self` - Sphere `SdfNode`.
    #[must_use]
    pub fn sphere(radius: f32) -> Self {
        Self::Sphere {
            radius: sanitize_scalar(radius, 1.0).abs().max(1e-4),
        }
    }

    /// Creates an axis-aligned box primitive centered at the origin.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Half extents `(hx, hy, hz)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Box `SdfNode`.
    #[must_use]
    pub fn box_shape(half_extents: Vec3) -> Self {
        let clean: Vec3 = sanitize_vec3(half_extents, Vec3::splat(0.5));
        Self::Box {
            half_extents: Vec3::new(
                clean.get_x().abs().max(1e-4),
                clean.get_y().abs().max(1e-4),
                clean.get_z().abs().max(1e-4),
            ),
        }
    }

    /// Creates a rounded box primitive with outer `half_extents` and bevel `radius`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Outer half extents `(hx, hy, hz)`.
    /// - `f32` - Corner bevel radius.
    ///
    /// # Returns
    ///
    /// - `Self` - Rounded box `SdfNode`.
    #[must_use]
    pub fn rounded_box(half_extents: Vec3, radius: f32) -> Self {
        let clean: Vec3 = sanitize_vec3(half_extents, Vec3::splat(0.5));
        let hx: f32 = clean.get_x().abs().max(1e-4);
        let hy: f32 = clean.get_y().abs().max(1e-4);
        let hz: f32 = clean.get_z().abs().max(1e-4);
        let max_r: f32 = hx.min(hy).min(hz) * 0.95;
        Self::RoundedBox {
            half_extents: Vec3::new(hx, hy, hz),
            radius: sanitize_scalar(radius, 0.1).clamp(0.0, max_r),
        }
    }

    /// Creates a torus primitive lying in the XZ plane around the Y axis.
    ///
    /// # Arguments
    ///
    /// - `f32` - Major ring radius.
    /// - `f32` - Minor tube radius.
    ///
    /// # Returns
    ///
    /// - `Self` - Torus `SdfNode`.
    #[must_use]
    pub fn torus(major_radius: f32, minor_radius: f32) -> Self {
        let maj: f32 = sanitize_scalar(major_radius, 1.0).abs().max(1e-3);
        let min_r: f32 = sanitize_scalar(minor_radius, 0.25)
            .abs()
            .clamp(1e-4, maj * 0.98);
        Self::Torus {
            major_radius: maj,
            minor_radius: min_r,
        }
    }

    /// Creates a capped vertical cylinder centered at the origin.
    ///
    /// # Arguments
    ///
    /// - `f32` - Cylinder radius.
    /// - `f32` - Half height along Y.
    ///
    /// # Returns
    ///
    /// - `Self` - Cylinder `SdfNode`.
    #[must_use]
    pub fn cylinder(radius: f32, half_height: f32) -> Self {
        Self::Cylinder {
            radius: sanitize_scalar(radius, 0.5).abs().max(1e-4),
            half_height: sanitize_scalar(half_height, 0.5).abs().max(1e-4),
        }
    }

    /// Creates a capsule segment primitive between `start` and `end`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Start endpoint.
    /// - `Vec3` - End endpoint.
    /// - `f32` - Capsule radius.
    ///
    /// # Returns
    ///
    /// - `Self` - Capsule `SdfNode`.
    #[must_use]
    pub fn capsule(start: Vec3, end: Vec3, radius: f32) -> Self {
        Self::Capsule {
            start: sanitize_vec3(start, Vec3::zero()),
            end: sanitize_vec3(end, Vec3::new(0.0, 1.0, 0.0)),
            radius: sanitize_scalar(radius, 0.25).abs().max(1e-4),
        }
    }

    /// Creates a bounded vertical cone centered at the origin.
    ///
    /// # Arguments
    ///
    /// - `f32` - Base radius.
    /// - `f32` - Total height along Y.
    ///
    /// # Returns
    ///
    /// - `Self` - Cone `SdfNode`.
    #[must_use]
    pub fn cone(radius: f32, height: f32) -> Self {
        Self::Cone {
            radius: sanitize_scalar(radius, 0.5).abs().max(1e-4),
            height: sanitize_scalar(height, 1.0).abs().max(1e-4),
        }
    }

    /// Creates an infinite half-space plane primitive.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Outward plane normal.
    /// - `f32` - Signed offset along the normal.
    ///
    /// # Returns
    ///
    /// - `Self` - Plane `SdfNode`.
    #[must_use]
    pub fn plane(normal: Vec3, offset: f32) -> Self {
        Self::Plane {
            normal: safe_unit_normal(normal),
            offset: sanitize_scalar(offset, 0.0),
        }
    }

    /// Combines `self` and `other` with exact CSG union.
    ///
    /// # Arguments
    ///
    /// - `Self` - Other SDF operand.
    ///
    /// # Returns
    ///
    /// - `Self` - Union CSG node.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        Self::Union(Box::new(self), Box::new(other))
    }

    /// Subtracts `other` from `self` (`self \ other`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Carving SDF operand.
    ///
    /// # Returns
    ///
    /// - `Self` - Subtract CSG node.
    #[must_use]
    pub fn subtract(self, other: Self) -> Self {
        Self::Subtract(Box::new(self), Box::new(other))
    }

    /// Intersects `self` with `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Other SDF operand.
    ///
    /// # Returns
    ///
    /// - `Self` - Intersect CSG node.
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        Self::Intersect(Box::new(self), Box::new(other))
    }

    /// Smoothly blends the union of `self` and `other` across blend radius `k`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Other SDF operand.
    /// - `f32` - Smooth blend radius `k`.
    ///
    /// # Returns
    ///
    /// - `Self` - Smooth union CSG node.
    #[must_use]
    pub fn smooth_union(self, other: Self, k: f32) -> Self {
        Self::SmoothUnion {
            left: Box::new(self),
            right: Box::new(other),
            k: sanitize_scalar(k, 0.1).abs().max(1e-5),
        }
    }

    /// Smoothly subtracts `other` from `self` with fillet radius `k`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Carving SDF operand.
    /// - `f32` - Smooth fillet radius `k`.
    ///
    /// # Returns
    ///
    /// - `Self` - Smooth subtract CSG node.
    #[must_use]
    pub fn smooth_subtract(self, other: Self, k: f32) -> Self {
        Self::SmoothSubtract {
            left: Box::new(self),
            right: Box::new(other),
            k: sanitize_scalar(k, 0.1).abs().max(1e-5),
        }
    }

    /// Smoothly intersects `self` and `other` with blend radius `k`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Other SDF operand.
    /// - `f32` - Smooth blend radius `k`.
    ///
    /// # Returns
    ///
    /// - `Self` - Smooth intersect CSG node.
    #[must_use]
    pub fn smooth_intersect(self, other: Self, k: f32) -> Self {
        Self::SmoothIntersect {
            left: Box::new(self),
            right: Box::new(other),
            k: sanitize_scalar(k, 0.1).abs().max(1e-5),
        }
    }

    /// Translates `self` by `offset`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Translation vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Translated SDF node.
    #[must_use]
    pub fn translate(self, offset: Vec3) -> Self {
        Self::Translate {
            child: Box::new(self),
            offset: sanitize_vec3(offset, Vec3::zero()),
        }
    }

    /// Rotates `self` by quaternion `rotation`.
    ///
    /// # Arguments
    ///
    /// - `Quat` - Rotation quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Rotated SDF node.
    #[must_use]
    pub fn rotate(self, rotation: Quat) -> Self {
        Self::Rotate {
            child: Box::new(self),
            rotation: rotation.normalize(),
        }
    }

    /// Uniformly scales `self` by positive `factor`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Scaled SDF node.
    #[must_use]
    pub fn scale(self, factor: f32) -> Self {
        Self::Scale {
            child: Box::new(self),
            factor: sanitize_scalar(factor, 1.0).abs().max(1e-4),
        }
    }

    /// Mirrors `self` across the enabled coordinate planes `[x, y, z]`.
    ///
    /// # Arguments
    ///
    /// - `[bool; 3]` - Per-axis mirror flags.
    ///
    /// # Returns
    ///
    /// - `Self` - Mirrored SDF node.
    #[must_use]
    pub fn mirror(self, axes: [bool; 3]) -> Self {
        Self::Mirror {
            child: Box::new(self),
            axes,
        }
    }

    /// Repeats `self` on a bounded lattice of spacing `spacing` and half-extent `limit`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Cell spacing per axis.
    /// - `[u32; 3]` - Half-repetition count per axis.
    ///
    /// # Returns
    ///
    /// - `Self` - Finitely repeated SDF node.
    #[must_use]
    pub fn repeat_finite(self, spacing: Vec3, limit: [u32; 3]) -> Self {
        Self::RepeatFinite {
            child: Box::new(self),
            spacing: sanitize_vec3(spacing, Vec3::splat(1.0)),
            limit,
        }
    }

    /// Twists `self` around the Y axis by `rate` radians per unit Y.
    ///
    /// # Arguments
    ///
    /// - `f32` - Twist rate in radians per unit height.
    ///
    /// # Returns
    ///
    /// - `Self` - Twisted SDF node.
    #[must_use]
    pub fn twist(self, rate: f32) -> Self {
        Self::Twist {
            child: Box::new(self),
            rate: sanitize_scalar(rate, 0.0),
        }
    }

    /// Bends `self` in the XY plane by `rate` radians per unit X.
    ///
    /// # Arguments
    ///
    /// - `f32` - Bend rate in radians per unit X.
    ///
    /// # Returns
    ///
    /// - `Self` - Bent SDF node.
    #[must_use]
    pub fn bend(self, rate: f32) -> Self {
        Self::Bend {
            child: Box::new(self),
            rate: sanitize_scalar(rate, 0.0),
        }
    }

    /// Shells `self` into a hollow wall of half-thickness `thickness`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Shell half-thickness.
    ///
    /// # Returns
    ///
    /// - `Self` - Shelled (`Onion`) SDF node.
    #[must_use]
    pub fn shell(self, thickness: f32) -> Self {
        Self::Onion {
            child: Box::new(self),
            thickness: sanitize_scalar(thickness, 0.05).abs().max(1e-4),
        }
    }

    /// Applies deterministic trigonometric surface displacement to `self`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Peak displacement amplitude.
    /// - `f32` - Spatial angular frequency.
    ///
    /// # Returns
    ///
    /// - `Self` - Displaced SDF node.
    #[must_use]
    pub fn displace(self, amplitude: f32, frequency: f32) -> Self {
        Self::Displace {
            child: Box::new(self),
            amplitude: sanitize_scalar(amplitude, 0.0),
            frequency: sanitize_scalar(frequency, 1.0),
        }
    }

    /// Evaluates the signed distance at `point` with zero heap allocations (`< 0` inside, `> 0` outside).
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Query point in world space.
    ///
    /// # Returns
    ///
    /// - `f32` - Finite signed distance value.
    #[must_use]
    pub fn evaluate(&self, point: Vec3) -> f32 {
        let p: Vec3 = sanitize_vec3(point, Vec3::zero());
        let raw: f32 = match self {
            Self::Sphere { radius } => p.length() - radius.abs(),
            Self::Box { half_extents } => {
                let qx: f32 = p.get_x().abs() - half_extents.get_x().abs();
                let qy: f32 = p.get_y().abs() - half_extents.get_y().abs();
                let qz: f32 = p.get_z().abs() - half_extents.get_z().abs();
                let out_len: f32 = Vec3::new(qx.max(0.0), qy.max(0.0), qz.max(0.0)).length();
                let inside_d: f32 = qx.max(qy.max(qz)).min(0.0);
                out_len + inside_d
            }
            Self::RoundedBox {
                half_extents,
                radius,
            } => {
                let r: f32 = radius.abs();
                let bx: f32 = (half_extents.get_x().abs() - r).max(0.0);
                let by: f32 = (half_extents.get_y().abs() - r).max(0.0);
                let bz: f32 = (half_extents.get_z().abs() - r).max(0.0);
                let qx: f32 = p.get_x().abs() - bx;
                let qy: f32 = p.get_y().abs() - by;
                let qz: f32 = p.get_z().abs() - bz;
                let out_len: f32 = Vec3::new(qx.max(0.0), qy.max(0.0), qz.max(0.0)).length();
                let inside_d: f32 = qx.max(qy.max(qz)).min(0.0);
                out_len + inside_d - r
            }
            Self::Torus {
                major_radius,
                minor_radius,
            } => {
                let radial: f32 = p.get_x().hypot(p.get_z()) - major_radius.abs();
                radial.hypot(p.get_y()) - minor_radius.abs()
            }
            Self::Cylinder {
                radius,
                half_height,
            } => {
                let dx: f32 = p.get_x().hypot(p.get_z()) - radius.abs();
                let dy: f32 = p.get_y().abs() - half_height.abs();
                let outside: f32 = dx.max(0.0).hypot(dy.max(0.0));
                let inside: f32 = dx.max(dy).min(0.0);
                outside + inside
            }
            Self::Capsule { start, end, radius } => {
                let pa: Vec3 = p.sub(*start);
                let ba: Vec3 = end.sub(*start);
                let ba_sq: f32 = ba.length_sq();
                let h: f32 = if ba_sq > 1e-10 {
                    (pa.dot(ba) / ba_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                pa.sub(ba.scale(h)).length() - radius.abs()
            }
            Self::Cone { radius, height } => {
                let r: f32 = radius.abs().max(1e-4);
                let h: f32 = height.abs().max(1e-4);
                let qx: f32 = r;
                let qy: f32 = -h;
                let wx: f32 = p.get_x().hypot(p.get_z());
                let wy: f32 = p.get_y() - h * 0.5;
                let q_dot: f32 = (qx * qx + qy * qy).max(1e-10);
                let t_a: f32 = ((wx * qx + wy * qy) / q_dot).clamp(0.0, 1.0);
                let ax: f32 = wx - qx * t_a;
                let ay: f32 = wy - qy * t_a;
                let t_b: f32 = (wx / qx).clamp(0.0, 1.0);
                let bx: f32 = wx - qx * t_b;
                let by: f32 = wy - qy;
                let d_sq: f32 = (ax * ax + ay * ay).min(bx * bx + by * by);
                let s: f32 = (-(wx * qy - wy * qx)).max(-(wy - qy));
                let dist: f32 = d_sq.sqrt();
                if s < 0.0 { -dist } else { dist }
            }
            Self::Plane { normal, offset } => p.dot(safe_unit_normal(*normal)) - *offset,
            Self::Union(left, right) => left.evaluate(p).min(right.evaluate(p)),
            Self::Subtract(left, right) => left.evaluate(p).max(-right.evaluate(p)),
            Self::Intersect(left, right) => left.evaluate(p).max(right.evaluate(p)),
            Self::SmoothUnion { left, right, k } => {
                let da: f32 = left.evaluate(p);
                let db: f32 = right.evaluate(p);
                let kv: f32 = k.abs().max(1e-5);
                let h: f32 = (0.5 + 0.5 * (db - da) / kv).clamp(0.0, 1.0);
                db + (da - db) * h - kv * h * (1.0 - h)
            }
            Self::SmoothSubtract { left, right, k } => {
                let da: f32 = left.evaluate(p);
                let db: f32 = right.evaluate(p);
                let kv: f32 = k.abs().max(1e-5);
                let h: f32 = (0.5 - 0.5 * (da + db) / kv).clamp(0.0, 1.0);
                da + (-db - da) * h + kv * h * (1.0 - h)
            }
            Self::SmoothIntersect { left, right, k } => {
                let da: f32 = left.evaluate(p);
                let db: f32 = right.evaluate(p);
                let kv: f32 = k.abs().max(1e-5);
                let h: f32 = (0.5 - 0.5 * (db - da) / kv).clamp(0.0, 1.0);
                db + (da - db) * h + kv * h * (1.0 - h)
            }
            Self::Translate { child, offset } => child.evaluate(p.sub(*offset)),
            Self::Rotate { child, rotation } => {
                child.evaluate(rotation.normalize().conjugate().rotate_vec3(p))
            }
            Self::Scale { child, factor } => {
                let s: f32 = factor.abs().max(1e-4);
                child.evaluate(p.scale(1.0 / s)) * s
            }
            Self::Mirror { child, axes } => {
                let mx: f32 = if axes[0] { p.get_x().abs() } else { p.get_x() };
                let my: f32 = if axes[1] { p.get_y().abs() } else { p.get_y() };
                let mz: f32 = if axes[2] { p.get_z().abs() } else { p.get_z() };
                child.evaluate(Vec3::new(mx, my, mz))
            }
            Self::RepeatFinite {
                child,
                spacing,
                limit,
            } => {
                let sx: f32 = spacing.get_x().abs();
                let sy: f32 = spacing.get_y().abs();
                let sz: f32 = spacing.get_z().abs();
                let rx: f32 = if sx > 1e-5 && limit[0] > 0 {
                    let lim: f32 = limit[0] as f32;
                    p.get_x() - sx * (p.get_x() / sx).round().clamp(-lim, lim)
                } else {
                    p.get_x()
                };
                let ry: f32 = if sy > 1e-5 && limit[1] > 0 {
                    let lim: f32 = limit[1] as f32;
                    p.get_y() - sy * (p.get_y() / sy).round().clamp(-lim, lim)
                } else {
                    p.get_y()
                };
                let rz: f32 = if sz > 1e-5 && limit[2] > 0 {
                    let lim: f32 = limit[2] as f32;
                    p.get_z() - sz * (p.get_z() / sz).round().clamp(-lim, lim)
                } else {
                    p.get_z()
                };
                child.evaluate(Vec3::new(rx, ry, rz))
            }
            Self::Twist { child, rate } => {
                let ang: f32 = (*rate) * p.get_y();
                let c: f32 = ang.cos();
                let s: f32 = ang.sin();
                let q: Vec3 = Vec3::new(
                    c * p.get_x() - s * p.get_z(),
                    p.get_y(),
                    s * p.get_x() + c * p.get_z(),
                );
                child.evaluate(q)
            }
            Self::Bend { child, rate } => {
                let ang: f32 = (*rate) * p.get_x();
                let c: f32 = ang.cos();
                let s: f32 = ang.sin();
                let q: Vec3 = Vec3::new(
                    c * p.get_x() - s * p.get_y(),
                    s * p.get_x() + c * p.get_y(),
                    p.get_z(),
                );
                child.evaluate(q)
            }
            Self::Onion { child, thickness } => child.evaluate(p).abs() - thickness.abs(),
            Self::Displace {
                child,
                amplitude,
                frequency,
            } => {
                let base: f32 = child.evaluate(p);
                let disp: f32 = (*amplitude)
                    * ((*frequency) * p.get_x()).sin()
                    * ((*frequency) * p.get_y()).sin()
                    * ((*frequency) * p.get_z()).sin();
                base + disp
            }
        };
        sanitize_scalar(raw, 0.0)
    }

    /// Computes the unit outward surface normal via central finite differences around `point`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Query point near the zero isosurface.
    /// - `f32` - Finite difference step size (clamped to `>= 1e-5`).
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit outward normal vector.
    #[must_use]
    pub fn gradient(&self, point: Vec3, epsilon: f32) -> Vec3 {
        let e: f32 = sanitize_scalar(epsilon, 1e-3).abs().max(1e-5);
        let gx: f32 = self.evaluate(point.add(Vec3::new(e, 0.0, 0.0)))
            - self.evaluate(point.sub(Vec3::new(e, 0.0, 0.0)));
        let gy: f32 = self.evaluate(point.add(Vec3::new(0.0, e, 0.0)))
            - self.evaluate(point.sub(Vec3::new(0.0, e, 0.0)));
        let gz: f32 = self.evaluate(point.add(Vec3::new(0.0, 0.0, e)))
            - self.evaluate(point.sub(Vec3::new(0.0, 0.0, e)));
        safe_unit_normal(Vec3::new(gx, gy, gz))
    }
}

/// Extended static associated API wrappers on `SdfNode`.
impl SdfNode {
    /// Extracts a watertight, edge-welded `Mesh3D` from `sdf` over `bounds` using 256-case Marching Cubes.
    ///
    /// # Arguments
    ///
    /// - `&SdfNode` - Composable signed distance field expression tree.
    /// - `AxisAlignedBox3D` - Sampling bounding volume enclosing the desired surface.
    /// - `[u32; 3]` - Voxel cell resolution `[nx, ny, nz]` (each clamped to `2..=128`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Welded outward-wound triangle mesh with central-difference smooth normals, box UVs, and tangents.
    #[must_use]
    pub fn marching_cubes_to_mesh(
        sdf: &SdfNode,
        bounds: AxisAlignedBox3D,
        resolution: [u32; 3],
    ) -> Mesh3D {
        marching_cubes_to_mesh(sdf, bounds, resolution)
    }
}
