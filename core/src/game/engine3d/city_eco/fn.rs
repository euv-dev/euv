use super::*;

/// Computes the world-space X centerline coordinate of the winding city river at longitudinal position `world_z`.
///
/// # Arguments
///
/// - `f32` - Longitudinal world-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Winding river centerline X coordinate in meters.
#[must_use]
pub fn river_center_x(world_z: f32) -> f32 {
    RIVER_MAIN_BASE_X
        + RIVER_MEANDER_AMP_A * (world_z * RIVER_MEANDER_FREQ_A).sin()
        + RIVER_MEANDER_AMP_B * (world_z * RIVER_MEANDER_FREQ_B).cos()
}

/// Evaluates the signed horizontal distance in meters from `(world_x, world_z)` to the nearest flowing river channel or ocean estuary (`<= 0.0` lies inside open river water).
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Signed horizontal distance in meters to the river water edge.
#[must_use]
pub fn river_signed_distance(world_x: f32, world_z: f32) -> f32 {
    let main_z_clamped: f32 = world_z.clamp(-272.0, 272.0);
    let main_cx: f32 = river_center_x(main_z_clamped);
    let main_dist: f32 =
        (world_x - main_cx).hypot(world_z - main_z_clamped) - RIVER_WATER_HALF_WIDTH_M;
    let est_x_start: f32 = river_center_x(RIVER_ESTUARY_ABS_Z) - 6.0;
    let est_x: f32 = world_x.clamp(est_x_start, 146.0);
    let est_center_z: f32 = RIVER_ESTUARY_ABS_Z + 4.5 * (est_x * 0.032).sin();
    let est_dist: f32 =
        (world_x - est_x).hypot(world_z.abs() - est_center_z) - (RIVER_WATER_HALF_WIDTH_M * 0.92);
    main_dist.min(est_dist)
}

/// Computes the minimum 2D horizontal distance from point `(px, pz)` to line segment `(ax, az) -> (bx, bz)`.
///
/// # Arguments
///
/// - `(f32, f32)` - Query horizontal coordinates `(px, pz)`.
/// - `(f32, f32)` - Segment start coordinates `(ax, az)`.
/// - `(f32, f32)` - Segment end coordinates `(bx, bz)`.
///
/// # Returns
///
/// - `f32` - Shortest horizontal Euclidean distance in meters.
#[must_use]
fn point_to_segment_dist_xz(pt: (f32, f32), seg_a: (f32, f32), seg_b: (f32, f32)) -> f32 {
    let ab_x: f32 = seg_b.0 - seg_a.0;
    let ab_z: f32 = seg_b.1 - seg_a.1;
    let ab_len_sq: f32 = ab_x * ab_x + ab_z * ab_z;
    if ab_len_sq <= 1.0e-6 {
        return (pt.0 - seg_a.0).hypot(pt.1 - seg_a.1);
    }
    let t: f32 = (((pt.0 - seg_a.0) * ab_x + (pt.1 - seg_a.1) * ab_z) / ab_len_sq).clamp(0.0, 1.0);
    let proj_x: f32 = seg_a.0 + ab_x * t;
    let proj_z: f32 = seg_a.1 + ab_z * t;
    (pt.0 - proj_x).hypot(pt.1 - proj_z)
}

/// Returns `true` when horizontal bounding box `bounds` intersects any closed NPC route corridor within `clearance`.
///
/// # Arguments
///
/// - `AxisAlignedBox3D` - Candidate world-space bounding box.
/// - `&[(f32, f32)]` - Closed waypoint loop coordinates.
/// - `f32` - Minimum half-width corridor clearance in meters.
///
/// # Returns
///
/// - `bool` - `true` when the candidate encroaches on the vehicle route.
#[must_use]
fn intersects_waypoint_route(
    bounds: AxisAlignedBox3D,
    waypoints: &[(f32, f32)],
    clearance: f32,
) -> bool {
    let bmin: Vec3 = bounds.get_min();
    let bmax: Vec3 = bounds.get_max();
    let cx: f32 = (bmin.get_x() + bmax.get_x()) * 0.5;
    let cz: f32 = (bmin.get_z() + bmax.get_z()) * 0.5;
    let half_x: f32 = (bmax.get_x() - bmin.get_x()) * 0.5;
    let half_z: f32 = (bmax.get_z() - bmin.get_z()) * 0.5;
    let count: usize = waypoints.len();
    for idx in 0..count {
        let seg_a: (f32, f32) = waypoints[idx];
        let seg_b: (f32, f32) = waypoints[(idx + 1) % count];
        let dx: f32 = seg_b.0 - seg_a.0;
        let dz: f32 = seg_b.1 - seg_a.1;
        let seg_len: f32 = dx.hypot(dz);
        let proj_half: f32 = if seg_len > 1.0e-4 {
            let nx: f32 = (-dz / seg_len).abs();
            let nz: f32 = (dx / seg_len).abs();
            half_x * nx + half_z * nz
        } else {
            half_x.hypot(half_z)
        };
        if point_to_segment_dist_xz((cx, cz), seg_a, seg_b) < clearance + proj_half {
            return true;
        }
    }
    false
}

/// Returns `true` when `bounds` overlaps any protected 2D box `(min_x, max_x, min_z, max_z)`.
///
/// # Arguments
///
/// - `AxisAlignedBox3D` - Candidate world-space bounding box.
/// - `(f32, f32, f32, f32)` - Protected horizontal corridor `(min_x, max_x, min_z, max_z)`.
///
/// # Returns
///
/// - `bool` - `true` when the horizontal footprints intersect.
#[must_use]
fn overlaps_xz_rect(bounds: AxisAlignedBox3D, rect: (f32, f32, f32, f32)) -> bool {
    let bmin: Vec3 = bounds.get_min();
    let bmax: Vec3 = bounds.get_max();
    bmax.get_x() > rect.0 && bmin.get_x() < rect.1 && bmax.get_z() > rect.2 && bmin.get_z() < rect.3
}

/// Returns `true` when ground-level `bounds` violates roadway clearance, NPC off-road routes, player spawn, or regression test collision corridors.
///
/// # Arguments
///
/// - `AxisAlignedBox3D` - Candidate static object world bounds.
/// - `bool` - `true` when the object sits strictly overhead (`y_min >= 5.2m`) and may span above lanes.
///
/// # Returns
///
/// - `bool` - `true` when placement is prohibited in this corridor.
#[must_use]
fn violates_city_corridors(bounds: AxisAlignedBox3D, allow_overhead: bool) -> bool {
    let bmin: Vec3 = bounds.get_min();
    let bmax: Vec3 = bounds.get_max();
    if allow_overhead {
        return false;
    }
    let test_corridors: [(f32, f32, f32, f32); 8] = [
        (-11.8, -4.2, -28.8, -23.2),
        (-12.2, -4.2, -38.8, -33.2),
        (-13.2, -4.2, -20.8, -15.2),
        (-47.5, -31.5, 37.0, 43.0),
        (-6.5, 6.5, -13.0, 14.5),
        (-18.2, -10.0, -37.0, -27.0),
        (-25.5, -10.0, -21.5, -3.5),
        (-18.5, -10.0, -86.5, -78.0),
    ];
    for rect in test_corridors.iter() {
        if overlaps_xz_rect(bounds, *rect) {
            return true;
        }
    }
    let sample_pts: [(f32, f32); 5] = [
        (
            (bmin.get_x() + bmax.get_x()) * 0.5,
            (bmin.get_z() + bmax.get_z()) * 0.5,
        ),
        (bmin.get_x(), bmin.get_z()),
        (bmax.get_x(), bmin.get_z()),
        (bmin.get_x(), bmax.get_z()),
        (bmax.get_x(), bmax.get_z()),
    ];
    for &(sx, sz) in sample_pts.iter() {
        let (_, road_u): (f32, f32) = World3D::loop_lateral_offset(sx, sz);
        if road_u.abs() < 10.65 {
            return true;
        }
    }
    intersects_waypoint_route(bounds, &NPC_INNER_PLAZA_WAYPOINTS, 5.4)
        || intersects_waypoint_route(bounds, &NPC_OUTER_PLAZA_WAYPOINTS, 5.4)
        || intersects_waypoint_route(bounds, &NPC_COURTYARD_CROSS_WAYPOINTS, 5.4)
}

/// Appends an outward-wound solid axis-aligned box with flat face normals and material slot `mat_slot`.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle index buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot table.
/// - `Vec3` - Box minimum corner `(min_x, min_y, min_z)`.
/// - `Vec3` - Box maximum corner `(max_x, max_y, max_z)`.
/// - `u16` - Per-triangle material slot (`0` primary, `k > 0` sub-material `k - 1`).
fn append_eco_box(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    min_pt: Vec3,
    max_pt: Vec3,
    mat_slot: u16,
) {
    let x0: f32 = min_pt.get_x();
    let y0: f32 = min_pt.get_y();
    let z0: f32 = min_pt.get_z();
    let x1: f32 = max_pt.get_x();
    let y1: f32 = max_pt.get_y();
    let z1: f32 = max_pt.get_z();
    let faces: [([Vec3; 4], Vec3); 6] = [
        (
            [
                Vec3::new(x0, y0, z1),
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x0, y1, z1),
            ],
            Vec3::new(0.0, 0.0, 1.0),
        ),
        (
            [
                Vec3::new(x1, y0, z0),
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y1, z0),
                Vec3::new(x1, y1, z0),
            ],
            Vec3::new(0.0, 0.0, -1.0),
        ),
        (
            [
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y1, z0),
                Vec3::new(x1, y1, z1),
            ],
            Vec3::new(1.0, 0.0, 0.0),
        ),
        (
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y0, z1),
                Vec3::new(x0, y1, z1),
                Vec3::new(x0, y1, z0),
            ],
            Vec3::new(-1.0, 0.0, 0.0),
        ),
        (
            [
                Vec3::new(x0, y1, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x1, y1, z0),
                Vec3::new(x0, y1, z0),
            ],
            Vec3::new(0.0, 1.0, 0.0),
        ),
        (
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y0, z1),
                Vec3::new(x0, y0, z1),
            ],
            Vec3::new(0.0, -1.0, 0.0),
        ),
    ];
    for &(corners, normal) in faces.iter() {
        let base: u32 = verts.len() as u32;
        for corner in corners.iter() {
            verts.push(Vertex3D::new(*corner, normal));
        }
        tris.push([base, base + 1, base + 2]);
        tris.push([base, base + 2, base + 3]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
    }
}

/// Appends a tapered closed N-sided vertical frustum from `(cx, y0, cz)` to `(cx, y1, cz)` with radii `(r0, r1)`.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot table.
/// - `Vec3` - Frustum base center `(cx, y0, cz)`.
/// - `(f32, f32, f32)` - `(height, base_radius, top_radius)`.
/// - `usize` - Radial segment count (`>= 4`).
/// - `u16` - Material slot index.
fn append_eco_frustum(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    base_center: Vec3,
    dims: (f32, f32, f32),
    sides: usize,
    mat_slot: u16,
) {
    let segs: usize = sides.max(4);
    let cx: f32 = base_center.get_x();
    let y0: f32 = base_center.get_y();
    let cz: f32 = base_center.get_z();
    let y1: f32 = y0 + dims.0;
    let r0: f32 = dims.1.max(0.01);
    let r1: f32 = dims.2.max(0.01);
    let slope_y: f32 = (r0 - r1) / dims.0.max(0.01);
    let ring_base: u32 = verts.len() as u32;
    for idx in 0..segs {
        let theta: f32 = (idx as f32) * TAU / (segs as f32);
        let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
        let nrm: Vec3 = Vec3::new(cos_t, slope_y, sin_t).normalize();
        verts.push(Vertex3D::new(
            Vec3::new(cx + r0 * cos_t, y0, cz + r0 * sin_t),
            nrm,
        ));
        verts.push(Vertex3D::new(
            Vec3::new(cx + r1 * cos_t, y1, cz + r1 * sin_t),
            nrm,
        ));
    }
    for idx in 0..segs {
        let next: usize = (idx + 1) % segs;
        let b0: u32 = ring_base + (idx as u32) * 2;
        let t0: u32 = b0 + 1;
        let b1: u32 = ring_base + (next as u32) * 2;
        let t1: u32 = b1 + 1;
        tris.push([b0, b1, t1]);
        tris.push([b0, t1, t0]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
    }
    let top_center: u32 = verts.len() as u32;
    verts.push(Vertex3D::new(
        Vec3::new(cx, y1, cz),
        Vec3::new(0.0, 1.0, 0.0),
    ));
    let top_ring: u32 = verts.len() as u32;
    for idx in 0..segs {
        let theta: f32 = (idx as f32) * TAU / (segs as f32);
        let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
        verts.push(Vertex3D::new(
            Vec3::new(cx + r1 * cos_t, y1, cz + r1 * sin_t),
            Vec3::new(0.0, 1.0, 0.0),
        ));
    }
    for idx in 0..segs {
        let next: usize = (idx + 1) % segs;
        tris.push([top_center, top_ring + next as u32, top_ring + idx as u32]);
        tri_mats.push(mat_slot);
    }
    let bot_center: u32 = verts.len() as u32;
    verts.push(Vertex3D::new(
        Vec3::new(cx, y0, cz),
        Vec3::new(0.0, -1.0, 0.0),
    ));
    let bot_ring: u32 = verts.len() as u32;
    for idx in 0..segs {
        let theta: f32 = (idx as f32) * TAU / (segs as f32);
        let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
        verts.push(Vertex3D::new(
            Vec3::new(cx + r0 * cos_t, y0, cz + r0 * sin_t),
            Vec3::new(0.0, -1.0, 0.0),
        ));
    }
    for idx in 0..segs {
        let next: usize = (idx + 1) % segs;
        tris.push([bot_center, bot_ring + idx as u32, bot_ring + next as u32]);
        tri_mats.push(mat_slot);
    }
}

/// Appends a smooth-shaded organic ellipsoid lobe centered at `center` with radii `radii` and radial segments `(lon, lat)`.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot table.
/// - `Vec3` - Ellipsoid center position.
/// - `Vec3` - Semi-axis radii `(rx, ry, rz)`.
/// - `(usize, usize)` - `(longitude_segments, latitude_rings)`.
/// - `u16` - Material slot index.
fn append_eco_ellipsoid(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    center: Vec3,
    radii: Vec3,
    tesselation: (usize, usize),
    mat_slot: u16,
) {
    let lon_segs: usize = tesselation.0.max(5);
    let lat_rings: usize = tesselation.1.max(2);
    let rx: f32 = radii.get_x().max(0.02);
    let ry: f32 = radii.get_y().max(0.02);
    let rz: f32 = radii.get_z().max(0.02);
    let top_idx: u32 = verts.len() as u32;
    verts.push(Vertex3D::new(
        Vec3::new(center.get_x(), center.get_y() + ry, center.get_z()),
        Vec3::new(0.0, 1.0, 0.0),
    ));
    let ring_start: u32 = verts.len() as u32;
    for ring in 1..lat_rings {
        let phi: f32 = (ring as f32) * PI / (lat_rings as f32);
        let (sin_p, cos_p): (f32, f32) = phi.sin_cos();
        for seg in 0..lon_segs {
            let theta: f32 = (seg as f32) * TAU / (lon_segs as f32);
            let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
            let dir: Vec3 = Vec3::new(sin_p * cos_t, cos_p, sin_p * sin_t);
            let pos: Vec3 = Vec3::new(
                center.get_x() + dir.get_x() * rx,
                center.get_y() + dir.get_y() * ry,
                center.get_z() + dir.get_z() * rz,
            );
            let nrm: Vec3 =
                Vec3::new(dir.get_x() / rx, dir.get_y() / ry, dir.get_z() / rz).normalize();
            verts.push(Vertex3D::new(pos, nrm));
        }
    }
    let bot_idx: u32 = verts.len() as u32;
    verts.push(Vertex3D::new(
        Vec3::new(center.get_x(), center.get_y() - ry, center.get_z()),
        Vec3::new(0.0, -1.0, 0.0),
    ));
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([top_idx, ring_start + next as u32, ring_start + seg as u32]);
        tri_mats.push(mat_slot);
    }
    for ring in 0..(lat_rings.saturating_sub(2)) {
        let r0: u32 = ring_start + (ring * lon_segs) as u32;
        let r1: u32 = r0 + lon_segs as u32;
        for seg in 0..lon_segs {
            let next: usize = (seg + 1) % lon_segs;
            let a0: u32 = r0 + seg as u32;
            let a1: u32 = r0 + next as u32;
            let b0: u32 = r1 + seg as u32;
            let b1: u32 = r1 + next as u32;
            tris.push([a0, a1, b1]);
            tris.push([a0, b1, b0]);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
        }
    }
    let last_ring: u32 = ring_start + ((lat_rings.saturating_sub(2)) * lon_segs) as u32;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([bot_idx, last_ring + seg as u32, last_ring + next as u32]);
        tri_mats.push(mat_slot);
    }
}

