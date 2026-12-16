use super::*;

/// Multiplies a row-major 3x3 matrix by a 3D vector.
///
/// # Arguments
///
/// - `[[f32; 3]; 3]` - Row-major 3x3 matrix.
/// - `Vec3` - Input 3D vector.
///
/// # Returns
///
/// - `Vec3` - Transformed 3D vector.
#[must_use]
pub(crate) fn mul_mat3_vec3(matrix: [[f32; 3]; 3], vector: Vec3) -> Vec3 {
    let vx: f32 = vector.get_x();
    let vy: f32 = vector.get_y();
    let vz: f32 = vector.get_z();
    Vec3::new(
        matrix[0][0] * vx + matrix[0][1] * vy + matrix[0][2] * vz,
        matrix[1][0] * vx + matrix[1][1] * vy + matrix[1][2] * vz,
        matrix[2][0] * vx + matrix[2][1] * vy + matrix[2][2] * vz,
    )
}

/// Constructs an orthonormal shading tangent frame `(t1, t2, n)` with `t1` aligned to the projected view direction.
///
/// # Arguments
///
/// - `Vec3` - Surface normal vector.
/// - `Vec3` - Outgoing view direction pointing from surface toward camera.
///
/// # Returns
///
/// - `(Vec3, Vec3, Vec3)` - Right-handed orthonormal basis `(t1, t2, n)`.
#[must_use]
pub(crate) fn ltc_tangent_frame(normal: Vec3, view_dir: Vec3) -> (Vec3, Vec3, Vec3) {
    let unit_n: Vec3 = normal.normalize();
    let unit_v: Vec3 = view_dir.normalize();
    let proj: Vec3 = unit_v.sub(unit_n.scale(unit_v.dot(unit_n)));
    let t1: Vec3 = if proj.length_sq() > 1.0e-8 {
        proj.normalize()
    } else {
        let fallback: Vec3 = if unit_n.get_z().abs() < 0.9 {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        fallback.cross(unit_n).normalize()
    };
    let t2: Vec3 = unit_n.cross(t1).normalize();
    (t1, t2, unit_n)
}

/// Clips an arbitrary convex polygon against the upper-hemisphere horizon plane `z >= 0` into `output`.
///
/// # Arguments
///
/// - `&[Vec3]` - Input polygon vertices in local horizon frame.
/// - `&mut [Vec3]` - Pre-allocated destination slice receiving clipped vertices.
///
/// # Returns
///
/// - `usize` - Number of valid vertices written to `output` (`0` when completely below horizon).
#[must_use]
pub(crate) fn clip_polygon_to_horizon(input: &[Vec3], output: &mut [Vec3]) -> usize {
    let count: usize = input.len();
    if count < 3 || output.is_empty() {
        return 0;
    }
    let max_out: usize = output.len();
    let mut out_len: usize = 0;
    for idx in 0..count {
        let curr: Vec3 = input[idx];
        let next: Vec3 = input[(idx + 1) % count];
        let curr_in: bool = curr.get_z() >= 0.0;
        let next_in: bool = next.get_z() >= 0.0;
        if curr_in && out_len < max_out {
            output[out_len] = curr;
            out_len += 1;
        }
        if curr_in != next_in && out_len < max_out {
            let denom: f32 = curr.get_z() - next.get_z();
            let t: f32 = if denom.abs() > 1.0e-8 {
                (curr.get_z() / denom).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let hit: Vec3 = Vec3::new(
                curr.get_x() + (next.get_x() - curr.get_x()) * t,
                curr.get_y() + (next.get_y() - curr.get_y()) * t,
                0.0,
            );
            output[out_len] = hit;
            out_len += 1;
        }
    }
    if out_len < 3 { 0 } else { out_len }
}

/// Clips a 4-vertex quadrilateral against the upper-hemisphere horizon plane `z >= 0` with zero heap allocations.
///
/// # Arguments
///
/// - `[Vec3; 4]` - Quad vertices in local shading or cosine space.
///
/// # Returns
///
/// - `([Vec3; 5], usize)` - Clipped vertex array and active vertex count (`0`, `3`, `4`, or `5`).
#[must_use]
pub(crate) fn clip_quad_to_horizon(vertices: [Vec3; 4]) -> ([Vec3; 5], usize) {
    let mut out: [Vec3; 5] = [Vec3::zero(); 5];
    let count: usize = clip_polygon_to_horizon(&vertices, &mut out);
    (out, count)
}

/// Computes the Baum-Rushmeier solid-angle edge form-factor vector for a directed unit-sphere edge `(vertex_a, vertex_b)`.
///
/// # Arguments
///
/// - `Vec3` - First unit direction on the sphere.
/// - `Vec3` - Second unit direction on the sphere.
///
/// # Returns
///
/// - `Vec3` - Vector irradiance edge contribution `acos(a·b) * (a × b) / |a × b|`.
#[must_use]
pub(crate) fn integrate_edge_vector(vertex_a: Vec3, vertex_b: Vec3) -> Vec3 {
    let cos_theta: f32 = vertex_a.dot(vertex_b).clamp(-1.0, 1.0);
    let cross_ab: Vec3 = vertex_a.cross(vertex_b);
    let sin_theta: f32 = cross_ab.length();
    if sin_theta <= 1.0e-5 {
        let scale: f32 = if cos_theta >= 0.0 {
            1.0 + (1.0 - cos_theta) * 0.333_333_34
        } else {
            PI
        };
        return cross_ab.scale(scale);
    }
    let theta: f32 = cos_theta.acos();
    cross_ab.scale(theta / sin_theta)
}

/// Evaluates the exact clipped Linearly Transformed Cosine polygon form factor in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `&[Vec3]` - Convex emitter polygon vertices in shading tangent space `(t1, t2, n)` relative to shading point.
/// - `[[f32; 3]; 3]` - Inverse LTC matrix `M^-1` (identity for Lambertian diffuse).
/// - `bool` - Whether both front and back faces of the polygon contribute radiance.
///
/// # Returns
///
/// - `f32` - Normalized cosine-weighted solid-angle integral in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn integrate_ltc_polygon(
    vertices: &[Vec3],
    inv_matrix: [[f32; 3]; 3],
    two_sided: bool,
) -> f32 {
    if vertices.len() < 3 {
        return 0.0;
    }
    let mut shade_clip: [Vec3; LTC_MAX_POLY_VERTS] = [Vec3::zero(); LTC_MAX_POLY_VERTS];
    let shade_count: usize = clip_polygon_to_horizon(vertices, &mut shade_clip);
    if shade_count < 3 {
        return 0.0;
    }
    let mut transformed: [Vec3; LTC_MAX_POLY_VERTS] = [Vec3::zero(); LTC_MAX_POLY_VERTS];
    for idx in 0..shade_count {
        transformed[idx] = mul_mat3_vec3(inv_matrix, shade_clip[idx]);
    }
    let mut cos_clip: [Vec3; LTC_MAX_POLY_VERTS] = [Vec3::zero(); LTC_MAX_POLY_VERTS];
    let cos_count: usize = clip_polygon_to_horizon(&transformed[..shade_count], &mut cos_clip);
    if cos_count < 3 {
        return 0.0;
    }
    for vertex in cos_clip.iter_mut().take(cos_count) {
        let len: f32 = vertex.length();
        if len > 1.0e-7 {
            *vertex = vertex.scale(1.0 / len);
        } else {
            *vertex = Vec3::new(0.0, 0.0, 1.0);
        }
    }
    let mut sum_vec: Vec3 = Vec3::zero();
    for idx in 0..cos_count {
        let va: Vec3 = cos_clip[idx];
        let vb: Vec3 = cos_clip[(idx + 1) % cos_count];
        sum_vec = sum_vec.add(integrate_edge_vector(va, vb));
    }
    let form_factor: f32 = if two_sided {
        sum_vec.get_z().abs() / TAU
    } else {
        sum_vec.get_z().max(0.0) / TAU
    };
    if form_factor.is_finite() {
        form_factor.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Evaluates an analytical LTC line-segment form factor for a linear tube emitter of radius `tube_radius`.
///
/// # Arguments
///
/// - `Vec3` - First tube endpoint in shading tangent space `(t1, t2, n)` relative to shading point.
/// - `Vec3` - Second tube endpoint in shading tangent space `(t1, t2, n)` relative to shading point.
/// - `f32` - Tube cross-section radius in meters.
/// - `[[f32; 3]; 3]` - Inverse LTC matrix `M^-1`.
///
/// # Returns
///
/// - `f32` - Normalized tube irradiance form factor in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn evaluate_ltc_segment_line_integral(
    point_a: Vec3,
    point_b: Vec3,
    tube_radius: f32,
    inv_matrix: [[f32; 3]; 3],
) -> f32 {
    let rad: f32 = tube_radius.max(0.005);
    if point_a.get_z() + rad <= 0.0 && point_b.get_z() + rad <= 0.0 {
        return 0.0;
    }
    let axis: Vec3 = point_b.sub(point_a);
    let axis_len: f32 = axis.length();
    if axis_len <= 1.0e-5 {
        let mid: Vec3 = point_a.add(point_b).scale(0.5);
        let view_n: Vec3 = mid.scale(-1.0).normalize();
        let ref_v: Vec3 = if view_n.get_z().abs() < 0.9 {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u_ax: Vec3 = ref_v.cross(view_n).normalize().scale(rad);
        let v_ax: Vec3 = view_n.cross(u_ax).normalize().scale(rad);
        let quad: [Vec3; 4] = [
            mid.sub(u_ax).sub(v_ax),
            mid.add(u_ax).sub(v_ax),
            mid.add(u_ax).add(v_ax),
            mid.sub(u_ax).add(v_ax),
        ];
        return integrate_ltc_polygon(&quad, inv_matrix, true);
    }
    let axis_dir: Vec3 = axis.scale(1.0 / axis_len);
    let mid: Vec3 = point_a.add(point_b).scale(0.5);
    let to_mid: Vec3 = if mid.length_sq() > 1.0e-6 {
        mid.normalize()
    } else {
        Vec3::new(0.0, 0.0, 1.0)
    };
    let mut ribbon_side: Vec3 = axis_dir.cross(to_mid);
    if ribbon_side.length_sq() <= 1.0e-6 {
        let fallback: Vec3 = if axis_dir.get_z().abs() < 0.9 {
            Vec3::new(0.0, 0.0, 1.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        ribbon_side = axis_dir.cross(fallback);
    }
    let side_offset: Vec3 = ribbon_side.normalize().scale(rad);
    let cap_offset: Vec3 = axis_dir.scale(rad * 0.5);
    let p0_ext: Vec3 = point_a.sub(cap_offset);
    let p1_ext: Vec3 = point_b.add(cap_offset);
    let ribbon_quad: [Vec3; 4] = [
        p0_ext.sub(side_offset),
        p1_ext.sub(side_offset),
        p1_ext.add(side_offset),
        p0_ext.add(side_offset),
    ];
    integrate_ltc_polygon(&ribbon_quad, inv_matrix, true)
}