/// Appends a solid N-sided thin disc facing along `+Z` / `-Z` centered at `center` with radius `radius` and thickness `depth`.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot table.
/// - `Vec3` - Disc center position.
/// - `(f32, f32)` - `(radius, z_thickness)`.
/// - `usize` - Perimeter polygon side count (`>= 6`).
/// - `u16` - Material slot index.
fn append_eco_z_disc(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    center: Vec3,
    dims: (f32, f32),
    sides: usize,
    mat_slot: u16,
) {
    let segs: usize = sides.max(6);
    let r: f32 = dims.0.max(0.02);
    let hz: f32 = (dims.1 * 0.5).max(0.006);
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    let cz: f32 = center.get_z();
    let phase_off: f32 = PI / (segs as f32);
    let front_c: u32 = verts.len() as u32;
    verts.push(Vertex3D::new(
        Vec3::new(cx, cy, cz + hz),
        Vec3::new(0.0, 0.0, 1.0),
    ));
    let front_ring: u32 = verts.len() as u32;
    for idx in 0..segs {
        let theta: f32 = (idx as f32) * TAU / (segs as f32) + phase_off;
        let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
        verts.push(Vertex3D::new(
            Vec3::new(cx + r * cos_t, cy + r * sin_t, cz + hz),
            Vec3::new(0.0, 0.0, 1.0),
        ));
    }
    for idx in 0..segs {
        let next: usize = (idx + 1) % segs;
        tris.push([front_c, front_ring + idx as u32, front_ring + next as u32]);
        tri_mats.push(mat_slot);
    }
    let back_c: u32 = verts.len() as u32;
    verts.push(Vertex3D::new(
        Vec3::new(cx, cy, cz - hz),
        Vec3::new(0.0, 0.0, -1.0),
    ));
    let back_ring: u32 = verts.len() as u32;
    for idx in 0..segs {
        let theta: f32 = (idx as f32) * TAU / (segs as f32) + phase_off;
        let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
        verts.push(Vertex3D::new(
            Vec3::new(cx + r * cos_t, cy + r * sin_t, cz - hz),
            Vec3::new(0.0, 0.0, -1.0),
        ));
    }
    for idx in 0..segs {
        let next: usize = (idx + 1) % segs;
        tris.push([back_c, back_ring + next as u32, back_ring + idx as u32]);
        tri_mats.push(mat_slot);
    }
    let rim_base: u32 = verts.len() as u32;
    for idx in 0..segs {
        let theta: f32 = (idx as f32) * TAU / (segs as f32) + phase_off;
        let (sin_t, cos_t): (f32, f32) = theta.sin_cos();
        let nrm: Vec3 = Vec3::new(cos_t, sin_t, 0.0);
        verts.push(Vertex3D::new(
            Vec3::new(cx + r * cos_t, cy + r * sin_t, cz + hz),
            nrm,
        ));
        verts.push(Vertex3D::new(
            Vec3::new(cx + r * cos_t, cy + r * sin_t, cz - hz),
            nrm,
        ));
    }
    for idx in 0..segs {
        let next: usize = (idx + 1) % segs;
        let f0: u32 = rim_base + (idx as u32) * 2;
        let b0: u32 = f0 + 1;
        let f1: u32 = rim_base + (next as u32) * 2;
        let b1: u32 = f1 + 1;
        tris.push([f0, b0, b1]);
        tris.push([f0, b1, f1]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
    }
}

/// Finalizes a closed multi-material `Mesh3D` with explicit sub-materials and per-triangle slots.
///
/// # Arguments
///
/// - `&str` - Registered mesh name.
/// - `Vec<Vertex3D>` - Vertex buffer.
/// - `Vec<[u32; 3]>` - Triangle indices.
/// - `Vec<u16>` - Per-triangle material slot array.
/// - `PbrMaterial` - Primary slot `0` material.
/// - `Vec<PbrMaterial>` - Sub-materials indexed by `slot - 1`.
/// - `bool` - Whether the volume is closed for backface/normal-cone culling.
///
/// # Returns
///
/// - `Mesh3D` - Ready multi-material mesh with meshlets and bounds.
#[must_use]
fn finalize_eco_mesh(
    name: &str,
    verts: Vec<Vertex3D>,
    tris: Vec<[u32; 3]>,
    tri_mats: Vec<u16>,
    primary_mat: PbrMaterial,
    sub_mats: Vec<PbrMaterial>,
    is_closed: bool,
) -> Mesh3D {
    let mut mesh: Mesh3D = Mesh3D::from_parts(name.to_string(), verts, tris, primary_mat);
    mesh.set_sub_materials(sub_mats);
    mesh.set_tri_materials(tri_mats);
    mesh.set_is_closed(is_closed);
    mesh
}

/// Appends an existing `Mesh3D`'s vertices and triangles into destination buffers under `mat_slot`, scaled and offset in local space.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `&Mesh3D` - Source mesh to merge.
/// - `Vec3` - Local offset applied to vertices.
/// - `Vec3` - Local scale applied to vertices.
/// - `u16` - Assigned material slot.
fn append_source_mesh_scaled(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    source: &Mesh3D,
    offset: Vec3,
    scale: Vec3,
    mat_slot: u16,
) {
    let base: u32 = verts.len() as u32;
    for vert in source.get_vertices().iter() {
        let pos: Vec3 = vert.get_position();
        let nrm: Vec3 = vert.get_normal();
        let scaled_pos: Vec3 = Vec3::new(
            pos.get_x() * scale.get_x() + offset.get_x(),
            pos.get_y() * scale.get_y() + offset.get_y(),
            pos.get_z() * scale.get_z() + offset.get_z(),
        );
        verts.push(Vertex3D::new(scaled_pos, nrm));
    }
    for tri in source.get_indices().iter() {
        tris.push([base + tri[0], base + tri[1], base + tri[2]]);
        tri_mats.push(mat_slot);
    }
}

/// Builds the cantilevered urban traffic signal pole, mast arm, and hooded 3-aspect housing mesh.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material traffic light structure mesh.
#[must_use]
fn build_traffic_pole_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.48, 0.21, 0.17),
        6,
        1,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.48, 0.0),
        (5.92, 0.14, 0.10),
        6,
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.10, 5.96, -0.09),
        Vec3::new(3.85, 6.18, 0.09),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(2.72, 4.92, -0.20),
        Vec3::new(3.48, 5.94, 0.20),
        2,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(2.68, 5.94, -0.21),
        Vec3::new(3.52, 6.02, 0.21),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(2.68, 4.86, -0.21),
        Vec3::new(3.52, 4.92, 0.21),
        1,
    );
    let pole_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x334155), 0.34);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x1E293B), 0.42),
        PbrMaterial::dielectric(Color::hex(0x0F172A), 0.46),
    ];
    finalize_eco_mesh(
        ECO_MESH_TRAFFIC_POLE,
        verts,
        tris,
        tri_mats,
        pole_mat,
        sub_mats,
        true,
    )
}

/// Builds the circular traffic signal emissive lens mesh.
///
/// # Returns
///
/// - `Mesh3D` - Closed circular lens disc mesh.
#[must_use]
fn build_traffic_lens_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(48);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(48);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(48);
    append_eco_z_disc(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.125, 0.05),
        8,
        0,
    );
    finalize_eco_mesh(
        ECO_MESH_TRAFFIC_LENS,
        verts,
        tris,
        tri_mats,
        PbrMaterial::neon(Color::hex(0x10B981), 3.4),
        Vec::new(),
        true,
    )
}

/// Builds a vertical steel lattice support column for overhead highway directional gantries.
///
/// # Returns
///
/// - `Mesh3D` - Highway gantry support leg mesh.
#[must_use]
fn build_gantry_leg_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(72);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(72);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(72);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.34, 0.0, -0.34),
        Vec3::new(0.34, 0.55, 0.34),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.18, 0.55, -0.18),
        Vec3::new(0.18, 6.65, 0.18),
        0,
    );
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x94A3B8), 0.32);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x64748B), 0.72)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
    ];
    finalize_eco_mesh(
        ECO_MESH_GANTRY_LEG,
        verts,
        tris,
        tri_mats,
        steel_mat,
        sub_mats,
        true,
    )
}

/// Builds the overhead steel truss and twin green reflective highway directional signboards spanning 23.2m across a 4-lane boulevard.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material overhead highway directional signboard mesh.
#[must_use]
fn build_gantry_sign_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(144);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(144);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(144);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-11.6, 0.0, -0.22),
        Vec3::new(11.6, 0.30, 0.22),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-11.6, 1.15, -0.22),
        Vec3::new(11.6, 1.42, 0.22),
        0,
    );
    for &panel_cx in [-5.1_f32, 5.1_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.9, 0.02, 0.23),
            Vec3::new(panel_cx + 3.9, 1.72, 0.33),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.62, 1.32, 0.34),
            Vec3::new(panel_cx + 2.4, 1.50, 0.37),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.62, 0.80, 0.34),
            Vec3::new(panel_cx + 1.2, 1.00, 0.37),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 0.55, 0.16, 0.34),
            Vec3::new(panel_cx + 0.55, 0.46, 0.37),
            3,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.9, 0.02, -0.33),
            Vec3::new(panel_cx + 3.9, 1.72, -0.23),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.4, 1.04, -0.37),
            Vec3::new(panel_cx + 2.2, 1.26, -0.34),
            2,
        );
    }
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x94A3B8), 0.34);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::pbr(Color::hex(0x047857), 0.14, 0.34, 0.28),
        PbrMaterial::neon(Color::hex(0xF8FAFC), 0.42),
        PbrMaterial::neon(Color::hex(0xFBBF24), 0.65),
    ];
    finalize_eco_mesh(
        ECO_MESH_GANTRY_SIGN,
        verts,
        tris,
        tri_mats,
        steel_mat,
        sub_mats,
        true,
    )
}

/// Builds a sculpted roadside traffic or wayfinding sign mesh according to `kind`.
///
/// # Arguments
///
/// - `RoadsideSignKind3D` - Sign shape and color category.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material roadside sign mesh.
#[must_use]
fn build_roadside_sign_mesh(kind: RoadsideSignKind3D) -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (2.45, 0.055, 0.048),
        6,
        0,
    );
    let pole_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x94A3B8), 0.32);
    match kind {
        RoadsideSignKind3D::StopOctagon => {
            append_eco_z_disc(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(0.0, 2.52, 0.08),
                (0.42, 0.04),
                8,
                1,
            );
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(-0.26, 2.45, 0.102),
                Vec3::new(0.26, 2.59, 0.118),
                2,
            );
            let sub_mats: Vec<PbrMaterial> = vec![
                PbrMaterial::pbr(Color::hex(0xDC2626), 0.12, 0.34, 0.25),
                PbrMaterial::neon(Color::hex(0xFFFFFF), 0.36),
            ];
            finalize_eco_mesh(
                ECO_MESH_SIGN_STOP,
                verts,
                tris,
                tri_mats,
                pole_mat,
                sub_mats,
                true,
            )
        }
        RoadsideSignKind3D::CrosswalkDiamond => {
            append_eco_z_disc(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(0.0, 2.54, 0.08),
                (0.44, 0.04),
                4,
                1,
            );
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(-0.12, 2.38, 0.102),
                Vec3::new(0.12, 2.70, 0.118),
                2,
            );
            let sub_mats: Vec<PbrMaterial> = vec![
                PbrMaterial::pbr(Color::hex(0xF59E0B), 0.12, 0.32, 0.28),
                PbrMaterial::dielectric(Color::hex(0x111827), 0.55),
            ];
            finalize_eco_mesh(
                ECO_MESH_SIGN_CROSSWALK,
                verts,
                tris,
                tri_mats,
                pole_mat,
                sub_mats,
                true,
            )
        }
        RoadsideSignKind3D::SpeedLimit => {
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(-0.34, 2.18, 0.06),
                Vec3::new(0.34, 2.98, 0.10),
                1,
            );
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(-0.24, 2.34, 0.102),
                Vec3::new(0.24, 2.72, 0.118),
                2,
            );
            let sub_mats: Vec<PbrMaterial> = vec![
                PbrMaterial::pbr(Color::hex(0xF8FAFC), 0.08, 0.30, 0.22),
                PbrMaterial::dielectric(Color::hex(0x0F172A), 0.50),
            ];
            finalize_eco_mesh(
                ECO_MESH_SIGN_SPEED,
                verts,
                tris,
                tri_mats,
                pole_mat,
                sub_mats,
                true,
            )
        }
        RoadsideSignKind3D::DirectionalBlade => {
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(-0.85, 2.58, -0.05),
                Vec3::new(0.85, 2.86, 0.05),
                1,
            );
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(-0.05, 2.26, -0.78),
                Vec3::new(0.05, 2.52, 0.78),
                2,
            );
            let sub_mats: Vec<PbrMaterial> = vec![
                PbrMaterial::pbr(Color::hex(0x059669), 0.14, 0.34, 0.24),
                PbrMaterial::pbr(Color::hex(0x0284C7), 0.14, 0.34, 0.24),
            ];
            finalize_eco_mesh(
                ECO_MESH_SIGN_WAYFINDING,
                verts,
                tris,
                tri_mats,
                pole_mat,
                sub_mats,
                true,
            )
        }
    }
}

/// Builds a sculpted metallic hooded urban trash can and recycling bin mesh.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material urban trash bin mesh.
#[must_use]
fn build_trash_bin_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.08, 0.30, 0.28),
        8,
        1,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.08, 0.0),
        (0.76, 0.26, 0.29),
        8,
        0,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.84, 0.0),
        (0.10, 0.31, 0.31),
        8,
        2,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 1.06, 0.0),
        (0.14, 0.30, 0.14),
        8,
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.28, 0.94, -0.04),
        Vec3::new(-0.21, 1.06, 0.04),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.21, 0.94, -0.04),
        Vec3::new(0.28, 1.06, 0.04),
        1,
    );
    let body_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x475569), 0.38);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x1E293B), 0.44),
        PbrMaterial::pbr(Color::hex(0x0284C7), 0.18, 0.36, 0.26),
    ];
    finalize_eco_mesh(
        ECO_MESH_TRASH_BIN,
        verts,
        tris,
        tri_mats,
        body_mat,
        sub_mats,
        true,
    )
}

/// Builds a wooden-slat and cast-iron urban park bench mesh.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material park bench mesh.
#[must_use]
fn build_park_bench_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    for &lx in [-0.74_f32, 0.74_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(lx - 0.05, 0.0, -0.26),
            Vec3::new(lx + 0.05, 0.44, 0.26),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(lx - 0.04, 0.44, -0.26),
            Vec3::new(lx + 0.04, 0.88, -0.18),
            1,
        );
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.92, 0.44, -0.16),
        Vec3::new(0.92, 0.51, 0.26),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.92, 0.62, -0.22),
        Vec3::new(0.92, 0.86, -0.15),
        0,
    );
    let cedar_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x9A5B32), 0.72);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::metallic(Color::hex(0x1E293B), 0.42)];
    finalize_eco_mesh(
        ECO_MESH_PARK_BENCH,
        verts,
        tris,
        tri_mats,
        cedar_mat,
        sub_mats,
        true,
    )
}

/// Builds a brushed steel sidewalk bollard with a bright reflective collar band.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material steel bollard mesh.
#[must_use]
fn build_bollard_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(64);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(64);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(64);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.64, 0.11, 0.105),
        8,
        0,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.64, 0.0),
        (0.11, 0.108, 0.108),
        8,
        1,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.75, 0.0),
        (0.14, 0.105, 0.055),
        8,
        0,
    );
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x64748B), 0.30);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::neon(Color::hex(0xFBBF24), 0.85)];
    finalize_eco_mesh(
        ECO_MESH_BOLLARD,
        verts,
        tris,
        tri_mats,
        steel_mat,
        sub_mats,
        true,
    )
}

/// Builds a sculpted crimson cast-iron fire hydrant with side discharge nozzles and top bonnet.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material fire hydrant mesh.
#[must_use]
fn build_fire_hydrant_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(80);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(80);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(80);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.14, 0.21, 0.18),
        8,
        0,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.14, 0.0),
        (0.54, 0.16, 0.15),
        8,
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.24, 0.44, -0.07),
        Vec3::new(0.24, 0.58, 0.07),
        1,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.68, 0.0),
        (0.16, 0.18, 0.08),
        8,
        1,
    );
    let red_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xDC2626), 0.22, 0.34, 0.32);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::metallic(Color::hex(0xCBD5E1), 0.28)];
    finalize_eco_mesh(
        ECO_MESH_FIRE_HYDRANT,
        verts,
        tris,
        tri_mats,
        red_mat,
        sub_mats,
        true,
    )
}

/// Builds a contemporary glass-and-steel urban transit bus shelter with cantilevered roof, bench, and lit route map panel.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material transit bus shelter mesh.
#[must_use]
fn build_bus_shelter_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(144);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(144);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(144);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-2.15, 0.0, -0.78),
        Vec3::new(-1.98, 2.52, -0.62),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(1.98, 0.0, -0.78),
        Vec3::new(2.15, 2.52, -0.62),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.96, 0.18, -0.74),
        Vec3::new(1.96, 2.38, -0.66),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-2.35, 2.52, -0.92),
        Vec3::new(2.35, 2.70, 0.92),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(1.98, 0.24, -0.58),
        Vec3::new(2.14, 2.34, 0.72),
        2,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.55, 0.42, -0.54),
        Vec3::new(1.45, 0.52, -0.06),
        3,
    );
    let frame_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x334155), 0.30);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::pbr(Color::hex(0x7DD3FC), 0.76, 0.10, 0.82),
        PbrMaterial::neon(Color::hex(0xE0F2FE), 0.95),
        PbrMaterial::dielectric(Color::hex(0x9A5B32), 0.68),
    ];
    finalize_eco_mesh(
        ECO_MESH_BUS_SHELTER,
        verts,
        tris,
        tri_mats,
        frame_mat,
        sub_mats,
        true,
    )
}

/// Builds a dual-arm cast-iron riverfront and park promenade lamp with twin glowing warm-amber lantern globes.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material promenade streetlamp mesh.
#[must_use]
fn build_promenade_lamp_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.55, 0.22, 0.14),
        6,
        0,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.55, 0.0),
        (4.15, 0.09, 0.07),
        6,
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.92, 4.58, -0.05),
        Vec3::new(0.92, 4.70, 0.05),
        0,
    );
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.84, 4.86, 0.0),
        Vec3::splat(0.20),
        (6, 3),
        1,
    );
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.84, 4.86, 0.0),
        Vec3::splat(0.20),
        (6, 3),
        1,
    );
    let iron_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x1E293B), 0.36);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::neon(Color::hex(0xFDE68A), 2.4)];
    finalize_eco_mesh(
        ECO_MESH_PROMENADE_LAMP,
        verts,
        tris,
        tri_mats,
        iron_mat,
        sub_mats,
        true,
    )
}

/// Builds one side parapet wall with stone abutment piers and a sculpted steel arch rib spanning `17.6m` across the winding river.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material arched river bridge parapet mesh.
#[must_use]
fn build_bridge_parapet_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(160);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(160);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(160);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-8.8, 0.0, -0.42),
        Vec3::new(-7.4, 1.48, 0.42),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(7.4, 0.0, -0.42),
        Vec3::new(8.8, 1.48, 0.42),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-7.4, 0.0, -0.28),
        Vec3::new(7.4, 0.96, 0.28),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-7.4, 0.96, -0.34),
        Vec3::new(7.4, 1.12, 0.34),
        1,
    );
    let arch_steps: usize = 6;
    for step in 0..arch_steps {
        let t0: f32 = (step as f32) / (arch_steps as f32);
        let t1: f32 = ((step + 1) as f32) / (arch_steps as f32);
        let tm: f32 = (t0 + t1) * 0.5;
        let x0: f32 = -7.2 + t0 * 14.4;
        let x1: f32 = -7.2 + t1 * 14.4;
        let arch_y: f32 = 1.25 + (tm * PI).sin() * 2.55;
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(x0, arch_y, -0.14),
            Vec3::new(x1, arch_y + 0.26, 0.14),
            2,
        );
    }
    let stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.74)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xCBD5E1), 0.58)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x334155), 0.32),
    ];
    finalize_eco_mesh(
        ECO_MESH_BRIDGE_PARAPET,
        verts,
        tris,
        tri_mats,
        stone_mat,
        sub_mats,
        true,
    )
}

/// Builds an arched pedestrian stone-and-timber footbridge spanning `17.2m` over the winding park river.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material arched footbridge mesh.
#[must_use]
fn build_footbridge_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(180);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(180);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(180);
    let steps: usize = 7;
    for step in 0..steps {
        let t0: f32 = (step as f32) / (steps as f32);
        let t1: f32 = ((step + 1) as f32) / (steps as f32);
        let tm: f32 = (t0 + t1) * 0.5;
        let x0: f32 = -8.6 + t0 * 17.2;
        let x1: f32 = -8.6 + t1 * 17.2;
        let deck_y: f32 = 0.28 + (tm * PI).sin() * 1.42;
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(x0, deck_y - 0.26, -1.65),
            Vec3::new(x1, deck_y, 1.65),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(x0, deck_y, -1.68),
            Vec3::new(x1, deck_y + 0.92, -1.52),
            0,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(x0, deck_y, 1.52),
            Vec3::new(x1, deck_y + 0.92, 1.68),
            0,
        );
    }
    let stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xA8A29E), 0.72)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x92400E), 0.74)];
    finalize_eco_mesh(
        ECO_MESH_FOOTBRIDGE,
        verts,
        tris,
        tri_mats,
        stone_mat,
        sub_mats,
        true,
    )
}

/// Builds a stepped mossy ashlar stone riverbank embankment block (`1.7m x 0.95m x 9.6m`).
///
/// # Returns
///
/// - `Mesh3D` - Stepped river embankment mesh.
#[must_use]
fn build_river_embankment_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(64);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(64);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(64);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.85, 0.0, -4.6),
        Vec3::new(0.85, 0.42, 4.6),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.52, 0.42, -4.6),
        Vec3::new(0.85, 0.86, 4.6),
        1,
    );
    let stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x78716C), 0.78)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.68)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
    ];
    finalize_eco_mesh(
        ECO_MESH_RIVER_EMBANKMENT,
        verts,
        tris,
        tri_mats,
        stone_mat,
        sub_mats,
        true,
    )
}

/// Builds a thin shimmering dynamic river water surface ribbon mesh (`10.2m x 0.04m x 18.0m`).
///
/// # Returns
///
/// - `Mesh3D` - Shimmering river surface mesh.
#[must_use]
fn build_river_ribbon_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(24);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(12);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(12);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-3.2, 0.0, -6.5),
        Vec3::new(3.2, 0.036, 6.5),
        0,
    );
    let river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E7490), 0.08, 0.08, 0.84)
        .with_surface_detail(SurfaceDetailMode::RiverWater);
    finalize_eco_mesh(
        ECO_MESH_RIVER_RIBBON,
        verts,
        tris,
        tri_mats,
        river_mat,
        Vec::new(),
        true,
    )
}

/// Builds a mid-rise red/terracotta architectural brick residential block with stone podium, balconies, cornices, and rooftop HVAC penthouse.
///
/// # Returns
///
/// - `Mesh3D` - Unit-normalized (`1 x 1 x 1`) multi-material brick residential mesh.
#[must_use]
fn build_midrise_brick_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(160);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(160);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(160);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.50, 0.0, -0.50),
        Vec3::new(0.50, 0.16, 0.50),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.48, 0.16, -0.48),
        Vec3::new(0.48, 0.90, 0.48),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.51, 0.90, -0.51),
        Vec3::new(0.51, 0.94, 0.51),
        1,
    );
    for &balc_y in [0.34_f32, 0.56_f32, 0.76_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.34, balc_y, 0.48),
            Vec3::new(0.34, balc_y + 0.04, 0.54),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.34, balc_y, -0.54),
            Vec3::new(0.34, balc_y + 0.04, -0.48),
            1,
        );
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.24, 0.94, -0.22),
        Vec3::new(0.24, 1.00, 0.22),
        2,
    );
    let brick_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x9A4B3A), 0.12, 0.56, 0.22)
        .with_surface_detail(SurfaceDetailMode::MasonryBrick);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xCBD5E1), 0.62)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x475569), 0.44),
    ];
    finalize_eco_mesh(
        ECO_MESH_MIDRISE_BRICK,
        verts,
        tris,
        tri_mats,
        brick_mat,
        sub_mats,
        true,
    )
}

/// Builds a terraced travertine-and-glass commercial block with stepped setbacks, cornice bands, and rooftop helipad trim.
///
/// # Returns
///
/// - `Mesh3D` - Unit-normalized (`1 x 1 x 1`) multi-material terraced building mesh.
#[must_use]
fn build_terrace_stone_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(144);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(144);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(144);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.50, 0.0, -0.50),
        Vec3::new(0.50, 0.24, 0.50),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.46, 0.24, -0.46),
        Vec3::new(0.46, 0.68, 0.46),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.37, 0.68, -0.37),
        Vec3::new(0.37, 0.94, 0.37),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.22, 0.94, -0.22),
        Vec3::new(0.22, 0.97, 0.22),
        2,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.08, 0.97, -0.08),
        Vec3::new(0.08, 1.00, 0.08),
        1,
    );
    let facade_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xB8A68E), 0.26, 0.34, 0.40)
        .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.58)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x334155), 0.36),
    ];
    finalize_eco_mesh(
        ECO_MESH_TERRACE_STONE,
        verts,
        tris,
        tri_mats,
        facade_mat,
        sub_mats,
        true,
    )
}

/// Builds a rolling multi-crest coastal green horizon hill mesh (`1 x 1 x 1` normalized mound).
///
/// # Returns
///
/// - `Mesh3D` - Organic rolling coastal hill mesh.
#[must_use]
fn build_coastal_hill_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (0.58, 0.50, 0.30),
        8,
        0,
    );
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.06, 0.56, -0.04),
        (0.44, 0.30, 0.08),
        8,
        1,
    );
    let hill_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F6B3C), 0.84)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x3F8249), 0.80)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    finalize_eco_mesh(
        ECO_MESH_COASTAL_HILL,
        verts,
        tris,
        tri_mats,
        hill_mat,
        sub_mats,
        true,
    )
}

/// Builds a multi-tier broad-leaf deciduous Oak tree using `generate_procedural_tree` plus layered organic crown lobes.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain preserving sculptural organic canopy silhouette.
#[must_use]
fn build_tree_oak_lod() -> MeshLodChain {
    let mut cfg: ProceduralTreeConfig = ProceduralTreeConfig::oak();
    cfg.set_iterations(2);
    cfg.set_radial_segments(4);
    cfg.set_trunk_radius(0.32);
    cfg.set_segment_length(1.15);
    cfg.set_leaf_cluster_size(0.78);
    let generated: ProceduralTreeResult = generate_procedural_tree(&cfg, 0x0A4B_0001);
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(240);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(220);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(220);
    append_source_mesh_scaled(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        generated.get_branch_mesh(),
        Vec3::zero(),
        Vec3::splat(1.0),
        1,
    );
    append_source_mesh_scaled(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        generated.get_foliage_mesh(),
        Vec3::zero(),
        Vec3::splat(1.0),
        0,
    );
    let crown_lobes: [(Vec3, Vec3, u16); 4] = [
        (Vec3::new(0.0, 5.4, 0.0), Vec3::new(2.25, 1.55, 2.25), 0),
        (Vec3::new(-1.35, 4.6, 0.65), Vec3::new(1.55, 1.15, 1.48), 2),
        (Vec3::new(1.30, 4.7, -0.55), Vec3::new(1.50, 1.18, 1.52), 0),
        (Vec3::new(0.15, 6.25, 0.10), Vec3::new(1.45, 1.05, 1.40), 2),
    ];
    for &(center, radii, slot) in crown_lobes.iter() {
        append_eco_ellipsoid(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (6, 3),
            slot,
        );
    }
    let canopy_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F7A3E), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x634733), 0.88),
        PbrMaterial::dielectric(Color::hex(0x47944C), 0.74)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    let lod0: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_OAK,
        verts,
        tris,
        tri_mats,
        canopy_mat,
        sub_mats.clone(),
        false,
    );
    let mut lod1_v: Vec<Vertex3D> = Vec::with_capacity(64);
    let mut lod1_t: Vec<[u32; 3]> = Vec::with_capacity(64);
    let mut lod1_m: Vec<u16> = Vec::with_capacity(64);
    append_eco_frustum(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::zero(),
        (4.2, 0.34, 0.22),
        5,
        1,
    );
    append_eco_ellipsoid(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::new(0.0, 5.2, 0.0),
        Vec3::new(2.45, 1.85, 2.45),
        (6, 3),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_OAK,
        lod1_v,
        lod1_t,
        lod1_m,
        canopy_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a slender Mediterranean dark-emerald Italian Cypress tree with multi-lobe tapered columnar foliage (zero single cone).
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for Italian Cypress trees.
#[must_use]
fn build_tree_cypress_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(144);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(144);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(144);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (1.45, 0.22, 0.16),
        5,
        1,
    );
    let tiers: [(Vec3, Vec3, u16); 5] = [
        (Vec3::new(0.0, 2.35, 0.0), Vec3::new(0.95, 1.25, 0.95), 0),
        (Vec3::new(0.08, 3.85, -0.05), Vec3::new(0.88, 1.35, 0.86), 2),
        (Vec3::new(-0.06, 5.35, 0.06), Vec3::new(0.74, 1.30, 0.74), 0),
        (Vec3::new(0.04, 6.75, 0.0), Vec3::new(0.54, 1.15, 0.54), 2),
        (Vec3::new(0.0, 7.90, 0.0), Vec3::new(0.32, 0.85, 0.32), 0),
    ];
    for &(center, radii, slot) in tiers.iter() {
        append_eco_ellipsoid(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (6, 3),
            slot,
        );
    }
    let cypress_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x1B5439), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5A4131), 0.88),
        PbrMaterial::dielectric(Color::hex(0x276B47), 0.74)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    let lod0: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_CYPRESS,
        verts,
        tris,
        tri_mats,
        cypress_mat,
        sub_mats.clone(),
        true,
    );
    let mut lod1_v: Vec<Vertex3D> = Vec::with_capacity(48);
    let mut lod1_t: Vec<[u32; 3]> = Vec::with_capacity(48);
    let mut lod1_m: Vec<u16> = Vec::with_capacity(48);
    append_eco_frustum(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::zero(),
        (1.45, 0.22, 0.16),
        5,
        1,
    );
    append_eco_ellipsoid(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::new(0.0, 4.9, 0.0),
        Vec3::new(0.96, 3.8, 0.96),
        (6, 3),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_CYPRESS,
        lod1_v,
        lod1_t,
        lod1_m,
        cypress_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a graceful riverside Weeping Willow tree using `generate_procedural_tree` plus draping sage-green foliage curtains.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for riverside Weeping Willows.
#[must_use]
fn build_tree_willow_lod() -> MeshLodChain {
    let mut cfg: ProceduralTreeConfig = ProceduralTreeConfig::weeping_willow();
    cfg.set_iterations(1);
    cfg.set_radial_segments(4);
    cfg.set_trunk_radius(0.30);
    cfg.set_segment_length(1.25);
    cfg.set_leaf_cluster_size(0.75);
    let generated: ProceduralTreeResult = generate_procedural_tree(&cfg, 0x1110_0003);
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(220);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(200);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(200);
    append_source_mesh_scaled(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        generated.get_branch_mesh(),
        Vec3::zero(),
        Vec3::splat(1.0),
        1,
    );
    append_source_mesh_scaled(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        generated.get_foliage_mesh(),
        Vec3::zero(),
        Vec3::splat(1.0),
        0,
    );
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 5.15, 0.0),
        Vec3::new(2.45, 1.15, 2.45),
        (6, 3),
        2,
    );
    for idx in 0..5usize {
        let ang: f32 = (idx as f32) * TAU / 5.0;
        let (sin_a, cos_a): (f32, f32) = ang.sin_cos();
        append_eco_ellipsoid(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(cos_a * 1.75, 3.25, sin_a * 1.75),
            Vec3::new(0.72, 1.95, 0.72),
            (5, 3),
            if idx.is_multiple_of(2) { 0 } else { 2 },
        );
    }
    let willow_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x659E54), 0.76)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5E4939), 0.88),
        PbrMaterial::dielectric(Color::hex(0x84B963), 0.72)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    let lod0: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_WILLOW,
        verts,
        tris,
        tri_mats,
        willow_mat,
        sub_mats.clone(),
        false,
    );
    let mut lod1_v: Vec<Vertex3D> = Vec::with_capacity(56);
    let mut lod1_t: Vec<[u32; 3]> = Vec::with_capacity(56);
    let mut lod1_m: Vec<u16> = Vec::with_capacity(56);
    append_eco_frustum(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::zero(),
        (3.8, 0.30, 0.20),
        5,
        1,
    );
    append_eco_ellipsoid(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::new(0.0, 4.1, 0.0),
        Vec3::new(2.55, 2.35, 2.55),
        (6, 3),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_WILLOW,
        lod1_v,
        lod1_t,
        lod1_m,
        willow_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds an ornamental spreading pink Cherry-Blossom tree with dark cherry bark and multi-tone blossom clouds.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for Cherry-Blossom trees.
#[must_use]
fn build_tree_cherry_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(180);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(180);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(180);
    append_eco_frustum(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        (3.1, 0.28, 0.18),
        5,
        1,
    );
    let clouds: [(Vec3, Vec3, u16); 5] = [
        (Vec3::new(0.0, 4.35, 0.0), Vec3::new(2.15, 1.25, 2.15), 0),
        (Vec3::new(-1.35, 3.85, 0.55), Vec3::new(1.38, 0.96, 1.32), 2),
        (Vec3::new(1.32, 3.92, -0.45), Vec3::new(1.42, 0.98, 1.36), 0),
        (Vec3::new(0.15, 3.95, 1.28), Vec3::new(1.26, 0.92, 1.24), 2),
        (
            Vec3::new(-0.20, 5.10, -0.25),
            Vec3::new(1.30, 0.85, 1.30),
            2,
        ),
    ];
    for &(center, radii, slot) in clouds.iter() {
        append_eco_ellipsoid(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (6, 3),
            slot,
        );
    }
    let pink_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF472B6), 0.72)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4A2E2B), 0.86),
        PbrMaterial::dielectric(Color::hex(0xFBCFE8), 0.68)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    let lod0: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_CHERRY,
        verts,
        tris,
        tri_mats,
        pink_mat,
        sub_mats.clone(),
        true,
    );
    let mut lod1_v: Vec<Vertex3D> = Vec::with_capacity(56);
    let mut lod1_t: Vec<[u32; 3]> = Vec::with_capacity(56);
    let mut lod1_m: Vec<u16> = Vec::with_capacity(56);
    append_eco_frustum(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::zero(),
        (3.1, 0.28, 0.18),
        5,
        1,
    );
    append_eco_ellipsoid(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::new(0.0, 4.2, 0.0),
        Vec3::new(2.45, 1.55, 2.45),
        (6, 3),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_CHERRY,
        lod1_v,
        lod1_t,
        lod1_m,
        pink_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a layered coastal conifer Pine tree using `generate_procedural_tree` plus organic tiered bough clusters (zero single cone).
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for Coastal Conifer Pines.
#[must_use]
fn build_tree_pine_lod() -> MeshLodChain {
    let mut cfg: ProceduralTreeConfig = ProceduralTreeConfig::pine();
    cfg.set_iterations(1);
    cfg.set_radial_segments(4);
    cfg.set_trunk_radius(0.26);
    cfg.set_segment_length(1.20);
    cfg.set_leaf_cluster_size(0.70);
    let generated: ProceduralTreeResult = generate_procedural_tree(&cfg, 0x91BE_0005);
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(200);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(180);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(180);
    append_source_mesh_scaled(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        generated.get_branch_mesh(),
        Vec3::zero(),
        Vec3::splat(1.0),
        1,
    );
    append_source_mesh_scaled(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        generated.get_foliage_mesh(),
        Vec3::zero(),
        Vec3::splat(1.0),
        0,
    );
    let whorls: [(Vec3, Vec3, u16); 4] = [
        (Vec3::new(0.0, 2.85, 0.0), Vec3::new(2.05, 0.72, 1.98), 0),
        (Vec3::new(0.12, 4.15, -0.08), Vec3::new(1.68, 0.68, 1.65), 2),
        (Vec3::new(-0.08, 5.45, 0.10), Vec3::new(1.24, 0.62, 1.24), 0),
        (Vec3::new(0.0, 6.65, 0.0), Vec3::new(0.72, 0.75, 0.72), 2),
    ];
    for &(center, radii, slot) in whorls.iter() {
        append_eco_ellipsoid(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (6, 3),
            slot,
        );
    }
    let pine_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x225E41), 0.80)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5C3F2D), 0.88),
        PbrMaterial::dielectric(Color::hex(0x2F7750), 0.76)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    let lod0: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_PINE,
        verts,
        tris,
        tri_mats,
        pine_mat,
        sub_mats.clone(),
        false,
    );
    let mut lod1_v: Vec<Vertex3D> = Vec::with_capacity(56);
    let mut lod1_t: Vec<[u32; 3]> = Vec::with_capacity(56);
    let mut lod1_m: Vec<u16> = Vec::with_capacity(56);
    append_eco_frustum(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::zero(),
        (2.4, 0.26, 0.18),
        5,
        1,
    );
    append_eco_ellipsoid(
        &mut lod1_v,
        &mut lod1_t,
        &mut lod1_m,
        Vec3::new(0.0, 4.4, 0.0),
        Vec3::new(1.95, 2.55, 1.95),
        (6, 3),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_PINE,
        lod1_v,
        lod1_t,
        lod1_m,
        pine_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a rounded multi-lobe garden shrub mesh with organic foliage shading.
///
/// # Returns
///
/// - `Mesh3D` - Multi-lobe organic shrub mesh.
#[must_use]
fn build_shrub_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(80);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(80);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(80);
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.56, 0.0),
        Vec3::new(0.86, 0.58, 0.82),
        (6, 3),
        0,
    );
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.54, 0.44, 0.24),
        Vec3::new(0.56, 0.44, 0.54),
        (5, 2),
        1,
    );
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.48, 0.46, -0.22),
        Vec3::new(0.58, 0.46, 0.56),
        (5, 2),
        0,
    );
    let shrub_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2D7339), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x458E49), 0.74)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    finalize_eco_mesh(
        ECO_MESH_SHRUB,
        verts,
        tris,
        tri_mats,
        shrub_mat,
        sub_mats,
        true,
    )
}

/// Builds a manicured boxwood hedge nestled inside a chamfered stone urban planter.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material boxwood hedge planter mesh.
#[must_use]
fn build_boxwood_hedge_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(64);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(64);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(64);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.35, 0.0, -0.44),
        Vec3::new(1.35, 0.36, 0.44),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.26, 0.36, -0.36),
        Vec3::new(1.26, 0.94, 0.36),
        0,
    );
    let hedge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x266B37), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xCBD5E1), 0.66)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
    ];
    finalize_eco_mesh(
        ECO_MESH_BOXWOOD_HEDGE,
        verts,
        tris,
        tri_mats,
        hedge_mat,
        sub_mats,
        true,
    )
}

/// Builds a vibrant multi-color urban flowerbed featuring stone edging, dark mulch soil, leafy greenery, and crimson/marigold/lavender/ivory blossoms.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material urban flowerbed mesh.
#[must_use]
fn build_flowerbed_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(144);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(144);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(144);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.25, 0.0, -0.70),
        Vec3::new(1.25, 0.20, 0.70),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.14, 0.20, -0.58),
        Vec3::new(1.14, 0.34, 0.58),
        0,
    );
    let blossoms: [(Vec3, u16); 6] = [
        (Vec3::new(-0.78, 0.48, -0.22), 2),
        (Vec3::new(-0.34, 0.52, 0.24), 3),
        (Vec3::new(0.06, 0.54, -0.18), 4),
        (Vec3::new(0.46, 0.50, 0.20), 2),
        (Vec3::new(0.82, 0.48, -0.16), 3),
        (Vec3::new(-0.12, 0.46, 0.34), 5),
    ];
    for &(center, slot) in blossoms.iter() {
        append_eco_ellipsoid(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            Vec3::new(0.24, 0.18, 0.24),
            (5, 2),
            slot,
        );
    }
    let leaf_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F7D3B), 0.76)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.72)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::dielectric(Color::hex(0xE11D48), 0.64),
        PbrMaterial::dielectric(Color::hex(0xF59E0B), 0.64),
        PbrMaterial::dielectric(Color::hex(0xA855F7), 0.64),
        PbrMaterial::dielectric(Color::hex(0xFEF9C3), 0.62),
    ];
    finalize_eco_mesh(
        ECO_MESH_FLOWERBED,
        verts,
        tris,
        tri_mats,
        leaf_mat,
        sub_mats,
        true,
    )
}

/// Builds a riverside cluster of slender green cattail reeds with brown seed heads.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material riverside reeds mesh.
#[must_use]
fn build_river_reeds_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(96);
    let stalks: [(f32, f32, f32); 5] = [
        (0.0, 0.0, 1.42),
        (-0.26, 0.18, 1.18),
        (0.28, -0.14, 1.28),
        (-0.18, -0.26, 1.04),
        (0.20, 0.26, 1.12),
    ];
    for &(sx, sz, sh) in stalks.iter() {
        append_eco_frustum(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(sx, 0.0, sz),
            (sh, 0.045, 0.018),
            4,
            0,
        );
        append_eco_frustum(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(sx, sh - 0.30, sz),
            (0.22, 0.052, 0.045),
            4,
            1,
        );
    }
    let reed_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x4D8B48), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x713F12), 0.86)];
    finalize_eco_mesh(
        ECO_MESH_RIVER_REEDS,
        verts,
        tris,
        tri_mats,
        reed_mat,
        sub_mats,
        true,
    )
}

/// Builds a smooth faceted mossy granite river boulder mesh.
///
/// # Returns
///
/// - `Mesh3D` - Mossy river boulder mesh.
#[must_use]
fn build_river_boulder_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(48);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(48);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(48);
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.42, 0.0),
        Vec3::new(0.86, 0.52, 0.72),
        (6, 3),
        0,
    );
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.46, 0.28, 0.28),
        Vec3::new(0.46, 0.32, 0.42),
        (5, 2),
        1,
    );
    let rock_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x64748B), 0.82)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x526B56), 0.84)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
    ];
    finalize_eco_mesh(
        ECO_MESH_RIVER_BOULDER,
        verts,
        tris,
        tri_mats,
        rock_mat,
        sub_mats,
        true,
    )
}

/// Builds an organic tufted meadow grass clump mesh.
///
/// # Returns
///
/// - `Mesh3D` - Multi-blade tufted grass clump mesh.
#[must_use]
fn build_grass_clump_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(60);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(48);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(48);
    let tufts: [(f32, f32, f32); 4] = [
        (0.0, 0.0, 0.54),
        (-0.24, 0.16, 0.44),
        (0.24, -0.14, 0.48),
        (0.06, 0.24, 0.40),
    ];
    for &(tx, tz, th) in tufts.iter() {
        append_eco_frustum(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(tx, 0.0, tz),
            (th, 0.14, 0.02),
            4,
            0,
        );
    }
    let grass_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x469244), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    finalize_eco_mesh(
        ECO_MESH_GRASS_CLUMP,
        verts,
        tris,
        tri_mats,
        grass_mat,
        Vec::new(),
        true,
    )
}

/// Builds a multi-lobe volumetric 3D cumulus cloud cluster mesh (`large_cluster == true` uses 6 billowing lobes, else 4 puffs).
///
/// # Arguments
///
/// - `bool` - Whether to construct the large billowing cumulus or compact fair-weather puff variant.
///
/// # Returns
///
/// - `Mesh3D` - Volumetric cumulus cloud cluster mesh.
#[must_use]
fn build_cumulus_cloud_mesh(large_cluster: bool) -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(140);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(140);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(140);
    let name: &str = if large_cluster {
        ECO_MESH_CLOUD_LARGE
    } else {
        ECO_MESH_CLOUD_PUFF
    };
    if large_cluster {
        let lobes: [(Vec3, Vec3); 6] = [
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(5.2, 2.2, 3.8)),
            (Vec3::new(-4.2, -0.35, 0.4), Vec3::new(3.6, 1.75, 2.9)),
            (Vec3::new(4.4, -0.25, -0.5), Vec3::new(3.8, 1.85, 3.0)),
            (Vec3::new(-1.4, 1.65, -0.2), Vec3::new(3.2, 2.05, 2.6)),
            (Vec3::new(2.0, 1.45, 0.45), Vec3::new(2.9, 1.85, 2.4)),
            (Vec3::new(0.4, -0.45, 2.6), Vec3::new(3.4, 1.50, 2.2)),
        ];
        for &(center, radii) in lobes.iter() {
            append_eco_ellipsoid(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                center,
                radii,
                (6, 3),
                0,
            );
        }
    } else {
        let lobes: [(Vec3, Vec3); 4] = [
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.6, 1.65, 2.6)),
            (Vec3::new(-2.6, -0.25, 0.3), Vec3::new(2.4, 1.30, 2.0)),
            (Vec3::new(2.7, -0.20, -0.2), Vec3::new(2.5, 1.35, 2.1)),
            (Vec3::new(0.3, 1.25, 0.0), Vec3::new(2.2, 1.45, 1.9)),
        ];
        for &(center, radii) in lobes.iter() {
            append_eco_ellipsoid(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                center,
                radii,
                (6, 3),
                0,
            );
        }
    }
    let cloud_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF8FAFC), 0.92)
        .with_surface_detail(SurfaceDetailMode::VolumetricCloud);
    finalize_eco_mesh(name, verts, tris, tri_mats, cloud_mat, Vec::new(), true)
}

/// Builds the streamlined soaring seagull fuselage, tail fan, and golden beak mesh (local forward = `-Z`).
///
/// # Returns
///
/// - `Mesh3D` - Multi-material soaring bird body mesh.
#[must_use]
fn build_bird_body_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(48);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(48);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(48);
    append_eco_ellipsoid(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        Vec3::new(0.18, 0.14, 0.56),
        (6, 3),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.04, -0.02, -0.76),
        Vec3::new(0.04, 0.04, -0.52),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.22, 0.0, 0.48),
        Vec3::new(0.22, 0.05, 0.86),
        2,
    );
    let plumage_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF8FAFC), 0.62);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xF59E0B), 0.46),
        PbrMaterial::dielectric(Color::hex(0x475569), 0.58),
    ];
    finalize_eco_mesh(
        ECO_MESH_BIRD_BODY,
        verts,
        tris,
        tri_mats,
        plumage_mat,
        sub_mats,
        true,
    )
}

/// Builds an articulated curved gull wing mesh rooted at `(0, 0, 0)` extending outward along `-X` (`left_wing == true`) or `+X`.
///
/// # Arguments
///
/// - `bool` - `true` for the left wing (`-X`), `false` for the right wing (`+X`).
///
/// # Returns
///
/// - `Mesh3D` - Multi-material articulated bird wing mesh.
#[must_use]
fn build_bird_wing_mesh(left_wing: bool) -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(48);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(48);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(48);
    let sign: f32 = if left_wing { -1.0 } else { 1.0 };
    let (inner_x0, inner_x1): (f32, f32) = if left_wing {
        (-0.72, -0.08)
    } else {
        (0.08, 0.72)
    };
    let (outer_x0, outer_x1): (f32, f32) = if left_wing {
        (-1.38, -0.70)
    } else {
        (0.70, 1.38)
    };
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(inner_x0, -0.03, -0.24),
        Vec3::new(inner_x1, 0.06, 0.18),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(outer_x0, -0.06, -0.14 + sign.abs() * 0.02),
        Vec3::new(outer_x1, 0.03, 0.14),
        1,
    );
    let wing_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xE2E8F0), 0.60);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x334155), 0.56)];
    let name: &str = if left_wing {
        ECO_MESH_BIRD_WING_LEFT
    } else {
        ECO_MESH_BIRD_WING_RIGHT
    };
    finalize_eco_mesh(name, verts, tris, tri_mats, wing_mat, sub_mats, true)
}

/// Registers every reusable prototype mesh needed for city ecosystem, street furniture, perimeter skyline, clouds, and birds.
///
/// # Arguments
///
/// - `&mut World3D` - Target world whose mesh library receives the shared prototypes.
///
/// # Returns
///
/// - `CityEcoMeshKit3D` - Registered prototype mesh identifiers.
fn register_city_eco_mesh_kit(world: &mut World3D) -> CityEcoMeshKit3D {
    CityEcoMeshKit3D {
        traffic_pole: world.register_mesh(MeshLodChain::single_level(build_traffic_pole_mesh())),
        traffic_lens: world.register_mesh(MeshLodChain::single_level(build_traffic_lens_mesh())),
        gantry_leg: world.register_mesh(MeshLodChain::single_level(build_gantry_leg_mesh())),
        gantry_sign: world.register_mesh(MeshLodChain::single_level(build_gantry_sign_mesh())),
        sign_stop: world.register_mesh(MeshLodChain::single_level(build_roadside_sign_mesh(
            RoadsideSignKind3D::StopOctagon,
        ))),
        sign_crosswalk: world.register_mesh(MeshLodChain::single_level(build_roadside_sign_mesh(
            RoadsideSignKind3D::CrosswalkDiamond,
        ))),
        sign_speed: world.register_mesh(MeshLodChain::single_level(build_roadside_sign_mesh(
            RoadsideSignKind3D::SpeedLimit,
        ))),
        sign_wayfinding: world.register_mesh(MeshLodChain::single_level(build_roadside_sign_mesh(
            RoadsideSignKind3D::DirectionalBlade,
        ))),
        trash_bin: world.register_mesh(MeshLodChain::single_level(build_trash_bin_mesh())),
        park_bench: world.register_mesh(MeshLodChain::single_level(build_park_bench_mesh())),
        bollard: world.register_mesh(MeshLodChain::single_level(build_bollard_mesh())),
        fire_hydrant: world.register_mesh(MeshLodChain::single_level(build_fire_hydrant_mesh())),
        bus_shelter: world.register_mesh(MeshLodChain::single_level(build_bus_shelter_mesh())),
        promenade_lamp: world
            .register_mesh(MeshLodChain::single_level(build_promenade_lamp_mesh())),
        bridge_parapet: world
            .register_mesh(MeshLodChain::single_level(build_bridge_parapet_mesh())),
        footbridge: world.register_mesh(MeshLodChain::single_level(build_footbridge_mesh())),
        river_embankment: world
            .register_mesh(MeshLodChain::single_level(build_river_embankment_mesh())),
        river_ribbon: world.register_mesh(MeshLodChain::single_level(build_river_ribbon_mesh())),
        midrise_brick: world.register_mesh(MeshLodChain::from_mesh(build_midrise_brick_mesh())),
        terrace_stone: world.register_mesh(MeshLodChain::from_mesh(build_terrace_stone_mesh())),
        coastal_hill: world.register_mesh(MeshLodChain::from_mesh(build_coastal_hill_mesh())),
        tree_oak: world.register_mesh(build_tree_oak_lod()),
        tree_cypress: world.register_mesh(build_tree_cypress_lod()),
        tree_willow: world.register_mesh(build_tree_willow_lod()),
        tree_cherry: world.register_mesh(build_tree_cherry_lod()),
        tree_pine: world.register_mesh(build_tree_pine_lod()),
        shrub: world.register_mesh(MeshLodChain::single_level(build_shrub_mesh())),
        boxwood_hedge: world.register_mesh(MeshLodChain::single_level(build_boxwood_hedge_mesh())),
        flowerbed: world.register_mesh(MeshLodChain::single_level(build_flowerbed_mesh())),
        river_reeds: world.register_mesh(MeshLodChain::single_level(build_river_reeds_mesh())),
        river_boulder: world.register_mesh(MeshLodChain::single_level(build_river_boulder_mesh())),
        grass_clump: world.register_mesh(MeshLodChain::single_level(build_grass_clump_mesh())),
        cloud_large: world
            .register_mesh(MeshLodChain::single_level(build_cumulus_cloud_mesh(true))),
        cloud_puff: world
            .register_mesh(MeshLodChain::single_level(build_cumulus_cloud_mesh(false))),
        bird_body: world.register_mesh(MeshLodChain::single_level(build_bird_body_mesh())),
        bird_wing_left: world.register_mesh(MeshLodChain::single_level(build_bird_wing_mesh(true))),
        bird_wing_right: world
            .register_mesh(MeshLodChain::single_level(build_bird_wing_mesh(false))),
    }
}

/// Attempts to spawn a collision-free static solid object inside `world`, reserving its exact world AABB on success.
///
/// # Arguments
///
/// - `&mut World3D` - Target scene world.
/// - `&mut CityOccupancyTracker3D` - Static AABB occupancy tracker preventing any overlap.
/// - `&str` - Scene object name.
/// - `usize` - Registered prototype `mesh_id`.
/// - `Transform3D` - Candidate world transform.
/// - `PbrMaterial` - Instance PBR material.
/// - `(bool, bool)` - `(allow_overhead, avoid_river_water)` placement flags.
///
/// # Returns
///
/// - `Option<usize>` - Spawned `SceneObject3D` index when cleanly placed, or `None` if obstructed.
fn try_spawn_static_eco(
    world: &mut World3D,
    tracker: &mut CityOccupancyTracker3D,
    name: &str,
    mesh_id: usize,
    transform: Transform3D,
    material: PbrMaterial,
    flags: (bool, bool),
) -> Option<usize> {
    let (allow_overhead, avoid_river_water): (bool, bool) = flags;
    let local_bounds: AxisAlignedBox3D = world
        .get_mesh_library()
        .get(mesh_id)
        .and_then(|chain: &MeshLodChain| chain.get_levels().first())
        .map(Mesh3D::get_bounds)
        .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-0.5), Vec3::splat(0.5)));
    let candidate_bounds: AxisAlignedBox3D = transform.transform_bounds(local_bounds);
    if !tracker.can_place_static(candidate_bounds, CITY_ECO_STATIC_CLEARANCE_M) {
        return None;
    }
    if violates_city_corridors(candidate_bounds, allow_overhead) {
        return None;
    }
    if avoid_river_water {
        let bmin: Vec3 = candidate_bounds.get_min();
        let bmax: Vec3 = candidate_bounds.get_max();
        let corners: [(f32, f32); 5] = [
            (
                (bmin.get_x() + bmax.get_x()) * 0.5,
                (bmin.get_z() + bmax.get_z()) * 0.5,
            ),
            (bmin.get_x(), bmin.get_z()),
            (bmax.get_x(), bmin.get_z()),
            (bmin.get_x(), bmax.get_z()),
            (bmax.get_x(), bmax.get_z()),
        ];
        for &(cx, cz) in corners.iter() {
            if river_signed_distance(cx, cz) < 0.85 || cx > 142.0 {
                return None;
            }
        }
    }
    let idx: usize = world.spawn_object(name, mesh_id, transform, material, true);
    let spawned_bounds: AxisAlignedBox3D = world
        .get_objects()
        .get(idx)
        .map(SceneObject3D::get_world_bounds)
        .unwrap_or(candidate_bounds);
    tracker.reserve_static(spawned_bounds);
    Some(idx)
}

/// Spawns an animated visual ecosystem object (`ray_trace_caster = false`, `solid_collider = true`) with explicit dynamic routing flag `is_dynamic`.
///
/// # Arguments
///
/// - `&mut World3D` - Target scene world.
/// - `&str` - Scene object name.
/// - `usize` - Registered `mesh_id`.
/// - `Transform3D` - Initial world transform.
/// - `PbrMaterial` - Initial PBR material.
/// - `bool` - Whether this animated object routes through the dynamic list (`true` for multi-part articulated flying birds, `false` for non-overlapping clouds/reeds/water ribbons).
///
/// # Returns
///
/// - `usize` - Spawned scene object index.
fn spawn_animated_eco_prop(
    world: &mut World3D,
    name: &str,
    mesh_id: usize,
    transform: Transform3D,
    material: PbrMaterial,
    is_dynamic: bool,
) -> usize {
    let idx: usize = world.spawn_object(name, mesh_id, transform, material, false);
    let _: bool = world.set_object_collidable(idx, true);
    if is_dynamic {
        let _: bool = world.set_object_dynamic(idx, true);
    }
    idx
}

/// Evaluates the glowing active or dimmed off PBR material for a traffic signal lens.
///
/// # Arguments
///
/// - `TrafficLightPhase3D` - Lens color channel (`Red`, `Amber`, or `Green`).
/// - `bool` - `true` when this lens is actively illuminated.
///
/// # Returns
///
/// - `PbrMaterial` - HDR emissive active lens or dark tinted unlit lens material.
#[must_use]
fn traffic_lens_material(lens_kind: TrafficLightPhase3D, active: bool) -> PbrMaterial {
    match (lens_kind, active) {
        (TrafficLightPhase3D::Red, true) => PbrMaterial::neon(Color::hex(0xEF4444), 3.6),
        (TrafficLightPhase3D::Amber, true) => PbrMaterial::neon(Color::hex(0xF59E0B), 3.4),
        (TrafficLightPhase3D::Green, true) => PbrMaterial::neon(Color::hex(0x10B981), 3.6),
        (TrafficLightPhase3D::Red, false) => {
            PbrMaterial::pbr(Color::hex(0x450A0A), 0.12, 0.28, 0.25)
        }
        (TrafficLightPhase3D::Amber, false) => {
            PbrMaterial::pbr(Color::hex(0x451A03), 0.12, 0.28, 0.25)
        }
        (TrafficLightPhase3D::Green, false) => {
            PbrMaterial::pbr(Color::hex(0x064E3B), 0.12, 0.28, 0.25)
        }
    }
}

/// Applies the active illumination phase materials to a `TrafficSignalUnit3D`'s three dynamic lenses inside `world`.
///
/// # Arguments
///
/// - `&mut World3D` - Scene world owning the lens objects.
/// - `&mut TrafficSignalUnit3D` - Signal unit whose lenses are updated.
/// - `TrafficLightPhase3D` - Target illumination phase.
fn apply_traffic_signal_phase(
    world: &mut World3D,
    unit: &mut TrafficSignalUnit3D,
    phase: TrafficLightPhase3D,
) {
    let red_mat: PbrMaterial =
        traffic_lens_material(TrafficLightPhase3D::Red, phase == TrafficLightPhase3D::Red);
    let amber_mat: PbrMaterial = traffic_lens_material(
        TrafficLightPhase3D::Amber,
        phase == TrafficLightPhase3D::Amber,
    );
    let green_mat: PbrMaterial = traffic_lens_material(
        TrafficLightPhase3D::Green,
        phase == TrafficLightPhase3D::Green,
    );
    let objs: &mut Vec<SceneObject3D> = world.get_mut_objects();
    if let Some(obj) = objs.get_mut(unit.get_red_obj_idx()) {
        obj.set_material(red_mat);
    }
    if let Some(obj) = objs.get_mut(unit.get_amber_obj_idx()) {
        obj.set_material(amber_mat);
    }
    if let Some(obj) = objs.get_mut(unit.get_green_obj_idx()) {
        obj.set_material(green_mat);
    }
    unit.set_active_phase(phase);
}

/// Attempts to place one brick or terraced limestone perimeter skyline building and increments `serial` on success.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city.
/// - `&mut CityOccupancyTracker3D` - Static overlap prevention tracker.
/// - `&CityEcoMeshKit3D` - Registered ecosystem prototype meshes.
/// - `&mut usize` - Running perimeter building counter incremented when placement succeeds.
/// - `(f32, f32)` - World horizontal coordinates `(pos_x, pos_z)`.
/// - `(f32, f32, f32)` - Building dimensions `(width, height, depth)` in meters.
/// - `(bool, usize)` - `(use_brick, palette_index)` architectural facade selection.
fn try_place_perimeter_building(
    world: &mut World3D,
    tracker: &mut CityOccupancyTracker3D,
    kit: &CityEcoMeshKit3D,
    serial: &mut usize,
    pos_xz: (f32, f32),
    dims: (f32, f32, f32),
    style: (bool, usize),
) {
    let brick_palettes: [PbrMaterial; 3] = [
        PbrMaterial::pbr(Color::hex(0x9A4B3A), 0.10, 0.56, 0.22)
            .with_surface_detail(SurfaceDetailMode::MasonryBrick),
        PbrMaterial::pbr(Color::hex(0x884232), 0.12, 0.58, 0.20)
            .with_surface_detail(SurfaceDetailMode::MasonryBrick),
        PbrMaterial::pbr(Color::hex(0xA86A4D), 0.12, 0.54, 0.24)
            .with_surface_detail(SurfaceDetailMode::MasonryBrick),
    ];
    let facade_palettes: [PbrMaterial; 4] = [
        PbrMaterial::pbr(Color::hex(0xB5A38C), 0.24, 0.36, 0.38)
            .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        PbrMaterial::pbr(Color::hex(0x1E4B7A), 0.78, 0.12, 0.76)
            .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        PbrMaterial::pbr(Color::hex(0x1E293B), 0.84, 0.12, 0.80)
            .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        PbrMaterial::pbr(Color::hex(0x145350), 0.72, 0.14, 0.72)
            .with_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
    ];
    let (use_brick, pal_idx): (bool, usize) = style;
    let mesh_id: usize = if use_brick {
        kit.get_midrise_brick()
    } else {
        kit.get_terrace_stone()
    };
    let mat: PbrMaterial = if use_brick {
        brick_palettes[pal_idx % brick_palettes.len()]
    } else {
        facade_palettes[pal_idx % facade_palettes.len()]
    };
    let cur_serial: usize = *serial;
    let name: String = format!("{ECO_PREFIX_PERIMETER_BLDG}_{cur_serial}");
    let placed: Option<usize> = try_spawn_static_eco(
        world,
        tracker,
        &name,
        mesh_id,
        Transform3D::new(
            Vec3::new(pos_xz.0, 0.0, pos_xz.1),
            0.0,
            Vec3::new(dims.0, dims.1, dims.2),
        ),
        mat,
        (false, true),
    );
    if placed.is_some() {
        *serial = cur_serial + 1;
    }
}

/// Populates dense edge-to-edge urban perimeter buildings and distant green coastal horizon hills filling all four map edges and corners.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city.
/// - `&mut CityOccupancyTracker3D` - Static overlap prevention tracker.
/// - `&CityEcoMeshKit3D` - Registered ecosystem prototype meshes.
/// - `&mut CityEcosystemSummary3D` - Summary counter accumulator.
fn populate_perimeter_skyline_and_hills(
    world: &mut World3D,
    tracker: &mut CityOccupancyTracker3D,
    kit: &CityEcoMeshKit3D,
    summary: &mut CityEcosystemSummary3D,
) {
    let mut bldg_serial: usize = 0;
    let mut z_cursor: f32 = -288.0;
    while z_cursor <= 288.0 {
        let row_h: f32 = 22.0 + (((bldg_serial * 11) % 5) as f32) * 7.5;
        let use_brick_outer: bool = bldg_serial.is_multiple_of(2);
        let pal_outer: usize = bldg_serial;
        try_place_perimeter_building(
            world,
            tracker,
            kit,
            &mut bldg_serial,
            (-140.5, z_cursor),
            (14.2, row_h, 15.2),
            (use_brick_outer, pal_outer),
        );
        if (z_cursor - (-118.0)).abs() > 18.0 && (z_cursor - 118.0).abs() > 18.0 {
            let inner_h: f32 = 18.0 + (((bldg_serial * 7) % 4) as f32) * 6.5;
            let use_brick_inner: bool = !bldg_serial.is_multiple_of(3);
            let pal_inner: usize = bldg_serial + 1;
            try_place_perimeter_building(
                world,
                tracker,
                kit,
                &mut bldg_serial,
                (-122.0, z_cursor + 4.0),
                (12.5, inner_h, 13.0),
                (use_brick_inner, pal_inner),
            );
        }
        z_cursor += 24.0;
    }
    let west_mid_z_coords: [f32; 10] = [
        -234.0, -206.0, -178.0, -148.0, -124.0, 108.0, 142.0, 174.0, 206.0, 236.0,
    ];
    for (idx, &wz) in west_mid_z_coords.iter().enumerate() {
        let h_val: f32 = 28.0 + ((idx * 5) % 4) as f32 * 8.0;
        try_place_perimeter_building(
            world,
            tracker,
            kit,
            &mut bldg_serial,
            (-48.0, wz),
            (13.5, h_val, 14.0),
            (idx.is_multiple_of(3), idx + 2),
        );
    }
    let mut x_cursor: f32 = -132.0;
    while x_cursor <= 126.0 {
        let n_h: f32 = 26.0 + (((bldg_serial * 9) % 5) as f32) * 8.0;
        let use_brick_n: bool = bldg_serial % 2 == 1;
        let pal_n: usize = bldg_serial;
        try_place_perimeter_building(
            world,
            tracker,
            kit,
            &mut bldg_serial,
            (x_cursor, -296.0),
            (15.0, n_h, 15.0),
            (use_brick_n, pal_n),
        );
        let s_h: f32 = 24.0 + (((bldg_serial * 13) % 5) as f32) * 7.5;
        let use_brick_s: bool = bldg_serial.is_multiple_of(2);
        let pal_s: usize = bldg_serial + 2;
        try_place_perimeter_building(
            world,
            tracker,
            kit,
            &mut bldg_serial,
            (x_cursor + 4.0, 296.0),
            (15.0, s_h, 15.0),
            (use_brick_s, pal_s),
        );
        x_cursor += 24.0;
    }
    let corner_specs: [(f32, f32, f32, f32, bool); 10] = [
        (-124.0, -242.0, 14.0, 34.0, false),
        (-124.0, 242.0, 14.0, 32.0, true),
        (-22.0, -242.0, 13.5, 40.0, false),
        (-22.0, 242.0, 13.5, 38.0, true),
        (114.0, -236.0, 13.0, 32.0, false),
        (114.0, 236.0, 13.0, 30.0, false),
        (128.0, -218.0, 12.0, 24.0, true),
        (128.0, 218.0, 12.0, 24.0, true),
        (22.0, -238.0, 13.0, 36.0, false),
        (22.0, 238.0, 13.0, 34.0, true),
    ];
    for (idx, &(cx, cz, cw, ch, use_brick)) in corner_specs.iter().enumerate() {
        try_place_perimeter_building(
            world,
            tracker,
            kit,
            &mut bldg_serial,
            (cx, cz),
            (cw, ch, cw),
            (use_brick, idx),
        );
    }
    summary.set_perimeter_building_count(bldg_serial);
    let hill_specs: [(f32, f32, f32, f32, f32); 10] = [
        (-154.0, -244.0, 8.2, 18.0, 44.0),
        (-154.0, -162.0, 8.2, 22.0, 48.0),
        (-154.0, -68.0, 8.2, 19.0, 46.0),
        (-154.0, 48.0, 8.2, 21.0, 48.0),
        (-154.0, 168.0, 8.2, 20.0, 46.0),
        (-154.0, 250.0, 8.2, 18.0, 44.0),
        (-74.0, -311.0, 44.0, 19.0, 12.0),
        (46.0, -311.0, 48.0, 21.0, 12.0),
        (-74.0, 311.0, 44.0, 18.0, 12.0),
        (46.0, 311.0, 48.0, 20.0, 12.0),
    ];
    let hill_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F6B3C), 0.84)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut hill_count: usize = 0;
    for (idx, &(hx, hz, sx, sy, sz)) in hill_specs.iter().enumerate() {
        let name: String = format!("{ECO_PREFIX_COASTAL_HILL}_{idx}");
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &name,
            kit.get_coastal_hill(),
            Transform3D::new(Vec3::new(hx, 0.0, hz), 0.0, Vec3::new(sx, sy, sz)),
            hill_mat,
            (false, false),
        );
        if placed.is_some() {
            hill_count += 1;
        }
    }
    summary.set_coastal_hill_count(hill_count);
}

/// Populates live animated traffic signals, overhead highway directional gantries, roadside regulatory signs, and urban sidewalk street furniture.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city.
/// - `&mut CityOccupancyTracker3D` - Static overlap prevention tracker.
/// - `&CityEcoMeshKit3D` - Registered ecosystem prototype meshes.
/// - `&mut CityEcosystemState3D` - State receiving live `traffic_signals` and summary telemetry.
fn populate_traffic_signals_and_furniture(
    world: &mut World3D,
    tracker: &mut CityOccupancyTracker3D,
    kit: &CityEcoMeshKit3D,
    eco_state: &mut CityEcosystemState3D,
) {
    let pole_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x334155), 0.34);
    let signal_specs: [(f32, f32, f32, f32); 10] = [
        (11.2, -8.0, PI, 0.0),
        (-11.2, 24.0, 0.0, 0.0),
        (11.2, -60.0, PI, 5.5),
        (-11.2, -90.0, 0.0, 5.5),
        (-11.2, 54.0, 0.0, 9.5),
        (11.2, 104.0, PI, 9.5),
        (116.8, -88.0, 0.0, 3.0),
        (116.8, -32.0, 0.0, 7.5),
        (116.8, 42.0, 0.0, 11.0),
        (116.8, 102.0, 0.0, 2.0),
    ];
    let mut signal_count: usize = 0;
    for (idx, &(px, pz, yaw, offset_secs)) in signal_specs.iter().enumerate() {
        let pole_tr: Transform3D = Transform3D::new(Vec3::new(px, 0.0, pz), yaw, Vec3::splat(1.0));
        let pole_name: String = format!("{ECO_PREFIX_TRAFFIC_POLE}_{idx}");
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &pole_name,
            kit.get_traffic_pole(),
            pole_tr,
            pole_mat,
            (true, true),
        );
        if placed.is_none() {
            continue;
        }
        let rot_q: Quat = pole_tr.get_rotation();
        let lens_local_x: f32 = 3.10;
        let lens_local_z: f32 = 0.255;
        let red_pos: Vec3 = Vec3::new(px, 0.0, pz).add(rot_q.rotate_vec3(Vec3::new(
            lens_local_x,
            5.72,
            lens_local_z,
        )));
        let amber_pos: Vec3 = Vec3::new(px, 0.0, pz).add(rot_q.rotate_vec3(Vec3::new(
            lens_local_x,
            5.42,
            lens_local_z,
        )));
        let green_pos: Vec3 = Vec3::new(px, 0.0, pz).add(rot_q.rotate_vec3(Vec3::new(
            lens_local_x,
            5.12,
            lens_local_z,
        )));
        let red_idx: usize = world.spawn_object(
            &format!("{ECO_PREFIX_TRAFFIC_RED}_{idx}"),
            kit.get_traffic_lens(),
            Transform3D::new(red_pos, yaw, Vec3::splat(1.0)),
            traffic_lens_material(TrafficLightPhase3D::Red, false),
            false,
        );
        let _: bool = world.set_object_collidable(red_idx, true);
        let amber_idx: usize = world.spawn_object(
            &format!("{ECO_PREFIX_TRAFFIC_AMBER}_{idx}"),
            kit.get_traffic_lens(),
            Transform3D::new(amber_pos, yaw, Vec3::splat(1.0)),
            traffic_lens_material(TrafficLightPhase3D::Amber, false),
            false,
        );
        let _: bool = world.set_object_collidable(amber_idx, true);
        let green_idx: usize = world.spawn_object(
            &format!("{ECO_PREFIX_TRAFFIC_GREEN}_{idx}"),
            kit.get_traffic_lens(),
            Transform3D::new(green_pos, yaw, Vec3::splat(1.0)),
            traffic_lens_material(TrafficLightPhase3D::Green, true),
            false,
        );
        let _: bool = world.set_object_collidable(green_idx, true);
        for &lens_id in [red_idx, amber_idx, green_idx].iter() {
            if let Some(lens_obj) = world.get_objects().get(lens_id) {
                tracker.reserve_static(lens_obj.get_world_bounds());
            }
        }
        let init_phase: TrafficLightPhase3D =
            TrafficLightPhase3D::from_cycle_time(0.0, offset_secs);
        let mut unit: TrafficSignalUnit3D =
            TrafficSignalUnit3D::new(red_idx, amber_idx, green_idx, offset_secs, init_phase);
        apply_traffic_signal_phase(world, &mut unit, init_phase);
        eco_state.get_mut_traffic_signals().push(unit);
        signal_count += 1;
    }
    eco_state
        .get_mut_summary()
        .set_traffic_light_count(signal_count);
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x94A3B8), 0.32);
    let gantry_specs: [(f32, f32); 3] = [(0.0, -54.0), (0.0, 84.0), (128.0, -28.0)];
    let mut gantry_count: usize = 0;
    for (idx, &(gx, gz)) in gantry_specs.iter().enumerate() {
        let leg_l: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_GANTRY_LEG}_l_{idx}"),
            kit.get_gantry_leg(),
            Transform3D::new(Vec3::new(gx - 11.4, 0.0, gz), 0.0, Vec3::splat(1.0)),
            steel_mat,
            (false, true),
        );
        let leg_r: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_GANTRY_LEG}_r_{idx}"),
            kit.get_gantry_leg(),
            Transform3D::new(Vec3::new(gx + 11.4, 0.0, gz), 0.0, Vec3::splat(1.0)),
            steel_mat,
            (false, true),
        );
        if leg_l.is_some() && leg_r.is_some() {
            let beam: Option<usize> = try_spawn_static_eco(
                world,
                tracker,
                &format!("{ECO_PREFIX_GANTRY_SIGN}_{idx}"),
                kit.get_gantry_sign(),
                Transform3D::new(Vec3::new(gx, 6.85, gz), 0.0, Vec3::splat(1.0)),
                steel_mat,
                (true, false),
            );
            if beam.is_some() {
                gantry_count += 1;
            }
        }
    }
    eco_state
        .get_mut_summary()
        .set_directional_gantry_count(gantry_count);
    let sign_specs: [(f32, f32, f32, RoadsideSignKind3D); 24] = [
        (11.4, -14.0, PI, RoadsideSignKind3D::CrosswalkDiamond),
        (-11.4, 2.0, 0.0, RoadsideSignKind3D::DirectionalBlade),
        (11.4, 24.0, PI, RoadsideSignKind3D::SpeedLimit),
        (-11.4, -58.0, 0.0, RoadsideSignKind3D::StopOctagon),
        (11.4, -68.0, PI, RoadsideSignKind3D::DirectionalBlade),
        (-11.4, 30.0, 0.0, RoadsideSignKind3D::CrosswalkDiamond),
        (11.4, 56.0, PI, RoadsideSignKind3D::StopOctagon),
        (-11.4, 92.0, 0.0, RoadsideSignKind3D::SpeedLimit),
        (11.4, 114.0, PI, RoadsideSignKind3D::DirectionalBlade),
        (-11.4, -112.0, 0.0, RoadsideSignKind3D::SpeedLimit),
        (11.4, -112.0, PI, RoadsideSignKind3D::StopOctagon),
        (-11.4, 118.0, 0.0, RoadsideSignKind3D::CrosswalkDiamond),
        (11.4, 88.0, PI, RoadsideSignKind3D::SpeedLimit),
        (116.6, -108.0, 0.0, RoadsideSignKind3D::SpeedLimit),
        (139.4, -56.0, PI, RoadsideSignKind3D::CrosswalkDiamond),
        (116.6, -12.0, 0.0, RoadsideSignKind3D::DirectionalBlade),
        (139.4, 26.0, PI, RoadsideSignKind3D::StopOctagon),
        (116.6, 76.0, 0.0, RoadsideSignKind3D::SpeedLimit),
        (139.4, 112.0, PI, RoadsideSignKind3D::DirectionalBlade),
        (116.6, 122.0, 0.0, RoadsideSignKind3D::StopOctagon),
        (
            river_center_x(-10.0) + 12.2,
            -10.0,
            FRAC_PI_2,
            RoadsideSignKind3D::DirectionalBlade,
        ),
        (
            river_center_x(10.0) - 12.2,
            10.0,
            -FRAC_PI_2,
            RoadsideSignKind3D::CrosswalkDiamond,
        ),
        (
            river_center_x(-108.0) + 12.2,
            -108.0,
            FRAC_PI_2,
            RoadsideSignKind3D::DirectionalBlade,
        ),
        (
            river_center_x(128.0) + 12.2,
            128.0,
            FRAC_PI_2,
            RoadsideSignKind3D::CrosswalkDiamond,
        ),
    ];
    let mut sign_count: usize = 0;
    for (idx, &(sx, sz, yaw, kind)) in sign_specs.iter().enumerate() {
        let mesh_id: usize = match kind {
            RoadsideSignKind3D::StopOctagon => kit.get_sign_stop(),
            RoadsideSignKind3D::CrosswalkDiamond => kit.get_sign_crosswalk(),
            RoadsideSignKind3D::SpeedLimit => kit.get_sign_speed(),
            RoadsideSignKind3D::DirectionalBlade => kit.get_sign_wayfinding(),
        };
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_ROAD_SIGN}_{idx}"),
            mesh_id,
            Transform3D::new(Vec3::new(sx, 0.0, sz), yaw, Vec3::splat(1.0)),
            steel_mat,
            (false, true),
        );
        if placed.is_some() {
            sign_count += 1;
        }
    }
    eco_state
        .get_mut_summary()
        .set_roadside_sign_count(sign_count);
    let mut furniture_count: usize = 0;
    let bin_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x475569), 0.38);
    let bin_coords: [(f32, f32); 18] = [
        (11.8, -5.0),
        (11.8, -32.0),
        (-11.8, 20.0),
        (11.8, 20.0),
        (-11.8, -64.0),
        (11.8, -54.0),
        (-11.8, 52.0),
        (11.8, 52.0),
        (-11.8, 96.0),
        (11.8, 96.0),
        (-11.8, -116.0),
        (11.8, -116.0),
        (116.2, -52.0),
        (139.4, -52.0),
        (116.2, 2.0),
        (139.4, 2.0),
        (116.2, 82.0),
        (139.4, 82.0),
    ];
    for (idx, &(bx, bz)) in bin_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TRASH_BIN}_{idx}"),
            kit.get_trash_bin(),
            Transform3D::new(Vec3::new(bx, 0.0, bz), 0.0, Vec3::splat(1.0)),
            bin_mat,
            (false, true),
        );
        if placed.is_some() {
            furniture_count += 1;
        }
    }
    let bench_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x9A5B32), 0.72);
    let bench_specs: [(f32, f32, f32); 16] = [
        (-12.8, 0.0, FRAC_PI_2),
        (12.8, -2.0, -FRAC_PI_2),
        (-12.8, 26.0, FRAC_PI_2),
        (12.8, 30.0, -FRAC_PI_2),
        (-12.8, 72.0, FRAC_PI_2),
        (12.8, -66.0, -FRAC_PI_2),
        (12.8, -90.0, -FRAC_PI_2),
        (115.2, -62.0, FRAC_PI_2),
        (139.8, -28.0, -FRAC_PI_2),
        (139.8, 28.0, -FRAC_PI_2),
        (139.8, 84.0, -FRAC_PI_2),
        (river_center_x(-40.0) + 12.4, -40.0, -FRAC_PI_2),
        (river_center_x(-70.0) + 12.4, -70.0, -FRAC_PI_2),
        (river_center_x(26.0) + 12.4, 26.0, -FRAC_PI_2),
        (river_center_x(64.0) + 12.4, 64.0, -FRAC_PI_2),
        (river_center_x(148.0) - 12.4, 148.0, FRAC_PI_2),
    ];
    for (idx, &(bx, bz, yaw)) in bench_specs.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_BENCH}_{idx}"),
            kit.get_park_bench(),
            Transform3D::new(Vec3::new(bx, 0.0, bz), yaw, Vec3::splat(1.0)),
            bench_mat,
            (false, true),
        );
        if placed.is_some() {
            furniture_count += 1;
        }
    }
    let bollard_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x64748B), 0.30);
    let bollard_coords: [(f32, f32); 18] = [
        (10.9, -11.0),
        (10.9, -9.5),
        (-10.9, 21.5),
        (-10.9, 23.0),
        (10.9, 4.0),
        (10.9, 5.5),
        (-10.9, 56.5),
        (-10.9, 58.0),
        (10.9, -62.0),
        (10.9, -83.0),
        (-10.9, 88.0),
        (10.9, 43.0),
        (117.1, -45.0),
        (138.9, -45.0),
        (117.1, 45.0),
        (138.9, 45.0),
        (117.1, -90.0),
        (117.1, 98.0),
    ];
    for (idx, &(bx, bz)) in bollard_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_BOLLARD}_{idx}"),
            kit.get_bollard(),
            Transform3D::new(Vec3::new(bx, 0.0, bz), 0.0, Vec3::splat(1.0)),
            bollard_mat,
            (false, true),
        );
        if placed.is_some() {
            furniture_count += 1;
        }
    }
    let hydrant_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xDC2626), 0.22, 0.34, 0.32);
    let hydrant_coords: [(f32, f32); 12] = [
        (-11.3, 4.0),
        (11.3, 2.0),
        (11.3, -38.0),
        (-11.3, -52.0),
        (-11.3, 72.0),
        (11.3, 72.0),
        (-11.3, 108.0),
        (11.3, -96.0),
        (116.7, -72.0),
        (139.3, -24.0),
        (116.7, 34.0),
        (139.3, 106.0),
    ];
    for (idx, &(hx, hz)) in hydrant_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_HYDRANT}_{idx}"),
            kit.get_fire_hydrant(),
            Transform3D::new(Vec3::new(hx, 0.0, hz), 0.0, Vec3::splat(1.0)),
            hydrant_mat,
            (false, true),
        );
        if placed.is_some() {
            furniture_count += 1;
        }
    }
    let shelter_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x334155), 0.30);
    let shelter_specs: [(f32, f32, f32); 6] = [
        (13.0, -30.0, -FRAC_PI_2),
        (13.0, -60.0, -FRAC_PI_2),
        (-13.0, 60.0, FRAC_PI_2),
        (-13.0, 104.0, FRAC_PI_2),
        (115.0, 6.0, FRAC_PI_2),
        (115.0, -82.0, FRAC_PI_2),
    ];
    for (idx, &(sx, sz, yaw)) in shelter_specs.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_BUS_SHELTER}_{idx}"),
            kit.get_bus_shelter(),
            Transform3D::new(Vec3::new(sx, 0.0, sz), yaw, Vec3::splat(1.0)),
            shelter_mat,
            (false, true),
        );
        if placed.is_some() {
            furniture_count += 1;
        }
    }
    let lamp_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x1E293B), 0.36);
    let river_lamp_zs: [f32; 10] = [
        -196.0, -148.0, -88.0, -32.0, 22.0, 62.0, 96.0, 148.0, 192.0, 232.0,
    ];
    for (idx, &lz) in river_lamp_zs.iter().enumerate() {
        let side: f32 = if idx.is_multiple_of(2) { 1.0 } else { -1.0 };
        let lx: f32 = river_center_x(lz) + side * 10.4;
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_PROMENADE_LAMP}_{idx}"),
            kit.get_promenade_lamp(),
            Transform3D::new(Vec3::new(lx, 0.0, lz), FRAC_PI_2, Vec3::splat(1.0)),
            lamp_mat,
            (false, true),
        );
        if placed.is_some() {
            furniture_count += 1;
        }
    }
    eco_state
        .get_mut_summary()
        .set_street_furniture_count(furniture_count);
}

/// Populates the three drivable arched river bridges, the arched pedestrian footbridge, stepped mossy embankments, and dynamic shimmering river water ribbons.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city.
/// - `&mut CityOccupancyTracker3D` - Static overlap prevention tracker.
/// - `&CityEcoMeshKit3D` - Registered ecosystem prototype meshes.
/// - `&mut CityEcosystemState3D` - State receiving dynamic `river_water_objects` and structure counts.
fn populate_river_and_bridges(
    world: &mut World3D,
    tracker: &mut CityOccupancyTracker3D,
    kit: &CityEcoMeshKit3D,
    eco_state: &mut CityEcosystemState3D,
) {
    let bridge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.72)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let mut struct_count: usize = 0;
    for (b_idx, &bz) in RIVER_ROAD_BRIDGE_Z.iter().enumerate() {
        let rcx: f32 = river_center_x(bz);
        for (s_idx, &dz) in [-6.1_f32, 6.1_f32].iter().enumerate() {
            let placed: Option<usize> = try_spawn_static_eco(
                world,
                tracker,
                &format!("{ECO_PREFIX_BRIDGE}_{b_idx}_{s_idx}"),
                kit.get_bridge_parapet(),
                Transform3D::new(Vec3::new(rcx, 0.0, bz + dz), 0.0, Vec3::splat(1.0)),
                bridge_mat,
                (false, false),
            );
            if placed.is_some() {
                struct_count += 1;
            }
        }
    }
    let foot_cx: f32 = river_center_x(RIVER_FOOTBRIDGE_Z);
    let foot_placed: Option<usize> = try_spawn_static_eco(
        world,
        tracker,
        &format!("{ECO_PREFIX_BRIDGE}_foot"),
        kit.get_footbridge(),
        Transform3D::new(
            Vec3::new(foot_cx, 0.0, RIVER_FOOTBRIDGE_Z),
            0.0,
            Vec3::splat(1.0),
        ),
        bridge_mat,
        (false, false),
    );
    if foot_placed.is_some() {
        struct_count += 1;
    }
    let emb_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x78716C), 0.78)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let emb_zs: [f32; 14] = [
        -228.0, -196.0, -162.0, -140.0, -94.0, -76.0, -34.0, -16.0, 22.0, 52.0, 82.0, 146.0, 180.0,
        214.0,
    ];
    let mut emb_serial: usize = 0;
    for &ez in emb_zs.iter() {
        let rcx: f32 = river_center_x(ez);
        let tangent_dx: f32 = river_center_x(ez + 4.0) - river_center_x(ez - 4.0);
        let bank_yaw: f32 = tangent_dx.atan2(8.0);
        for &side in [-1.0_f32, 1.0_f32].iter() {
            let placed: Option<usize> = try_spawn_static_eco(
                world,
                tracker,
                &format!("{ECO_PREFIX_EMBANKMENT}_{emb_serial}"),
                kit.get_river_embankment(),
                Transform3D::new(
                    Vec3::new(rcx + side * 8.15, 0.0, ez),
                    bank_yaw,
                    Vec3::splat(1.0),
                ),
                emb_mat,
                (false, false),
            );
            if placed.is_some() {
                emb_serial += 1;
                struct_count += 1;
            }
        }
    }
    eco_state
        .get_mut_summary()
        .set_river_structure_count(struct_count);
    let river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E7490), 0.08, 0.08, 0.84)
        .with_surface_detail(SurfaceDetailMode::RiverWater);
    let ribbon_zs: [f32; 14] = [
        -244.0, -220.0, -196.0, -172.0, -148.0, -90.0, -28.0, 26.0, 52.0, 78.0, 152.0, 178.0,
        204.0, 230.0,
    ];
    for (idx, &rz) in ribbon_zs.iter().enumerate() {
        let rcx: f32 = river_center_x(rz);
        let tangent_dx: f32 = river_center_x(rz + 6.0) - river_center_x(rz - 6.0);
        let flow_yaw: f32 = tangent_dx.atan2(12.0);
        let tr: Transform3D =
            Transform3D::new(Vec3::new(rcx, 0.022, rz), flow_yaw, Vec3::splat(1.0));
        let local_b: AxisAlignedBox3D = world
            .get_mesh_library()
            .get(kit.get_river_ribbon())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-0.5), Vec3::splat(0.5)));
        let cand_b: AxisAlignedBox3D = tr.transform_bounds(local_b);
        if !tracker.can_place_static(cand_b, 0.04) {
            continue;
        }
        let obj_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_RIVER_WATER}_{idx}"),
            kit.get_river_ribbon(),
            tr,
            river_mat,
            false,
        );
        tracker.reserve_static(cand_b);
        eco_state.get_mut_river_water_objects().push(obj_idx);
    }
    let ribbon_count: usize = eco_state.get_river_water_objects().len();
    eco_state
        .get_mut_summary()
        .set_river_water_ribbon_count(ribbon_count);
}

/// Populates five distinct new 3D botanical tree species (Oak, Italian Cypress, Weeping Willow, Cherry Blossom, Coastal Pine) plus shrubs, boxwood hedges, flowerbeds, riverside reeds, boulders, and grass clumps.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city.
/// - `&mut CityOccupancyTracker3D` - Static overlap prevention tracker.
/// - `&CityEcoMeshKit3D` - Registered ecosystem prototype meshes.
/// - `&mut CityEcosystemState3D` - State receiving wind-sway props and botanical telemetry.
fn populate_botanical_ecosystem(
    world: &mut World3D,
    tracker: &mut CityOccupancyTracker3D,
    kit: &CityEcoMeshKit3D,
    eco_state: &mut CityEcosystemState3D,
) {
    let oak_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F7A3E), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let cypress_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x1B5439), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let willow_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x659E54), 0.76)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let cherry_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF472B6), 0.72)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let pine_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x225E41), 0.80)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut tree_count: usize = 0;
    let oak_coords: [(f32, f32, f32); 14] = [
        (-62.0, -216.0, 1.12),
        (-62.0, -182.0, 1.10),
        (-62.0, -146.0, 1.04),
        (-58.0, -78.0, 1.12),
        (-58.0, -16.0, 1.08),
        (-58.0, 56.0, 1.10),
        (-62.0, 148.0, 1.05),
        (-62.0, 186.0, 1.12),
        (-62.0, 222.0, 1.08),
        (-108.0, -188.0, 1.14),
        (-108.0, 188.0, 1.10),
        (24.0, -214.0, 1.06),
        (64.0, -220.0, 1.12),
        (64.0, 220.0, 1.10),
    ];
    for (idx, &(tx, tz, sc)) in oak_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TREE_OAK}_{idx}"),
            kit.get_tree_oak(),
            Transform3D::new(Vec3::new(tx, 0.0, tz), (idx as f32) * 1.1, Vec3::splat(sc)),
            oak_mat,
            (false, true),
        );
        if placed.is_some() {
            tree_count += 1;
        }
    }
    let cypress_coords: [(f32, f32, f32); 14] = [
        (-34.0, -110.0, 1.08),
        (-34.0, -78.0, 1.12),
        (-34.0, -48.0, 1.10),
        (-34.0, -16.0, 1.06),
        (-34.0, 16.0, 1.08),
        (-34.0, 62.0, 1.10),
        (-34.0, 96.0, 1.12),
        (-34.0, 134.0, 1.06),
        (-34.0, -148.0, 1.10),
        (-34.0, -188.0, 1.12),
        (-34.0, 178.0, 1.08),
        (114.0, -168.0, 1.06),
        (114.0, 168.0, 1.08),
        (24.0, 214.0, 1.10),
    ];
    for (idx, &(tx, tz, sc)) in cypress_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TREE_CYPRESS}_{idx}"),
            kit.get_tree_cypress(),
            Transform3D::new(Vec3::new(tx, 0.0, tz), (idx as f32) * 0.7, Vec3::splat(sc)),
            cypress_mat,
            (false, true),
        );
        if placed.is_some() {
            tree_count += 1;
        }
    }
    let willow_zs: [(f32, f32); 16] = [
        (-242.0, 1.0),
        (-238.0, -1.0),
        (-214.0, 1.0),
        (-210.0, -1.0),
        (-178.0, 1.0),
        (-176.0, -1.0),
        (-148.0, 1.0),
        (-150.0, -1.0),
        (-62.0, 1.0),
        (-26.0, -1.0),
        (36.0, 1.0),
        (66.0, -1.0),
        (158.0, 1.0),
        (164.0, -1.0),
        (194.0, 1.0),
        (228.0, -1.0),
    ];
    for (idx, &(wz, side)) in willow_zs.iter().enumerate() {
        let wx: f32 = river_center_x(wz) + side * 12.2;
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TREE_WILLOW}_{idx}"),
            kit.get_tree_willow(),
            Transform3D::new(
                Vec3::new(wx, 0.0, wz),
                (idx as f32) * 1.3,
                Vec3::splat(1.04),
            ),
            willow_mat,
            (false, true),
        );
        if placed.is_some() {
            tree_count += 1;
        }
    }
    let cherry_coords: [(f32, f32, f32); 14] = [
        (river_center_x(-166.0) + 16.5, -166.0, 1.05),
        (river_center_x(-204.0) + 16.5, -204.0, 1.08),
        (river_center_x(166.0) + 16.5, 166.0, 1.05),
        (river_center_x(204.0) + 16.5, 204.0, 1.08),
        (-16.0, 56.0, 0.96),
        (16.0, 26.0, 0.96),
        (16.0, -32.0, 0.96),
        (16.0, -86.0, 0.96),
        (-56.0, -110.0, 1.04),
        (-56.0, 96.0, 1.04),
        (64.0, 28.0, 1.08),
        (64.0, -96.0, 1.06),
        (64.0, -172.0, 1.06),
        (64.0, 172.0, 1.06),
    ];
    for (idx, &(cx, cz, sc)) in cherry_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TREE_CHERRY}_{idx}"),
            kit.get_tree_cherry(),
            Transform3D::new(Vec3::new(cx, 0.0, cz), (idx as f32) * 0.9, Vec3::splat(sc)),
            cherry_mat,
            (false, true),
        );
        if placed.is_some() {
            tree_count += 1;
        }
    }
    let pine_coords: [(f32, f32, f32); 18] = [
        (-108.0, -238.0, 1.14),
        (-108.0, -204.0, 1.12),
        (-108.0, -164.0, 1.15),
        (-108.0, 164.0, 1.15),
        (-108.0, 204.0, 1.12),
        (-108.0, 238.0, 1.14),
        (-74.0, -240.0, 1.12),
        (-36.0, -234.0, 1.10),
        (10.0, -228.0, 1.10),
        (42.0, -236.0, 1.12),
        (88.0, -236.0, 1.12),
        (-74.0, 240.0, 1.12),
        (-36.0, 234.0, 1.10),
        (10.0, 228.0, 1.10),
        (42.0, 236.0, 1.12),
        (88.0, 236.0, 1.12),
        (-58.0, -242.0, 1.12),
        (-58.0, 242.0, 1.12),
    ];
    for (idx, &(px, pz, sc)) in pine_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TREE_PINE}_{idx}"),
            kit.get_tree_pine(),
            Transform3D::new(Vec3::new(px, 0.0, pz), (idx as f32) * 0.8, Vec3::splat(sc)),
            pine_mat,
            (false, true),
        );
        if placed.is_some() {
            tree_count += 1;
        }
    }
    eco_state.get_mut_summary().set_tree_count(tree_count);
    eco_state
        .get_mut_summary()
        .set_distinct_tree_species_count(6);
    let shrub_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2D7339), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let hedge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x266B37), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let flower_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F7D3B), 0.76)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut shrub_hedge_count: usize = 0;
    let shrub_coords: [(f32, f32); 16] = [
        (-14.6, -6.0),
        (14.6, -6.0),
        (-14.6, 20.0),
        (14.6, 20.0),
        (-14.6, -54.0),
        (14.6, -54.0),
        (-14.6, 78.0),
        (14.6, 78.0),
        (river_center_x(-84.0) + 11.4, -84.0),
        (river_center_x(-42.0) + 11.4, -42.0),
        (river_center_x(16.0) + 11.4, 16.0),
        (river_center_x(62.0) + 11.4, 62.0),
        (river_center_x(-144.0) - 11.4, -144.0),
        (river_center_x(-28.0) - 11.4, -28.0),
        (river_center_x(44.0) - 11.4, 44.0),
        (river_center_x(164.0) - 11.4, 164.0),
    ];
    for (idx, &(sx, sz)) in shrub_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_SHRUB}_{idx}"),
            kit.get_shrub(),
            Transform3D::new(Vec3::new(sx, 0.0, sz), (idx as f32) * 0.9, Vec3::splat(1.0)),
            shrub_mat,
            (false, true),
        );
        if placed.is_some() {
            shrub_hedge_count += 1;
        }
    }
    let hedge_specs: [(f32, f32, f32); 10] = [
        (-13.8, -10.0, FRAC_PI_2),
        (13.8, -10.0, FRAC_PI_2),
        (-13.8, 14.0, FRAC_PI_2),
        (13.8, 14.0, FRAC_PI_2),
        (-13.8, -68.0, FRAC_PI_2),
        (13.8, -68.0, FRAC_PI_2),
        (114.2, -32.0, FRAC_PI_2),
        (114.2, 34.0, FRAC_PI_2),
        (64.0, 20.0, 0.0),
        (64.0, -84.0, 0.0),
    ];
    for (idx, &(hx, hz, yaw)) in hedge_specs.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_HEDGE}_{idx}"),
            kit.get_boxwood_hedge(),
            Transform3D::new(Vec3::new(hx, 0.0, hz), yaw, Vec3::splat(1.0)),
            hedge_mat,
            (false, true),
        );
        if placed.is_some() {
            shrub_hedge_count += 1;
        }
    }
    eco_state
        .get_mut_summary()
        .set_shrub_and_hedge_count(shrub_hedge_count);
    let flower_coords: [(f32, f32, f32); 20] = [
        (14.6, 2.0, FRAC_PI_2),
        (14.6, -24.0, FRAC_PI_2),
        (14.6, -50.0, FRAC_PI_2),
        (14.6, 36.0, FRAC_PI_2),
        (14.6, 86.0, FRAC_PI_2),
        (-14.6, 36.0, FRAC_PI_2),
        (-14.6, 86.0, FRAC_PI_2),
        (-14.6, -58.0, FRAC_PI_2),
        (-14.6, -110.0, FRAC_PI_2),
        (river_center_x(-180.0) + 12.2, -180.0, FRAC_PI_2),
        (river_center_x(-154.0) - 12.2, -154.0, FRAC_PI_2),
        (river_center_x(-50.0) + 12.2, -50.0, FRAC_PI_2),
        (river_center_x(16.0) + 12.2, 16.0, FRAC_PI_2),
        (river_center_x(48.0) - 12.2, 48.0, FRAC_PI_2),
        (river_center_x(156.0) + 12.2, 156.0, FRAC_PI_2),
        (river_center_x(184.0) - 12.2, 184.0, FRAC_PI_2),
        (64.0, 34.0, 0.0),
        (64.0, -98.0, 0.0),
        (64.0, -180.0, 0.0),
        (64.0, 180.0, 0.0),
    ];
    let mut flower_count: usize = 0;
    for (idx, &(fx, fz, yaw)) in flower_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_FLOWERBED}_{idx}"),
            kit.get_flowerbed(),
            Transform3D::new(Vec3::new(fx, 0.0, fz), yaw, Vec3::splat(1.0)),
            flower_mat,
            (false, true),
        );
        if placed.is_some() {
            flower_count += 1;
        }
    }
    eco_state
        .get_mut_summary()
        .set_flowerbed_count(flower_count);
    let mut ground_flora_count: usize = 0;
    let reed_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x4D8B48), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let reed_zs: [f32; 14] = [
        -238.0, -206.0, -172.0, -138.0, -96.0, -70.0, -30.0, 26.0, 56.0, 88.0, 148.0, 184.0, 218.0,
        240.0,
    ];
    for (idx, &rz) in reed_zs.iter().enumerate() {
        let side: f32 = if idx.is_multiple_of(2) { 1.0 } else { -1.0 };
        let rx: f32 = river_center_x(rz) + side * 6.45;
        let base_pos: Vec3 = Vec3::new(rx, 0.0, rz);
        let base_yaw: f32 = (idx as f32) * 0.85;
        let base_scale: Vec3 = Vec3::splat(1.05);
        let tr: Transform3D = Transform3D::new(base_pos, base_yaw, base_scale);
        let local_b: AxisAlignedBox3D = world
            .get_mesh_library()
            .get(kit.get_river_reeds())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-0.5), Vec3::splat(0.5)));
        let cand_b: AxisAlignedBox3D = tr.transform_bounds(local_b);
        if !tracker.can_place_static(cand_b, 0.16) {
            continue;
        }
        let obj_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_REED}_{idx}"),
            kit.get_river_reeds(),
            tr,
            reed_mat,
            false,
        );
        tracker.reserve_static(cand_b);
        eco_state
            .get_mut_wind_sway_props()
            .push(WindSwayProp3D::new(
                obj_idx,
                base_pos,
                base_yaw,
                base_scale,
                (idx as f32) * 0.95,
                0.095,
            ));
        ground_flora_count += 1;
    }
    let boulder_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x64748B), 0.82)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let boulder_zs: [f32; 12] = [
        -234.0, -188.0, -144.0, -86.0, -40.0, 18.0, 48.0, 78.0, 142.0, 174.0, 208.0, 236.0,
    ];
    for (idx, &bz) in boulder_zs.iter().enumerate() {
        let side: f32 = if idx.is_multiple_of(2) { -1.0 } else { 1.0 };
        let bx: f32 = river_center_x(bz) + side * 10.6;
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_BOULDER}_{idx}"),
            kit.get_river_boulder(),
            Transform3D::new(
                Vec3::new(bx, 0.0, bz),
                (idx as f32) * 1.2,
                Vec3::splat(1.08),
            ),
            boulder_mat,
            (false, true),
        );
        if placed.is_some() {
            ground_flora_count += 1;
        }
    }
    let grass_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x469244), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let grass_coords: [(f32, f32); 30] = [
        (river_center_x(-154.0) + 14.4, -154.0),
        (river_center_x(-92.0) + 14.4, -92.0),
        (river_center_x(-36.0) + 14.4, -36.0),
        (river_center_x(28.0) + 14.4, 28.0),
        (river_center_x(72.0) + 14.4, 72.0),
        (river_center_x(160.0) + 14.4, 160.0),
        (river_center_x(-162.0) - 14.4, -162.0),
        (river_center_x(-68.0) - 14.4, -68.0),
        (river_center_x(14.0) - 14.4, 14.0),
        (river_center_x(66.0) - 14.4, 66.0),
        (-56.0, -162.0),
        (-56.0, 128.0),
        (-56.0, -96.0),
        (-56.0, -44.0),
        (-56.0, 22.0),
        (-56.0, 84.0),
        (-56.0, 198.0),
        (60.0, -146.0),
        (68.0, 142.0),
        (64.0, -124.0),
        (-62.0, -230.0),
        (-62.0, -200.0),
        (-62.0, -132.0),
        (-62.0, 168.0),
        (-62.0, 206.0),
        (-62.0, 234.0),
        (-32.0, -220.0),
        (-32.0, 220.0),
        (42.0, -220.0),
        (42.0, 220.0),
    ];
    for (idx, &(gx, gz)) in grass_coords.iter().enumerate() {
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_GRASS}_{idx}"),
            kit.get_grass_clump(),
            Transform3D::new(
                Vec3::new(gx, 0.0, gz),
                (idx as f32) * 0.7,
                Vec3::splat(1.15),
            ),
            grass_mat,
            (false, true),
        );
        if placed.is_some() {
            ground_flora_count += 1;
        }
    }
    eco_state
        .get_mut_summary()
        .set_ground_flora_and_boulder_count(ground_flora_count);
}

/// Populates drifting 3D volumetric cumulus cloud clusters and `BoidsFlockSolver`-driven flapping 3D bird flocks across the sky dome.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city.
/// - `&CityEcoMeshKit3D` - Registered ecosystem prototype meshes.
/// - `&mut CityEcosystemState3D` - State receiving cloud instances, `BoidsFlockSolver` agents, and articulated bird handles.
fn populate_sky_clouds_and_birds(
    world: &mut World3D,
    kit: &CityEcoMeshKit3D,
    eco_state: &mut CityEcosystemState3D,
) {
    let cloud_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF8FAFC), 0.92)
        .with_surface_detail(SurfaceDetailMode::VolumetricCloud);
    let cloud_specs: [(f32, f32, f32, f32, bool); 20] = [
        (-96.0, 80.0, -210.0, 1.55, true),
        (-28.0, 84.0, -168.0, 1.45, false),
        (46.0, 86.0, -195.0, 1.65, true),
        (132.0, 82.0, -162.0, 1.40, false),
        (236.0, 84.0, -184.0, 1.70, true),
        (-102.0, 82.0, -88.0, 1.48, false),
        (-16.0, 88.0, -96.0, 1.62, true),
        (82.0, 90.0, -68.0, 1.38, false),
        (198.0, 82.0, -76.0, 1.68, true),
        (-88.0, 84.0, 18.0, 1.54, true),
        (24.0, 92.0, 32.0, 1.46, false),
        (146.0, 86.0, 44.0, 1.60, true),
        (264.0, 82.0, 26.0, 1.52, false),
        (-94.0, 82.0, 134.0, 1.58, true),
        (-8.0, 88.0, 152.0, 1.44, false),
        (104.0, 84.0, 146.0, 1.66, true),
        (228.0, 80.0, 168.0, 1.50, false),
        (-62.0, 86.0, 232.0, 1.56, true),
        (68.0, 82.0, 224.0, 1.42, false),
        (194.0, 88.0, 238.0, 1.64, true),
    ];
    for (idx, &(cx, cy, cz, sc, is_large)) in cloud_specs.iter().enumerate() {
        let mesh_id: usize = if is_large {
            kit.get_cloud_large()
        } else {
            kit.get_cloud_puff()
        };
        let pos: Vec3 = Vec3::new(cx, cy, cz);
        let base_scale: Vec3 = Vec3::new(sc * 1.15, sc * 0.92, sc);
        let yaw_rad: f32 = (idx as f32) * 0.55;
        let obj_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_CLOUD}_{idx}"),
            mesh_id,
            Transform3D::new(pos, yaw_rad, base_scale),
            cloud_mat,
            false,
        );
        let speed_x: f32 = 1.65 + ((idx % 4) as f32) * 0.35;
        let speed_z: f32 = 0.28 + ((idx % 3) as f32) * 0.14;
        eco_state.get_mut_clouds().push(CumulusCloudInstance3D::new(
            obj_idx,
            pos,
            Vec3::new(speed_x, 0.0, speed_z),
            base_scale,
            yaw_rad,
            (idx as f32) * 0.72,
        ));
    }
    let cloud_count: usize = eco_state.get_clouds().len();
    eco_state
        .get_mut_summary()
        .set_cumulus_cloud_count(cloud_count);
    let skyline_obstacles: [(f32, f32, f32, f32); 4] = [
        (64.0, 38.0, -34.0, 14.0),
        (64.0, 36.0, 56.0, 14.0),
        (-22.0, 32.0, -4.0, 12.0),
        (22.0, 32.0, -4.0, 12.0),
    ];
    for &(ox, oy, oz, radius) in skyline_obstacles.iter() {
        eco_state
            .get_mut_bird_flock()
            .add_obstacle(BoidsObstacle3D::new(Vec3::new(ox, oy, oz), radius));
    }
    eco_state
        .get_mut_bird_flock()
        .set_goal(Some(Vec3::new(-18.0, 32.0, -48.0)));
    let body_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF8FAFC), 0.60);
    let wing_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xE2E8F0), 0.58);
    let bird_total: usize = 16;
    for idx in 0..bird_total {
        let flock_id: usize = idx / 8;
        let local_i: f32 = (idx % 8) as f32;
        let angle: f32 = local_i * TAU / 8.0;
        let center: Vec3 = if flock_id == 0 {
            Vec3::new(-52.0, 29.0, -44.0)
        } else {
            Vec3::new(-94.0, 33.0, 18.0)
        };
        let pos: Vec3 = Vec3::new(
            center.get_x() + angle.cos() * 14.0,
            center.get_y() + (local_i * 0.9).sin() * 3.2,
            center.get_z() + angle.sin() * 14.0,
        );
        let vel: Vec3 = Vec3::new(-angle.sin() * 11.5, 0.3, angle.cos() * 11.5);
        let agent: BoidsAgent3D = BoidsAgent3D::new(pos, vel, 15.5, 11.0);
        let boid_index: usize = eco_state.get_mut_bird_flock().add_agent(agent);
        let scale: f32 = 0.85 + ((idx % 4) as f32) * 0.14;
        let init_tr: Transform3D = Transform3D::new(pos, 0.0, Vec3::splat(scale));
        let body_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_BIRD_BODY}_{idx}"),
            kit.get_bird_body(),
            init_tr,
            body_mat,
            true,
        );
        let wing_l_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_BIRD_WING_L}_{idx}"),
            kit.get_bird_wing_left(),
            init_tr,
            wing_mat,
            true,
        );
        let wing_r_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_BIRD_WING_R}_{idx}"),
            kit.get_bird_wing_right(),
            init_tr,
            wing_mat,
            true,
        );
        eco_state.get_mut_birds().push(FlockingBirdInstance3D::new(
            boid_index,
            body_idx,
            wing_l_idx,
            wing_r_idx,
            2.35 + ((idx % 5) as f32) * 0.22,
            (idx as f32) * 0.85,
            scale,
        ));
    }
    let bird_count: usize = eco_state.get_birds().len();
    eco_state
        .get_mut_summary()
        .set_flocking_bird_count(bird_count);
}

/// Populates the open-world city with dense edge-to-edge urban perimeter skyline, coastal hills, working traffic signals, highway gantries, roadside signs, urban street furniture, scenic winding river bridges and embankments, five new botanical tree species with full understory flora, volumetric cumulus clouds, and `BoidsFlockSolver` flocking birds.
///
/// # Arguments
///
/// - `&mut World3D` - Target open-world city to enrich in place (idempotent).
pub fn populate_city_ecosystem_and_furniture(world: &mut World3D) {
    if world.get_city_ecosystem().get_populated() {
        return;
    }
    let kit: CityEcoMeshKit3D = register_city_eco_mesh_kit(world);
    let mut tracker: CityOccupancyTracker3D = CityOccupancyTracker3D::from_world(world);
    let mut eco_state: CityEcosystemState3D = CityEcosystemState3D::default();
    populate_perimeter_skyline_and_hills(world, &mut tracker, &kit, eco_state.get_mut_summary());
    populate_traffic_signals_and_furniture(world, &mut tracker, &kit, &mut eco_state);
    populate_river_and_bridges(world, &mut tracker, &kit, &mut eco_state);
    populate_botanical_ecosystem(world, &mut tracker, &kit, &mut eco_state);
    populate_sky_clouds_and_birds(world, &kit, &mut eco_state);
    eco_state.set_populated(true);
    world.set_city_ecosystem(eco_state);
    step_city_ecosystem(world, 0.016, 0.0);
}

/// Updates an existing `SceneObject3D`'s transform and cached world AABB in place with zero heap allocation.
///
/// # Arguments
///
/// - `&mut [SceneObject3D]` - Mutable scene object slice.
/// - `&[MeshLodChain]` - Registered mesh library slice for local bounds lookup.
/// - `usize` - Target object index.
/// - `Transform3D` - Newly computed world-space transform.
fn apply_dynamic_transform_in_place(
    objects: &mut [SceneObject3D],
    mesh_library: &[MeshLodChain],
    obj_idx: usize,
    transform: Transform3D,
) {
    if let Some(obj) = objects.get_mut(obj_idx) {
        obj.set_transform(transform);
        let local_bounds: AxisAlignedBox3D = mesh_library
            .get(obj.get_mesh_id())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-0.5), Vec3::splat(0.5)));
        obj.set_world_bounds(transform.transform_bounds(local_bounds));
    }
}

/// Advances live traffic lights (Red -> Green -> Amber cycling), drifting volumetric cumulus clouds, `BoidsFlockSolver`-driven flapping 3D birds, shimmering river surface ribbons, and wind-swaying riverside reeds with zero steady-state allocations.
///
/// # Arguments
///
/// - `&mut World3D` - Active 3D city world.
/// - `f32` - Simulation step delta in seconds.
/// - `f32` - Continuous elapsed world time in seconds.
pub fn step_city_ecosystem(world: &mut World3D, dt_secs: f32, time_secs: f32) {
    if !world.get_city_ecosystem().get_populated() {
        return;
    }
    let dt: f32 = dt_secs.clamp(0.0, 0.1);
    let mut eco_state: CityEcosystemState3D = take(world.get_mut_city_ecosystem());
    let mut any_visual_updated: bool = false;
    for unit in eco_state.get_mut_traffic_signals().iter_mut() {
        let next_phase: TrafficLightPhase3D =
            TrafficLightPhase3D::from_cycle_time(time_secs, unit.get_phase_offset_secs());
        if next_phase != unit.get_active_phase() {
            apply_traffic_signal_phase(world, unit, next_phase);
            any_visual_updated = true;
        }
    }
    let orbit_x: f32 = -78.0 + (time_secs * 0.14).sin() * 34.0;
    let orbit_y: f32 = 31.5 + (time_secs * 0.27).sin() * 6.5;
    let orbit_z: f32 = (time_secs * 0.09).cos() * 112.0;
    eco_state
        .get_mut_bird_flock()
        .set_goal(Some(Vec3::new(orbit_x, orbit_y, orbit_z)));
    if dt > 1.0e-5 {
        eco_state.get_mut_bird_flock().step(dt);
    }
    for agent in eco_state.get_mut_bird_flock().get_mut_agents().iter_mut() {
        let mut pos: Vec3 = agent.get_position();
        let mut vel: Vec3 = agent.get_velocity();
        if pos.get_x() < -126.0 {
            pos.set_x(-126.0);
            vel.set_x(vel.get_x().abs().max(4.0));
        } else if pos.get_x() > -28.0 {
            pos.set_x(-28.0);
            vel.set_x(-vel.get_x().abs().max(4.0));
        }
        if pos.get_y() < 22.0 {
            pos.set_y(22.0);
            vel.set_y(vel.get_y().abs().max(1.5));
        } else if pos.get_y() > 46.0 {
            pos.set_y(46.0);
            vel.set_y(-vel.get_y().abs().max(1.5));
        }
        if pos.get_z() < -226.0 {
            pos.set_z(-226.0);
            vel.set_z(vel.get_z().abs().max(4.0));
        } else if pos.get_z() > 226.0 {
            pos.set_z(226.0);
            vel.set_z(-vel.get_z().abs().max(4.0));
        }
        agent.set_position(pos);
        agent.set_velocity(vel);
    }
    let is_wet_weather: bool = world.is_wet_asphalt();
    let World3D {
        objects,
        mesh_library,
        ..
    } = world;
    let objs_slice: &mut [SceneObject3D] = objects.as_mut_slice();
    let meshes_slice: &[MeshLodChain] = mesh_library.as_slice();
    for cloud in eco_state.get_mut_clouds().iter_mut() {
        let mut pos: Vec3 = cloud
            .get_position()
            .add(cloud.get_drift_velocity().scale(dt));
        if pos.get_x() > 368.0 {
            pos.set_x(-124.0);
        } else if pos.get_x() < -126.0 {
            pos.set_x(364.0);
        }
        if pos.get_z() > 274.0 {
            pos.set_z(-274.0);
        } else if pos.get_z() < -274.0 {
            pos.set_z(274.0);
        }
        cloud.set_position(pos);
        let bob_y: f32 = (time_secs * 0.35 + cloud.get_bob_phase()).sin() * 0.65;
        let tr: Transform3D = Transform3D::new(
            Vec3::new(pos.get_x(), pos.get_y() + bob_y, pos.get_z()),
            cloud.get_yaw_rad(),
            cloud.get_base_scale(),
        );
        apply_dynamic_transform_in_place(objs_slice, meshes_slice, cloud.get_object_index(), tr);
        any_visual_updated = true;
    }
    let agents_slice: &[BoidsAgent3D] = eco_state.get_bird_flock().get_agents().as_slice();
    for bird in eco_state.get_birds().iter() {
        let Some(agent) = agents_slice.get(bird.get_boid_index()) else {
            continue;
        };
        let pos: Vec3 = agent.get_position();
        let vel: Vec3 = agent.get_velocity();
        let horiz_speed: f32 = vel.get_x().hypot(vel.get_z()).max(0.01);
        let yaw_rad: f32 = (-vel.get_x()).atan2(-vel.get_z());
        let pitch_rad: f32 = (vel.get_y() / horiz_speed).atan().clamp(-0.42, 0.42);
        let bank_rad: f32 = ((vel.get_x() * 0.035).sin() * 0.24).clamp(-0.32, 0.32);
        let body_rot: Quat = Quat::from_euler_yxz(yaw_rad, pitch_rad, bank_rad);
        let scale_v: Vec3 = Vec3::splat(bird.get_scale());
        let body_tr: Transform3D = Transform3D::from_trs(pos, body_rot, scale_v);
        apply_dynamic_transform_in_place(
            objs_slice,
            meshes_slice,
            bird.get_body_obj_idx(),
            body_tr,
        );
        let flap_angle: f32 =
            (time_secs * bird.get_flap_hz() * TAU + bird.get_flap_phase()).sin() * 0.62 + 0.08;
        let left_rot: Quat =
            body_rot.mul_quat(Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), -flap_angle));
        let right_rot: Quat =
            body_rot.mul_quat(Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), flap_angle));
        apply_dynamic_transform_in_place(
            objs_slice,
            meshes_slice,
            bird.get_left_wing_obj_idx(),
            Transform3D::from_trs(pos, left_rot, scale_v),
        );
        apply_dynamic_transform_in_place(
            objs_slice,
            meshes_slice,
            bird.get_right_wing_obj_idx(),
            Transform3D::from_trs(pos, right_rot, scale_v),
        );
        any_visual_updated = true;
    }
    for sway in eco_state.get_wind_sway_props().iter() {
        let wind_ang: f32 =
            (time_secs * 1.9 + sway.get_sway_phase()).sin() * sway.get_sway_amplitude();
        let rot: Quat = Quat::from_euler_yxz(sway.get_base_yaw_rad(), wind_ang * 0.65, wind_ang);
        let tr: Transform3D =
            Transform3D::from_trs(sway.get_base_position(), rot, sway.get_base_scale());
        apply_dynamic_transform_in_place(objs_slice, meshes_slice, sway.get_object_index(), tr);
        any_visual_updated = true;
    }
    let base_glint: f32 = if is_wet_weather { 0.035 } else { 0.05 };
    let glint_wave: f32 = base_glint + 0.045 * (time_secs * 1.65).sin();
    for (idx, &river_idx) in eco_state.get_river_water_objects().iter().enumerate() {
        if let Some(obj) = objs_slice.get_mut(river_idx) {
            let phase_glint: f32 = (glint_wave
                + 0.025 * ((time_secs * 1.2 + (idx as f32) * 0.7).cos()))
            .clamp(0.03, 0.14);
            let mut mat: PbrMaterial = obj.get_material();
            mat.set_roughness(phase_glint);
            obj.set_material(mat);
        }
    }
    world.set_city_ecosystem(eco_state);
    if any_visual_updated {
        world.bump_world_revision();
    }
}
