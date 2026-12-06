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

/// Computes the unsigned horizontal distance in meters from `(world_x, world_z)` to the winding river centerline or north/south estuary centerline (matches all 6 rendering backends).
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Unsigned distance in meters to the nearest river centerline (`999.0` far outside).
#[must_use]
pub fn river_channel_distance(world_east: f32, world_north: f32) -> f32 {
    let river_center: f32 = river_center_x(world_north);
    let dist_main: f32 = if world_north.abs() < 274.0 {
        (world_east - river_center).abs()
    } else {
        999.0
    };
    let estuary_offset: f32 = 4.5 * (world_east * 0.032).sin();
    let flare_ratio: f32 = ((world_east - 130.0) / 30.0).clamp(0.0, 1.0);
    let flare_smooth: f32 = flare_ratio * flare_ratio * (3.0 - 2.0 * flare_ratio);
    let flare_expand: f32 = flare_smooth * 7.2;
    let dist_estuary_north: f32 = if world_east >= river_center - 6.0 && world_east <= 162.0 {
        ((world_north - (-RIVER_ESTUARY_ABS_Z + estuary_offset)).abs() - flare_expand).max(0.0)
    } else {
        999.0
    };
    let dist_estuary_south: f32 = if world_east >= river_center - 6.0 && world_east <= 162.0 {
        ((world_north - (RIVER_ESTUARY_ABS_Z + estuary_offset)).abs() - flare_expand).max(0.0)
    } else {
        999.0
    };
    dist_main.min(dist_estuary_north.min(dist_estuary_south))
}

/// Returns `true` when `(world_east, world_north)` lies on one of the three flat drivable road bridge decks crossing the winding river.
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `bool` - `true` on any road bridge deck span.
#[must_use]
pub fn is_on_river_bridge_deck(world_east: f32, world_north: f32) -> bool {
    if world_north.abs() >= 274.0 {
        return false;
    }
    let river_center: f32 = river_center_x(world_north);
    if (world_east - river_center).abs() >= 11.4 {
        return false;
    }
    RIVER_ROAD_BRIDGE_Z
        .iter()
        .any(|&bridge_north: &f32| (world_north - bridge_north).abs() <= 4.45)
}

/// Evaluates the carved 3D riverbed terrain elevation in meters at `(world_east, world_north)` (`-2.20m` at channel center, smooth `~22 deg` drivable banks rising to `0.0m` at `dist >= 10.6m`).
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Terrain elevation in meters (`<= 0.0`).
#[must_use]
pub fn river_bed_height(world_east: f32, world_north: f32) -> f32 {
    let dist_river: f32 = river_channel_distance(world_east, world_north);
    let mut river_elev: f32 = if dist_river >= RIVER_BANK_TOP_HALF_WIDTH_METERS {
        0.0
    } else {
        let span: f32 =
            (RIVER_BANK_TOP_HALF_WIDTH_METERS - RIVER_BED_FLAT_HALF_WIDTH_METERS).max(0.1);
        let bank_ratio: f32 =
            ((dist_river - RIVER_BED_FLAT_HALF_WIDTH_METERS) / span).clamp(0.0, 1.0);
        let smooth: f32 = bank_ratio * bank_ratio * (3.0 - 2.0 * bank_ratio);
        RIVER_BED_MAX_DEPTH_ELEV * (1.0 - smooth)
    };
    if world_east > 142.0 && river_elev < RIVER_WATER_SURFACE_ELEV {
        let delta_ratio: f32 = ((world_east - 142.0) / 18.0).clamp(0.0, 1.0);
        let delta_smooth: f32 = delta_ratio * delta_ratio * (3.0 - 2.0 * delta_ratio);
        river_elev += (RIVER_WATER_SURFACE_ELEV - river_elev) * delta_smooth;
    }
    let (spine_dist, _): (f32, f32) = World3D::loop_lateral_offset(world_east, world_north);
    if world_east > 143.6 && spine_dist > 78.0 {
        let bay_east_ratio: f32 = ((world_east - 143.6) / 2.2).clamp(0.0, 1.0);
        let bay_east_smooth: f32 = bay_east_ratio * bay_east_ratio * (3.0 - 2.0 * bay_east_ratio);
        let bay_spine_ratio: f32 = ((spine_dist - 78.0) / 1.4).clamp(0.0, 1.0);
        let bay_spine_smooth: f32 =
            bay_spine_ratio * bay_spine_ratio * (3.0 - 2.0 * bay_spine_ratio);
        let bay_elev: f32 = RIVER_WATER_SURFACE_ELEV * bay_east_smooth * bay_spine_smooth;
        river_elev = river_elev.min(bay_elev);
    }
    river_elev
}

/// Evaluates whether `(world_east, world_north)` lies over navigable river or ocean water and returns `(water_elev, wave_pitch_rad, wave_roll_rad)` for buoyant amphibious vehicles.
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
/// - `f32` - Vehicle's current world-space Y elevation in meters.
/// - `f32` - Elapsed simulation time in seconds for live analytical waves.
///
/// # Returns
///
/// - `Option<(f32, f32, f32)>` - Water surface elevation and analytical wave pitch/roll in radians when over water.
#[must_use]
pub fn sample_water_surface_at(
    world_east: f32,
    world_north: f32,
    current_elev: f32,
    time_secs: f32,
) -> Option<(f32, f32, f32)> {
    if current_elev > -0.22 && is_on_river_bridge_deck(world_east, world_north) {
        return None;
    }
    let (spine_dist, _): (f32, f32) = World3D::loop_lateral_offset(world_east, world_north);
    let in_ocean_bay: bool = world_east >= CITY_EAST_OCEAN_MIN_X - 0.35 && spine_dist > 78.2;
    let dist_river: f32 = river_channel_distance(world_east, world_north);
    let in_river: bool = dist_river <= RIVER_WATER_HALF_WIDTH_M + 0.85;
    if !in_ocean_bay && !in_river {
        return None;
    }
    let ocean_blend: f32 = if in_ocean_bay {
        ((world_east - 142.0) / 14.0).clamp(0.35, 1.0)
    } else {
        ((world_east - 130.0) / 24.0).clamp(0.0, 0.5)
    };
    let phase_one: f32 = world_east * 0.23 + world_north * 0.11 - time_secs * 1.35;
    let phase_two: f32 = -world_east * 0.17 + world_north * 0.31 - time_secs * 1.78;
    let phase_three: f32 = world_east * 0.48 + world_north * 0.34 - time_secs * 1.95;
    let wave_amp: f32 = 0.032 + 0.048 * ocean_blend;
    let wave_heave: f32 =
        (phase_one.sin() * 0.52 + phase_two.sin() * 0.34 + phase_three.sin() * 0.14) * wave_amp;
    let slope_east: f32 = (phase_one.cos() * 0.23 * 0.52 - phase_two.cos() * 0.17 * 0.34
        + phase_three.cos() * 0.48 * 0.14)
        * (wave_amp * 1.65);
    let slope_north: f32 = (phase_one.cos() * 0.11 * 0.52
        + phase_two.cos() * 0.31 * 0.34
        + phase_three.cos() * 0.34 * 0.14)
        * (wave_amp * 1.65);
    Some((
        RIVER_WATER_SURFACE_ELEV + wave_heave,
        slope_north.clamp(-0.08, 0.08),
        slope_east.clamp(-0.08, 0.08),
    ))
}

/// Evaluates the top drivable city surface elevation in meters at `(world_east, world_north)` (`0.0m` on flat ground and road bridges, down to `-2.20m` in the carved river channel).
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Surface elevation in meters.
#[must_use]
pub fn city_terrain_height(world_east: f32, world_north: f32) -> f32 {
    if is_on_river_bridge_deck(world_east, world_north) {
        return 0.0;
    }
    river_bed_height(world_east, world_north)
}

/// Evaluates the context-aware vehicle support height in meters so cars cross road bridges at `y = 0.0` while submerged vehicles pass underneath along the carved riverbed without snapping upward.
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
/// - `f32` - Vehicle's current world-space Y elevation in meters.
///
/// # Returns
///
/// - `f32` - Continuous wheel support elevation in meters.
#[must_use]
pub fn city_vehicle_ground_height(world_east: f32, world_north: f32, current_elev: f32) -> f32 {
    if current_elev > -0.65 && is_on_river_bridge_deck(world_east, world_north) {
        return 0.0;
    }
    river_bed_height(world_east, world_north)
}

/// Builds the adaptive river-carved open-world city terrain mesh with fine sampling across the winding north-south river channel and north/south estuaries and exact smooth terrain normals.
///
/// # Arguments
///
/// - `&str` - Registered mesh name.
/// - `(f32, f32)` - World-space `(east_min, east_max)` bounds.
/// - `(f32, f32)` - World-space `(north_min, north_max)` bounds.
/// - `(f32, f32)` - World-space `(center_east, center_north)` mesh origin.
/// - `PbrMaterial` - Primary terrain PBR material (`RoadSurface`).
///
/// # Returns
///
/// - `Mesh3D` - Carved 3D city ground terrain mesh with real riverbed depth.
#[must_use]
pub fn build_carved_city_ground_mesh(
    name: &str,
    east_bounds: (f32, f32),
    north_bounds: (f32, f32),
    center_xz: (f32, f32),
    material: PbrMaterial,
) -> Mesh3D {
    let mut east_samples: Vec<f32> = Vec::with_capacity(48);
    let mut east_cur: f32 = east_bounds.0;
    while east_cur < east_bounds.1 - 0.1 {
        east_samples.push(east_cur);
        let step: f32 = if (-110.0..=-74.0).contains(&east_cur) {
            2.4
        } else if (138.0..=160.0).contains(&east_cur) {
            4.0
        } else if (-128.0..-110.0).contains(&east_cur)
            || (-74.0..=-56.0).contains(&east_cur)
            || (124.0..138.0).contains(&east_cur)
        {
            9.0
        } else {
            36.0
        };
        east_cur = (east_cur + step).min(east_bounds.1);
    }
    east_samples.push(east_bounds.1);
    let mut north_samples: Vec<f32> = Vec::with_capacity(64);
    let mut north_cur: f32 = north_bounds.0;
    while north_cur < north_bounds.1 - 0.1 {
        north_samples.push(north_cur);
        let abs_north: f32 = north_cur.abs();
        let step: f32 = if (252.0..=280.0).contains(&abs_north) {
            4.0
        } else if abs_north < 252.0 {
            18.0
        } else {
            24.0
        };
        north_cur = (north_cur + step).min(north_bounds.1);
    }
    north_samples.push(north_bounds.1);
    let col_count: usize = east_samples.len();
    let row_count: usize = north_samples.len();
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(col_count * row_count);
    let eps: f32 = 0.65;
    for &world_north in north_samples.iter() {
        for &world_east in east_samples.iter() {
            let world_elev: f32 = river_bed_height(world_east, world_north);
            let nrm: Vec3 = if world_elev < -1.0e-4 {
                let slope_east: f32 = (river_bed_height(world_east + eps, world_north)
                    - river_bed_height(world_east - eps, world_north))
                    / (2.0 * eps);
                let slope_north: f32 = (river_bed_height(world_east, world_north + eps)
                    - river_bed_height(world_east, world_north - eps))
                    / (2.0 * eps);
                Vec3::new(-slope_east, 1.0, -slope_north).normalize()
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            verts.push(Vertex3D::new(
                Vec3::new(
                    world_east - center_xz.0,
                    world_elev,
                    world_north - center_xz.1,
                ),
                nrm,
            ));
        }
    }
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity((col_count - 1) * (row_count - 1) * 2);
    for row_idx in 0..(row_count - 1) {
        let row_curr: u32 = (row_idx * col_count) as u32;
        let row_next: u32 = ((row_idx + 1) * col_count) as u32;
        for col_idx in 0..(col_count - 1) {
            let corner_bl: u32 = row_curr + (col_idx as u32);
            let corner_br: u32 = corner_bl + 1;
            let corner_tl: u32 = row_next + (col_idx as u32);
            let corner_tr: u32 = corner_tl + 1;
            tris.push([corner_bl, corner_tl, corner_br]);
            tris.push([corner_br, corner_tl, corner_tr]);
        }
    }
    let mut mesh: Mesh3D = Mesh3D::from_parts(name.to_string(), verts, tris, material);
    mesh.set_is_closed(false);
    mesh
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

/// Recomputes area-weighted smooth vertex normals across vertex slice `[base_v..]` using triangles `[base_t..]`.
///
/// # Arguments
///
/// - `&mut [Vertex3D]` - Mesh vertex buffer.
/// - `&[[u32; 3]]` - Mesh triangle index buffer.
/// - `usize` - Starting vertex index of the smooth group.
/// - `usize` - Starting triangle index of the smooth group.
fn recompute_eco_smooth_normals(
    verts: &mut [Vertex3D],
    tris: &[[u32; 3]],
    vertex_base: usize,
    tri_base: usize,
) {
    let count: usize = verts.len().saturating_sub(vertex_base);
    if count == 0 {
        return;
    }
    let mut accum: Vec<Vec3> = vec![Vec3::zero(); count];
    for tri in tris[tri_base..].iter() {
        let idx_first: usize = tri[0] as usize;
        let idx_second: usize = tri[1] as usize;
        let idx_third: usize = tri[2] as usize;
        if idx_first.min(idx_second).min(idx_third) < vertex_base {
            continue;
        }
        let pt_first: Vec3 = verts[idx_first].get_position();
        let pt_second: Vec3 = verts[idx_second].get_position();
        let pt_third: Vec3 = verts[idx_third].get_position();
        let face_nrm: Vec3 = pt_second.sub(pt_first).cross(pt_third.sub(pt_first));
        accum[idx_first - vertex_base] = accum[idx_first - vertex_base].add(face_nrm);
        accum[idx_second - vertex_base] = accum[idx_second - vertex_base].add(face_nrm);
        accum[idx_third - vertex_base] = accum[idx_third - vertex_base].add(face_nrm);
    }
    for (offset, normal_sum) in accum.into_iter().enumerate() {
        let len_sq: f32 = normal_sum.dot(normal_sum);
        let nrm: Vec3 = if len_sq > 1.0e-10 {
            normal_sum.scale(1.0 / len_sq.sqrt())
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        verts[vertex_base + offset].set_normal(nrm);
    }
}

/// Appends a smooth surface of revolution around the vertical Y axis centered at `origin` with optional sinusoidal fluting and smooth recomputed normals.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `Vec3` - Center axis origin `(origin_east, origin_elev, origin_north)`.
/// - `&[(f32, f32)]` - Ordered `(local_elev, radius)` lathe profile control points.
/// - `(usize, usize, f32)` - `(radial_segments, flute_count, flute_amplitude)`.
/// - `u16` - Assigned material slot.
fn append_eco_lathe(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    origin: Vec3,
    profile: &[(f32, f32)],
    radial: (usize, usize, f32),
    mat_slot: u16,
) {
    if profile.len() < 2 {
        return;
    }
    let segs: usize = radial.0.max(8);
    let flute_count: f32 = radial.1 as f32;
    let flute_amp: f32 = radial.2;
    let vertex_base: usize = verts.len();
    let tri_base: usize = tris.len();
    let origin_east: f32 = origin.get_x();
    let origin_elev: f32 = origin.get_y();
    let origin_north: f32 = origin.get_z();
    for &(prof_elev, prof_radius) in profile.iter() {
        let radius_base: f32 = prof_radius.max(0.002);
        for seg in 0..segs {
            let theta: f32 = (seg as f32) * TAU / (segs as f32);
            let (sin_ang, cos_ang): (f32, f32) = theta.sin_cos();
            let flute: f32 = if flute_count > 0.0 && flute_amp != 0.0 {
                1.0 + flute_amp * (theta * flute_count).cos()
            } else {
                1.0
            };
            let radius_eff: f32 = radius_base * flute;
            verts.push(Vertex3D::new(
                Vec3::new(
                    origin_east + cos_ang * radius_eff,
                    origin_elev + prof_elev,
                    origin_north + sin_ang * radius_eff,
                ),
                Vec3::new(cos_ang, 0.0, sin_ang),
            ));
        }
    }
    let rings: usize = profile.len();
    for ring in 0..(rings - 1) {
        let ring_curr: u32 = (vertex_base + ring * segs) as u32;
        let ring_next: u32 = (vertex_base + (ring + 1) * segs) as u32;
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            let corner_bl: u32 = ring_curr + (seg as u32);
            let corner_br: u32 = ring_curr + (next as u32);
            let corner_tl: u32 = ring_next + (seg as u32);
            let corner_tr: u32 = ring_next + (next as u32);
            tris.push([corner_bl, corner_tl, corner_br]);
            tris.push([corner_br, corner_tl, corner_tr]);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
        }
    }
    recompute_eco_smooth_normals(verts.as_mut_slice(), tris.as_slice(), vertex_base, tri_base);
    let (bottom_elev, bottom_radius): (f32, f32) = profile[0];
    if bottom_radius > 0.006 {
        let bottom_center: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(
            Vec3::new(origin_east, origin_elev + bottom_elev, origin_north),
            Vec3::new(0.0, -1.0, 0.0),
        ));
        let bottom_ring: u32 = verts.len() as u32;
        for seg in 0..segs {
            let theta: f32 = (seg as f32) * TAU / (segs as f32);
            let (sin_ang, cos_ang): (f32, f32) = theta.sin_cos();
            verts.push(Vertex3D::new(
                Vec3::new(
                    origin_east + cos_ang * bottom_radius,
                    origin_elev + bottom_elev,
                    origin_north + sin_ang * bottom_radius,
                ),
                Vec3::new(0.0, -1.0, 0.0),
            ));
        }
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            tris.push([
                bottom_center,
                bottom_ring + (seg as u32),
                bottom_ring + (next as u32),
            ]);
            tri_mats.push(mat_slot);
        }
    }
    let (top_elev, top_radius): (f32, f32) = profile[rings - 1];
    if top_radius > 0.006 {
        let top_center: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(
            Vec3::new(origin_east, origin_elev + top_elev, origin_north),
            Vec3::new(0.0, 1.0, 0.0),
        ));
        let top_ring: u32 = verts.len() as u32;
        for seg in 0..segs {
            let theta: f32 = (seg as f32) * TAU / (segs as f32);
            let (sin_ang, cos_ang): (f32, f32) = theta.sin_cos();
            verts.push(Vertex3D::new(
                Vec3::new(
                    origin_east + cos_ang * top_radius,
                    origin_elev + top_elev,
                    origin_north + sin_ang * top_radius,
                ),
                Vec3::new(0.0, 1.0, 0.0),
            ));
        }
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            tris.push([
                top_center,
                top_ring + (next as u32),
                top_ring + (seg as u32),
            ]);
            tri_mats.push(mat_slot);
        }
    }
}

/// Appends a smooth curved tapering cylindrical/oval tube swept along 3D spine nodes `points` with smooth recomputed normals and end caps.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `&[(Vec3, f32)]` - Ordered `(position, radius)` spine control stations.
/// - `usize` - Cross-section radial segment count (`>= 5`).
/// - `u16` - Assigned material slot.
fn append_eco_curved_tube(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    points: &[(Vec3, f32)],
    sides: usize,
    mat_slot: u16,
) {
    if points.len() < 2 {
        return;
    }
    let segs: usize = sides.max(5);
    let vertex_base: usize = verts.len();
    let tri_base: usize = tris.len();
    let point_count: usize = points.len();
    let mut prev_normal: Vec3 = Vec3::zero();
    for idx in 0..point_count {
        let pos_cur: Vec3 = points[idx].0;
        let rad_cur: f32 = points[idx].1.max(0.004);
        let tangent_raw: Vec3 = if idx == 0 {
            points[1].0.sub(pos_cur)
        } else if idx + 1 == point_count {
            pos_cur.sub(points[idx - 1].0)
        } else {
            points[idx + 1].0.sub(points[idx - 1].0)
        };
        let tangent_len: f32 = tangent_raw.length();
        let tang: Vec3 = if tangent_len > 1.0e-5 {
            tangent_raw.scale(1.0 / tangent_len)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let frame_normal: Vec3 = if idx == 0 {
            let ref_axis: Vec3 = if tang.get_y().abs() < 0.85 {
                Vec3::new(0.0, 1.0, 0.0)
            } else {
                Vec3::new(1.0, 0.0, 0.0)
            };
            tang.cross(ref_axis).normalize()
        } else {
            let proj: Vec3 = prev_normal.sub(tang.scale(prev_normal.dot(tang)));
            if proj.length_sq() > 1.0e-6 {
                proj.normalize()
            } else {
                let ref_axis: Vec3 = if tang.get_y().abs() < 0.85 {
                    Vec3::new(0.0, 1.0, 0.0)
                } else {
                    Vec3::new(1.0, 0.0, 0.0)
                };
                tang.cross(ref_axis).normalize()
            }
        };
        let frame_binormal: Vec3 = tang.cross(frame_normal).normalize();
        prev_normal = frame_normal;
        for seg in 0..segs {
            let ang: f32 = (seg as f32) * TAU / (segs as f32);
            let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
            let dir: Vec3 = frame_normal
                .scale(cos_ang)
                .add(frame_binormal.scale(sin_ang));
            verts.push(Vertex3D::new(pos_cur.add(dir.scale(rad_cur)), dir));
        }
    }
    for idx in 0..(point_count - 1) {
        let ring_curr: u32 = (vertex_base + idx * segs) as u32;
        let ring_next: u32 = (vertex_base + (idx + 1) * segs) as u32;
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            let corner_bl: u32 = ring_curr + (seg as u32);
            let corner_br: u32 = ring_curr + (next as u32);
            let corner_tl: u32 = ring_next + (seg as u32);
            let corner_tr: u32 = ring_next + (next as u32);
            tris.push([corner_bl, corner_br, corner_tr]);
            tris.push([corner_bl, corner_tr, corner_tl]);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
        }
    }
    recompute_eco_smooth_normals(verts.as_mut_slice(), tris.as_slice(), vertex_base, tri_base);
    let start_center: u32 = verts.len() as u32;
    let start_tang: Vec3 = points[0].0.sub(points[1].0).normalize();
    verts.push(Vertex3D::new(points[0].0, start_tang));
    for seg in 0..segs {
        let next: usize = (seg + 1) % segs;
        tris.push([
            start_center,
            (vertex_base + next) as u32,
            (vertex_base + seg) as u32,
        ]);
        tri_mats.push(mat_slot);
    }
    let end_center: u32 = verts.len() as u32;
    let end_tang: Vec3 = points[point_count - 1]
        .0
        .sub(points[point_count - 2].0)
        .normalize();
    let last_ring: u32 = (vertex_base + (point_count - 1) * segs) as u32;
    verts.push(Vertex3D::new(points[point_count - 1].0, end_tang));
    for seg in 0..segs {
        let next: usize = (seg + 1) % segs;
        tris.push([
            end_center,
            last_ring + (seg as u32),
            last_ring + (next as u32),
        ]);
        tri_mats.push(mat_slot);
    }
}

/// Transforms a local beveled slat cross-section point into 3D world space using the slat's tilted center pose.
///
/// # Arguments
///
/// - `(f32, f32, f32)` - Slat point `(east_coord, local_elev, local_depth)`.
/// - `(f32, f32)` - Cross-section center `(center_elev, center_depth)`.
/// - `(f32, f32)` - Precomputed `(sin_tilt, cos_tilt)`.
///
/// # Returns
///
/// - `Vec3` - Transformed 3D slat vertex position.
#[must_use]
fn transform_eco_slat_point(
    local_coord: (f32, f32, f32),
    center_yz: (f32, f32),
    tilt_sc: (f32, f32),
) -> Vec3 {
    let (east_coord, local_elev, local_depth): (f32, f32, f32) = local_coord;
    let (center_elev, center_depth): (f32, f32) = center_yz;
    let (sin_tilt, cos_tilt): (f32, f32) = tilt_sc;
    Vec3::new(
        east_coord,
        center_elev + local_elev * cos_tilt - local_depth * sin_tilt,
        center_depth + local_elev * sin_tilt + local_depth * cos_tilt,
    )
}

/// Appends a beveled horizontal timber slat or chamfered beam along X with rotated cross-section tilt `tilt_rad` around X.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `(f32, f32)` - `(east_min, east_max)` longitudinal span.
/// - `(f32, f32, f32)` - `(center_elev, center_depth, tilt_rad)` cross-section placement.
/// - `(f32, f32)` - `(half_thickness, half_width)` slat cross-section dimensions.
/// - `u16` - Assigned material slot.
fn append_eco_beveled_slat(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    east_span: (f32, f32),
    pose: (f32, f32, f32),
    dims: (f32, f32),
    mat_slot: u16,
) {
    let (east_min, east_max): (f32, f32) = east_span;
    let (center_elev, center_depth, tilt): (f32, f32, f32) = pose;
    let (half_thick, half_width): (f32, f32) = dims;
    let bev: f32 = (half_thick.min(half_width) * 0.28).max(0.003);
    let tilt_sc: (f32, f32) = tilt.sin_cos();
    let center_yz: (f32, f32) = (center_elev, center_depth);
    let ring_yz: [(f32, f32); 8] = [
        (half_thick, -half_width + bev),
        (half_thick, half_width - bev),
        (half_thick - bev, half_width),
        (-half_thick + bev, half_width),
        (-half_thick, half_width - bev),
        (-half_thick, -half_width + bev),
        (-half_thick + bev, -half_width),
        (half_thick - bev, -half_width),
    ];
    let ring_len: usize = ring_yz.len();
    for idx in 0..ring_len {
        let next_idx: usize = (idx + 1) % ring_len;
        let (elev_curr, depth_curr): (f32, f32) = ring_yz[idx];
        let (elev_next, depth_next): (f32, f32) = ring_yz[next_idx];
        let pt_bl: Vec3 =
            transform_eco_slat_point((east_min, elev_curr, depth_curr), center_yz, tilt_sc);
        let pt_tl: Vec3 =
            transform_eco_slat_point((east_min, elev_next, depth_next), center_yz, tilt_sc);
        let pt_tr: Vec3 =
            transform_eco_slat_point((east_max, elev_next, depth_next), center_yz, tilt_sc);
        let pt_br: Vec3 =
            transform_eco_slat_point((east_max, elev_curr, depth_curr), center_yz, tilt_sc);
        let nrm: Vec3 = pt_br.sub(pt_bl).cross(pt_tl.sub(pt_bl)).normalize();
        let base_idx: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(pt_bl, nrm));
        verts.push(Vertex3D::new(pt_br, nrm));
        verts.push(Vertex3D::new(pt_tr, nrm));
        verts.push(Vertex3D::new(pt_tl, nrm));
        tris.push([base_idx, base_idx + 1, base_idx + 2]);
        tris.push([base_idx, base_idx + 2, base_idx + 3]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
    }
    let left_center: u32 = verts.len() as u32;
    let left_nrm: Vec3 = Vec3::new(-1.0, 0.0, 0.0);
    verts.push(Vertex3D::new(
        Vec3::new(east_min, center_elev, center_depth),
        left_nrm,
    ));
    let left_ring: u32 = verts.len() as u32;
    for &(local_elev, local_depth) in ring_yz.iter() {
        verts.push(Vertex3D::new(
            transform_eco_slat_point((east_min, local_elev, local_depth), center_yz, tilt_sc),
            left_nrm,
        ));
    }
    for idx in 0..ring_len {
        let next_idx: usize = (idx + 1) % ring_len;
        tris.push([
            left_center,
            left_ring + (idx as u32),
            left_ring + (next_idx as u32),
        ]);
        tri_mats.push(mat_slot);
    }
    let right_center: u32 = verts.len() as u32;
    let right_nrm: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    verts.push(Vertex3D::new(
        Vec3::new(east_max, center_elev, center_depth),
        right_nrm,
    ));
    let right_ring: u32 = verts.len() as u32;
    for &(local_elev, local_depth) in ring_yz.iter() {
        verts.push(Vertex3D::new(
            transform_eco_slat_point((east_max, local_elev, local_depth), center_yz, tilt_sc),
            right_nrm,
        ));
    }
    for idx in 0..ring_len {
        let next_idx: usize = (idx + 1) % ring_len;
        tris.push([
            right_center,
            right_ring + (next_idx as u32),
            right_ring + (idx as u32),
        ]);
        tri_mats.push(mat_slot);
    }
}

/// Evaluates one displaced surface vertex on an organic botanical foliage cluster for unit sphere direction `unit_dir`.
///
/// # Arguments
///
/// - `Vec3` - Cluster center position.
/// - `Vec3` - Clamped cluster radii.
/// - `(f32, f32)` - `(seed, crinkle_amplitude)` perturbation parameters.
/// - `Vec3` - Unit sphere direction vector.
///
/// # Returns
///
/// - `Vec3` - Displaced 3D vertex position.
#[must_use]
fn sample_eco_canopy_point(center: Vec3, radii: Vec3, shape: (f32, f32), unit_dir: Vec3) -> Vec3 {
    let (seed, crinkle): (f32, f32) = shape;
    let dir_east: f32 = unit_dir.get_x();
    let dir_elev: f32 = unit_dir.get_y();
    let dir_north: f32 = unit_dir.get_z();
    let sample: Vec3 = Vec3::new(
        dir_east * 2.1 + seed,
        dir_elev * 2.1 - seed * 0.5,
        dir_north * 2.1 + seed * 0.8,
    );
    let disp: f32 = eco_organic_billow_3d(sample, seed);
    let leaf_jag: f32 =
        ((dir_east * 5.3 + dir_north * 4.7 + seed).sin() * (dir_elev * 4.9 - seed).cos()) * 0.35;
    let radius_mult: f32 = (1.0 + (disp + leaf_jag) * crinkle).clamp(0.58, 1.48);
    let droop: f32 = if dir_elev < 0.0 { dir_elev * 0.14 } else { 0.0 };
    Vec3::new(
        center.get_x() + dir_east * radii.get_x() * radius_mult,
        center.get_y() + (dir_elev + droop) * radii.get_y() * radius_mult,
        center.get_z() + dir_north * radii.get_z() * radius_mult,
    )
}

/// Appends an organically crinkled, non-spherical botanical foliage cluster with irregular leaf-sprig lobes, slight gravity droop, and smooth outward-biased normals.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `Vec3` - Cluster center position.
/// - `Vec3` - Base radii `(rad_east, rad_elev, rad_north)`.
/// - `(f32, f32)` - `(seed, crinkle_amplitude)` organic shape perturbation parameters.
/// - `u16` - Assigned foliage material slot.
fn append_eco_organic_canopy_cluster(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    center: Vec3,
    radii: Vec3,
    shape: (f32, f32),
    mat_slot: u16,
) {
    let lon_segs: usize = 10;
    let lat_rings: usize = 6;
    let vertex_base: usize = verts.len();
    let tri_base: usize = tris.len();
    let clamped_radii: Vec3 = Vec3::new(
        radii.get_x().max(0.12),
        radii.get_y().max(0.10),
        radii.get_z().max(0.12),
    );
    verts.push(Vertex3D::new(
        sample_eco_canopy_point(center, clamped_radii, shape, Vec3::new(0.0, 1.0, 0.0)),
        Vec3::new(0.0, 1.0, 0.0),
    ));
    for ring in 1..lat_rings {
        let phi: f32 = PI * (ring as f32) / (lat_rings as f32);
        let (sin_phi, cos_phi): (f32, f32) = phi.sin_cos();
        for seg in 0..lon_segs {
            let theta: f32 = TAU * (seg as f32) / (lon_segs as f32);
            let (sin_theta, cos_theta): (f32, f32) = theta.sin_cos();
            let unit_dir: Vec3 = Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta);
            verts.push(Vertex3D::new(
                sample_eco_canopy_point(center, clamped_radii, shape, unit_dir),
                Vec3::zero(),
            ));
        }
    }
    verts.push(Vertex3D::new(
        sample_eco_canopy_point(center, clamped_radii, shape, Vec3::new(0.0, -1.0, 0.0)),
        Vec3::new(0.0, -1.0, 0.0),
    ));
    let top_idx: u32 = vertex_base as u32;
    let ring_start: u32 = top_idx + 1;
    let bot_idx: u32 = (verts.len() - 1) as u32;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([
            top_idx,
            ring_start + (next as u32),
            ring_start + (seg as u32),
        ]);
        tri_mats.push(mat_slot);
    }
    for ring in 0..lat_rings.saturating_sub(2) {
        let ring_curr: u32 = ring_start + (ring * lon_segs) as u32;
        let ring_next: u32 = ring_start + ((ring + 1) * lon_segs) as u32;
        for seg in 0..lon_segs {
            let next: usize = (seg + 1) % lon_segs;
            let corner_bl: u32 = ring_curr + (seg as u32);
            let corner_br: u32 = ring_curr + (next as u32);
            let corner_tl: u32 = ring_next + (seg as u32);
            let corner_tr: u32 = ring_next + (next as u32);
            tris.push([corner_bl, corner_br, corner_tr]);
            tris.push([corner_bl, corner_tr, corner_tl]);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
        }
    }
    let last_ring: u32 = ring_start + ((lat_rings.saturating_sub(2)) * lon_segs) as u32;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([bot_idx, last_ring + (seg as u32), last_ring + (next as u32)]);
        tri_mats.push(mat_slot);
    }
    recompute_eco_smooth_normals(verts.as_mut_slice(), tris.as_slice(), vertex_base, tri_base);
    let spray_count: usize = 8;
    let leaf_seed: f32 = shape.0;
    for spray_idx in 0..spray_count {
        let azimuth: f32 = (spray_idx as f32) * (TAU / (spray_count as f32)) + (leaf_seed * 0.61);
        let elev_angle: f32 = -0.22 + ((spray_idx % 3) as f32) * 0.34;
        let (sin_az, cos_az): (f32, f32) = azimuth.sin_cos();
        let (sin_el, cos_el): (f32, f32) = elev_angle.sin_cos();
        let radial_dir: Vec3 = Vec3::new(cos_az * cos_el, sin_el, sin_az * cos_el).normalize();
        let anchor_pt: Vec3 = center.add(Vec3::new(
            radial_dir.get_x() * clamped_radii.get_x() * 0.86,
            radial_dir.get_y() * clamped_radii.get_y() * 0.86,
            radial_dir.get_z() * clamped_radii.get_z() * 0.86,
        ));
        let tangent_dir: Vec3 = Vec3::new(-sin_az, 0.24, cos_az).normalize();
        let leaf_len: f32 = clamped_radii.get_x().max(clamped_radii.get_z()) * 0.42;
        let leaf_half_width: f32 = leaf_len * 0.48;
        let tip_pt: Vec3 =
            anchor_pt
                .add(radial_dir.scale(leaf_len))
                .add(Vec3::new(0.0, -leaf_len * 0.14, 0.0));
        let mid_pt: Vec3 = anchor_pt.add(radial_dir.scale(leaf_len * 0.46));
        let side_left: Vec3 = mid_pt.add(tangent_dir.scale(leaf_half_width));
        let side_right: Vec3 = mid_pt.sub(tangent_dir.scale(leaf_half_width));
        let leaf_norm: Vec3 = radial_dir.add(Vec3::new(0.0, 0.45, 0.0)).normalize();
        let leaf_base: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(anchor_pt, leaf_norm));
        verts.push(Vertex3D::new(side_left, leaf_norm));
        verts.push(Vertex3D::new(tip_pt, leaf_norm));
        verts.push(Vertex3D::new(side_right, leaf_norm));
        tris.push([leaf_base, leaf_base + 1, leaf_base + 2]);
        tris.push([leaf_base, leaf_base + 2, leaf_base + 3]);
        tris.push([leaf_base, leaf_base + 2, leaf_base + 1]);
        tris.push([leaf_base, leaf_base + 3, leaf_base + 2]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
    }
}

/// Evaluates one weathered strata-cleaved granite rock surface vertex for unit direction `unit_dir`.
///
/// # Arguments
///
/// - `Vec3` - Rock center position.
/// - `Vec3` - Clamped rock radii.
/// - `f32` - Deterministic geological strata seed.
/// - `Vec3` - Unit sphere direction vector.
///
/// # Returns
///
/// - `Vec3` - Grounded 3D rock surface position.
#[must_use]
fn sample_eco_rock_point(center: Vec3, radii: Vec3, seed: f32, unit_dir: Vec3) -> Vec3 {
    let dir_east: f32 = unit_dir.get_x();
    let dir_elev: f32 = unit_dir.get_y();
    let dir_north: f32 = unit_dir.get_z();
    let strata: f32 = ((dir_elev * 5.2 + dir_east * 1.4 + seed).sin() * 0.5).abs() * 0.14;
    let cleave: f32 = eco_organic_billow_3d(
        Vec3::new(dir_east * 1.8, dir_elev * 1.6, dir_north * 1.8),
        seed,
    );
    let radius_fac: f32 = (0.96 + cleave * 0.28 - strata).clamp(0.62, 1.32);
    let flat_elev: f32 = if dir_elev < -0.35 {
        -0.35 + (dir_elev + 0.35) * 0.25
    } else {
        dir_elev
    };
    let pos_east: f32 = center.get_x() + dir_east * radii.get_x() * radius_fac;
    let pos_elev: f32 = (center.get_y() + flat_elev * radii.get_y() * radius_fac).max(0.0);
    let pos_north: f32 = center.get_z() + dir_north * radii.get_z() * radius_fac;
    Vec3::new(pos_east, pos_elev, pos_north)
}

/// Appends a weathered angular granite rock mass with flat grounded base, strata cleavage facets, and natural rock normals.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `Vec3` - Rock center position.
/// - `Vec3` - Base radii `(rad_east, rad_elev, rad_north)`.
/// - `f32` - Deterministic geological strata seed.
/// - `u16` - Assigned rock material slot.
fn append_eco_weathered_rock(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    center: Vec3,
    radii: Vec3,
    seed: f32,
    mat_slot: u16,
) {
    let lon_segs: usize = 12;
    let lat_rings: usize = 7;
    let vertex_base: usize = verts.len();
    let tri_base: usize = tris.len();
    let clamped_radii: Vec3 = Vec3::new(
        radii.get_x().max(0.15),
        radii.get_y().max(0.12),
        radii.get_z().max(0.15),
    );
    verts.push(Vertex3D::new(
        sample_eco_rock_point(center, clamped_radii, seed, Vec3::new(0.0, 1.0, 0.0)),
        Vec3::new(0.0, 1.0, 0.0),
    ));
    for ring in 1..lat_rings {
        let phi: f32 = PI * (ring as f32) / (lat_rings as f32);
        let (sin_phi, cos_phi): (f32, f32) = phi.sin_cos();
        for seg in 0..lon_segs {
            let theta: f32 = TAU * (seg as f32) / (lon_segs as f32);
            let (sin_theta, cos_theta): (f32, f32) = theta.sin_cos();
            let unit_dir: Vec3 = Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta);
            verts.push(Vertex3D::new(
                sample_eco_rock_point(center, clamped_radii, seed, unit_dir),
                Vec3::zero(),
            ));
        }
    }
    verts.push(Vertex3D::new(
        sample_eco_rock_point(center, clamped_radii, seed, Vec3::new(0.0, -1.0, 0.0)),
        Vec3::new(0.0, -1.0, 0.0),
    ));
    let top_idx: u32 = vertex_base as u32;
    let ring_start: u32 = top_idx + 1;
    let bot_idx: u32 = (verts.len() - 1) as u32;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([
            top_idx,
            ring_start + (next as u32),
            ring_start + (seg as u32),
        ]);
        tri_mats.push(mat_slot);
    }
    for ring in 0..lat_rings.saturating_sub(2) {
        let ring_curr: u32 = ring_start + (ring * lon_segs) as u32;
        let ring_next: u32 = ring_start + ((ring + 1) * lon_segs) as u32;
        for seg in 0..lon_segs {
            let next: usize = (seg + 1) % lon_segs;
            let corner_bl: u32 = ring_curr + (seg as u32);
            let corner_br: u32 = ring_curr + (next as u32);
            let corner_tl: u32 = ring_next + (seg as u32);
            let corner_tr: u32 = ring_next + (next as u32);
            tris.push([corner_bl, corner_br, corner_tr]);
            tris.push([corner_bl, corner_tr, corner_tl]);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
        }
    }
    let last_ring: u32 = ring_start + ((lat_rings.saturating_sub(2)) * lon_segs) as u32;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([bot_idx, last_ring + (seg as u32), last_ring + (next as u32)]);
        tri_mats.push(mat_slot);
    }
    recompute_eco_smooth_normals(verts.as_mut_slice(), tris.as_slice(), vertex_base, tri_base);
}

/// Appends a double-sided curved tapering grass or reed blade arching outward from `root` along horizontal angle `yaw`.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot buffer.
/// - `Vec3` - Root anchor point.
/// - `(f32, f32, f32, f32)` - `(yaw_rad, height_m, arch_lean_m, base_half_width_m)`.
/// - `u16` - Assigned foliage material slot.
fn append_eco_leaf_blade(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    root: Vec3,
    spec: (f32, f32, f32, f32),
    mat_slot: u16,
) {
    let (yaw, height, lean, half_width): (f32, f32, f32, f32) = spec;
    let (sin_yaw, cos_yaw): (f32, f32) = yaw.sin_cos();
    let dir: Vec3 = Vec3::new(cos_yaw, 0.0, sin_yaw);
    let side: Vec3 = Vec3::new(-sin_yaw, 0.0, cos_yaw);
    let segs: usize = 4;
    let mut left_pts: [Vec3; 5] = [Vec3::zero(); 5];
    let mut right_pts: [Vec3; 5] = [Vec3::zero(); 5];
    for step in 0..=segs {
        let ratio: f32 = (step as f32) / (segs as f32);
        let elev: f32 = height * (ratio - 0.14 * ratio * ratio * ratio);
        let reach: f32 = lean * ratio * ratio;
        let width: f32 = half_width * (1.0 - ratio * 0.92).max(0.002);
        let center: Vec3 = root.add(dir.scale(reach)).add(Vec3::new(0.0, elev, 0.0));
        left_pts[step] = center.sub(side.scale(width));
        right_pts[step] = center.add(side.scale(width));
    }
    for step in 0..segs {
        let pt_bl: Vec3 = left_pts[step];
        let pt_br: Vec3 = right_pts[step];
        let pt_tl: Vec3 = left_pts[step + 1];
        let pt_tr: Vec3 = right_pts[step + 1];
        let front_nrm: Vec3 = pt_br.sub(pt_bl).cross(pt_tl.sub(pt_bl)).normalize();
        let back_nrm: Vec3 = front_nrm.scale(-1.0);
        let front_base: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(pt_bl, front_nrm));
        verts.push(Vertex3D::new(pt_br, front_nrm));
        verts.push(Vertex3D::new(pt_tr, front_nrm));
        verts.push(Vertex3D::new(pt_tl, front_nrm));
        tris.push([front_base, front_base + 1, front_base + 2]);
        tris.push([front_base, front_base + 2, front_base + 3]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
        let back_base: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(pt_bl, back_nrm));
        verts.push(Vertex3D::new(pt_br, back_nrm));
        verts.push(Vertex3D::new(pt_tr, back_nrm));
        verts.push(Vertex3D::new(pt_tl, back_nrm));
        tris.push([back_base, back_base + 2, back_base + 1]);
        tris.push([back_base, back_base + 3, back_base + 2]);
        tri_mats.push(mat_slot);
        tri_mats.push(mat_slot);
    }
}

/// Builds a sculpted architectural hooded urban trash can and recycling bin with turned flanged pedestal, 14 vertical timber/steel slats, rolled steel hoop rings, recessed dark liner, curved support struts, and domed rain canopy.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material urban trash bin mesh.
#[must_use]
fn build_trash_bin_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(560);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(720);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(720);
    let base_profile: [(f32, f32); 6] = [
        (0.0, 0.305),
        (0.035, 0.305),
        (0.055, 0.275),
        (0.085, 0.245),
        (0.115, 0.258),
        (0.84, 0.242),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &base_profile,
        (16, 0, 0.0),
        1,
    );
    let ring_specs: [(f32, f32, u16); 3] = [(0.11, 0.285, 0), (0.46, 0.288, 0), (0.82, 0.296, 2)];
    for &(ring_elev, ring_rad, slot) in ring_specs.iter() {
        let hoop: [(f32, f32); 4] = [
            (ring_elev - 0.025, ring_rad - 0.014),
            (ring_elev - 0.015, ring_rad),
            (ring_elev + 0.015, ring_rad),
            (ring_elev + 0.025, ring_rad - 0.014),
        ];
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::zero(),
            &hoop,
            (16, 0, 0.0),
            slot,
        );
    }
    let slat_count: usize = 14;
    for slat_idx in 0..slat_count {
        let theta: f32 = (slat_idx as f32) * TAU / (slat_count as f32);
        let (sin_theta, cos_theta): (f32, f32) = theta.sin_cos();
        let bottom_pt: Vec3 = Vec3::new(cos_theta * 0.268, 0.115, sin_theta * 0.268);
        let mid_pt: Vec3 = Vec3::new(cos_theta * 0.278, 0.48, sin_theta * 0.278);
        let top_pt: Vec3 = Vec3::new(cos_theta * 0.274, 0.81, sin_theta * 0.274);
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[(bottom_pt, 0.026), (mid_pt, 0.027), (top_pt, 0.026)],
            6,
            3,
        );
    }
    let lip_profile: [(f32, f32); 5] = [
        (0.84, 0.298),
        (0.88, 0.305),
        (0.91, 0.292),
        (0.91, 0.228),
        (0.84, 0.225),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &lip_profile,
        (16, 0, 0.0),
        0,
    );
    for &side in [-1.0_f32, 1.0_f32].iter() {
        let strut_pts: [(Vec3, f32); 4] = [
            (Vec3::new(side * 0.265, 0.88, 0.0), 0.024),
            (Vec3::new(side * 0.275, 0.96, 0.0), 0.022),
            (Vec3::new(side * 0.255, 1.04, 0.0), 0.020),
            (Vec3::new(side * 0.205, 1.09, 0.0), 0.018),
        ];
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &strut_pts, 6, 1);
    }
    let hood_profile: [(f32, f32); 7] = [
        (1.04, 0.302),
        (1.06, 0.312),
        (1.09, 0.295),
        (1.135, 0.238),
        (1.175, 0.145),
        (1.195, 0.060),
        (1.215, 0.018),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &hood_profile,
        (16, 0, 0.0),
        1,
    );
    let body_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x64748B), 0.34);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x1E293B), 0.42),
        PbrMaterial::pbr(Color::hex(0x0284C7), 0.18, 0.32, 0.28),
        PbrMaterial::dielectric(Color::hex(0x8A5634), 0.72),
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

/// Builds a realistic European cast-iron and contoured multi-slat cedar park bench with 3 ornate curved iron frames, scrolled armrests, 5 ergonomic seat slats, 4 curved backrest slats, and steel fasteners.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material park bench mesh.
#[must_use]
fn build_park_bench_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(640);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(820);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(820);
    for &leg_east in [-0.76_f32, 0.0_f32, 0.76_f32].iter() {
        let is_outer: bool = leg_east.abs() > 0.1;
        let front_leg: [(Vec3, f32); 5] = [
            (Vec3::new(leg_east, 0.01, 0.24), 0.036),
            (Vec3::new(leg_east, 0.12, 0.21), 0.028),
            (Vec3::new(leg_east, 0.26, 0.19), 0.025),
            (Vec3::new(leg_east, 0.39, 0.22), 0.026),
            (Vec3::new(leg_east, 0.44, 0.25), 0.024),
        ];
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &front_leg, 6, 1);
        let rear_spine: [(Vec3, f32); 7] = [
            (Vec3::new(leg_east, 0.01, -0.25), 0.036),
            (Vec3::new(leg_east, 0.16, -0.21), 0.028),
            (Vec3::new(leg_east, 0.34, -0.17), 0.026),
            (Vec3::new(leg_east, 0.44, -0.14), 0.026),
            (Vec3::new(leg_east, 0.58, -0.19), 0.024),
            (Vec3::new(leg_east, 0.74, -0.24), 0.022),
            (Vec3::new(leg_east, 0.89, -0.27), 0.020),
        ];
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &rear_spine, 6, 1);
        let seat_cradle: [(Vec3, f32); 5] = [
            (Vec3::new(leg_east, 0.44, 0.25), 0.022),
            (Vec3::new(leg_east, 0.445, 0.13), 0.022),
            (Vec3::new(leg_east, 0.425, 0.0), 0.022),
            (Vec3::new(leg_east, 0.415, -0.11), 0.022),
            (Vec3::new(leg_east, 0.44, -0.16), 0.022),
        ];
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &seat_cradle, 6, 1);
        if is_outer {
            let armrest: [(Vec3, f32); 6] = [
                (Vec3::new(leg_east, 0.64, -0.21), 0.020),
                (Vec3::new(leg_east, 0.635, -0.05), 0.022),
                (Vec3::new(leg_east, 0.63, 0.12), 0.022),
                (Vec3::new(leg_east, 0.60, 0.24), 0.020),
                (Vec3::new(leg_east, 0.51, 0.25), 0.019),
                (Vec3::new(leg_east, 0.43, 0.22), 0.019),
            ];
            append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &armrest, 6, 1);
            let scroll_brace: [(Vec3, f32); 5] = [
                (Vec3::new(leg_east, 0.18, -0.20), 0.015),
                (Vec3::new(leg_east, 0.27, -0.06), 0.015),
                (Vec3::new(leg_east, 0.30, 0.08), 0.015),
                (Vec3::new(leg_east, 0.24, 0.19), 0.015),
                (Vec3::new(leg_east, 0.16, 0.21), 0.015),
            ];
            append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &scroll_brace, 5, 1);
        }
    }
    append_eco_curved_tube(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        &[
            (Vec3::new(-0.76, 0.24, 0.0), 0.018),
            (Vec3::new(0.76, 0.24, 0.0), 0.018),
        ],
        6,
        1,
    );
    let seat_slats: [(f32, f32, f32); 5] = [
        (0.455, 0.225, -0.24),
        (0.468, 0.135, -0.04),
        (0.458, 0.045, 0.06),
        (0.448, -0.045, 0.10),
        (0.450, -0.130, 0.14),
    ];
    for &(slat_elev, slat_depth, tilt) in seat_slats.iter() {
        append_eco_beveled_slat(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            (-0.92, 0.92),
            (slat_elev, slat_depth, tilt),
            (0.016, 0.036),
            0,
        );
    }
    let back_slats: [(f32, f32, f32); 4] = [
        (0.565, -0.165, 1.24),
        (0.660, -0.196, 1.26),
        (0.755, -0.226, 1.28),
        (0.848, -0.252, 1.32),
    ];
    for &(back_elev, back_depth, tilt) in back_slats.iter() {
        append_eco_beveled_slat(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            (-0.92, 0.92),
            (back_elev, back_depth, tilt),
            (0.015, 0.036),
            0,
        );
    }
    for &bolt_east in [-0.76_f32, 0.0_f32, 0.76_f32].iter() {
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(bolt_east, 0.472, 0.135),
            &[(0.0, 0.011), (0.008, 0.009), (0.012, 0.003)],
            (8, 0, 0.0),
            2,
        );
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(bolt_east, 0.458, -0.045),
            &[(0.0, 0.011), (0.008, 0.009), (0.012, 0.003)],
            (8, 0, 0.0),
            2,
        );
    }
    let cedar_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x9A5B32), 0.70);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x1E293B), 0.38),
        PbrMaterial::metallic(Color::hex(0xCBD5E1), 0.26),
    ];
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

/// Builds a turned brushed-steel architectural sidewalk bollard with flanged base, machined grooves, reflective collar, and hemispherical dome cap.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material steel bollard mesh.
#[must_use]
fn build_bollard_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(280);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(380);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(380);
    let body_prof: [(f32, f32); 9] = [
        (0.0, 0.132),
        (0.032, 0.132),
        (0.055, 0.108),
        (0.56, 0.098),
        (0.58, 0.088),
        (0.60, 0.098),
        (0.74, 0.096),
        (0.82, 0.072),
        (0.89, 0.014),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &body_prof,
        (16, 0, 0.0),
        0,
    );
    let band_prof: [(f32, f32); 4] = [
        (0.615, 0.096),
        (0.625, 0.104),
        (0.705, 0.104),
        (0.715, 0.096),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &band_prof,
        (16, 0, 0.0),
        1,
    );
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x64748B), 0.28);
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

/// Builds an authentic fluted cast-iron municipal fire hydrant with bolted base flange, twin side hose nozzles, front steamer pumper port, ribbed bonnet, and pentagon operating nut.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material fire hydrant mesh.
#[must_use]
fn build_fire_hydrant_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(420);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(560);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(560);
    let barrel_prof: [(f32, f32); 11] = [
        (0.0, 0.215),
        (0.045, 0.215),
        (0.075, 0.172),
        (0.12, 0.156),
        (0.56, 0.148),
        (0.60, 0.184),
        (0.64, 0.184),
        (0.66, 0.154),
        (0.73, 0.128),
        (0.78, 0.072),
        (0.80, 0.044),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &barrel_prof,
        (16, 8, 0.025),
        0,
    );
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.79, 0.0),
        &[(0.0, 0.044), (0.055, 0.038), (0.068, 0.012)],
        (5, 0, 0.0),
        1,
    );
    for &side in [-1.0_f32, 1.0_f32].iter() {
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(side * 0.12, 0.48, 0.0), 0.058),
                (Vec3::new(side * 0.21, 0.48, 0.0), 0.062),
                (Vec3::new(side * 0.245, 0.48, 0.0), 0.052),
            ],
            10,
            1,
        );
    }
    append_eco_curved_tube(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        &[
            (Vec3::new(0.0, 0.45, 0.12), 0.078),
            (Vec3::new(0.0, 0.45, 0.215), 0.082),
            (Vec3::new(0.0, 0.45, 0.255), 0.066),
        ],
        12,
        1,
    );
    let red_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xDC2626), 0.24, 0.32, 0.34);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::metallic(Color::hex(0xCBD5E1), 0.26)];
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

/// Builds a contemporary architectural glass-and-steel transit bus shelter with smoothly arched cantilevered canopy, exposed roof ribs, framed mullioned glass windscreens, backlit route display vitrine, and multi-slat cedar bench.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material transit bus shelter mesh.
#[must_use]
fn build_bus_shelter_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(480);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(620);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(620);
    for &post_east in [-2.06_f32, 0.0_f32, 2.06_f32].iter() {
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(post_east, 0.0, -0.70),
            &[(0.0, 0.12), (0.04, 0.12), (0.08, 0.075), (2.48, 0.068)],
            (10, 0, 0.0),
            0,
        );
    }
    append_eco_beveled_slat(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        (-2.12, 2.12),
        (0.18, -0.70, 0.0),
        (0.032, 0.045),
        0,
    );
    append_eco_beveled_slat(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        (-2.12, 2.12),
        (2.44, -0.70, 0.0),
        (0.036, 0.048),
        0,
    );
    for &panel_span in [(-1.96_f32, -0.09_f32), (0.09_f32, 1.96_f32)].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_span.0, 0.22, -0.72),
            Vec3::new(panel_span.1, 2.40, -0.68),
            1,
        );
    }
    let canopy_segs: usize = 7;
    for seg_idx in 0..canopy_segs {
        let start_frac: f32 = (seg_idx as f32) / (canopy_segs as f32);
        let end_frac: f32 = ((seg_idx + 1) as f32) / (canopy_segs as f32);
        let mid_frac: f32 = (start_frac + end_frac) * 0.5;
        let depth_start: f32 = -0.78 + start_frac * 1.56;
        let depth_end: f32 = -0.78 + end_frac * 1.56;
        let depth_mid: f32 = (depth_start + depth_end) * 0.5;
        let elev_mid: f32 = 2.48 + (mid_frac * PI).sin() * 0.24;
        let slope: f32 = ((mid_frac * PI).cos() * 0.24 * PI / 1.56).atan();
        append_eco_beveled_slat(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            (-2.16, 2.16),
            (elev_mid, depth_mid, slope),
            (0.032, (depth_end - depth_start) * 0.54),
            if seg_idx > 0 && seg_idx + 1 < canopy_segs {
                1
            } else {
                0
            },
        );
    }
    for &rib_east in [-2.06_f32, -0.68_f32, 0.68_f32, 2.06_f32].iter() {
        let mut rib_pts: Vec<(Vec3, f32)> = Vec::with_capacity(6);
        for knot_idx in 0..=5usize {
            let knot_frac: f32 = (knot_idx as f32) / 5.0;
            let knot_depth: f32 = -0.75 + knot_frac * 1.50;
            let knot_elev: f32 = 2.44 + (knot_frac * PI).sin() * 0.23;
            rib_pts.push((Vec3::new(rib_east, knot_elev, knot_depth), 0.034));
        }
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &rib_pts, 6, 0);
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(1.98, 0.16, -0.62),
        Vec3::new(2.14, 2.38, 0.74),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(1.96, 0.30, -0.52),
        Vec3::new(2.16, 2.24, 0.64),
        2,
    );
    for &slat_depth in [-0.46_f32, -0.34_f32, -0.22_f32, -0.10_f32].iter() {
        append_eco_beveled_slat(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            (-1.56, 1.48),
            (0.46, slat_depth, 0.0),
            (0.018, 0.044),
            3,
        );
    }
    for &bracket_east in [-1.25_f32, 0.0_f32, 1.25_f32].iter() {
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(bracket_east, 0.34, -0.68), 0.024),
                (Vec3::new(bracket_east, 0.43, -0.45), 0.022),
                (Vec3::new(bracket_east, 0.44, -0.10), 0.020),
            ],
            6,
            0,
        );
    }
    let frame_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x334155), 0.28);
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

/// Builds an ornate cast-iron riverfront promenade streetlamp with fluted pedestal, turned collars, twin swan-neck scrollwork arms, and framed hexagonal glowing carriage lanterns.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material promenade streetlamp mesh.
#[must_use]
fn build_promenade_lamp_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(640);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(840);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(840);
    let pole_prof: [(f32, f32); 13] = [
        (0.0, 0.24),
        (0.08, 0.23),
        (0.16, 0.185),
        (0.68, 0.155),
        (0.76, 0.178),
        (0.84, 0.132),
        (0.96, 0.095),
        (3.85, 0.068),
        (3.96, 0.092),
        (4.06, 0.064),
        (4.42, 0.058),
        (4.58, 0.032),
        (4.78, 0.008),
    ];
    append_eco_lathe(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::zero(),
        &pole_prof,
        (14, 10, 0.035),
        0,
    );
    for &side in [-1.0_f32, 1.0_f32].iter() {
        let arm_pts: [(Vec3, f32); 6] = [
            (Vec3::new(0.0, 4.18, 0.0), 0.032),
            (Vec3::new(side * 0.24, 4.38, 0.0), 0.026),
            (Vec3::new(side * 0.52, 4.48, 0.0), 0.023),
            (Vec3::new(side * 0.74, 4.46, 0.0), 0.022),
            (Vec3::new(side * 0.85, 4.52, 0.0), 0.024),
            (Vec3::new(side * 0.85, 4.62, 0.0), 0.028),
        ];
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &arm_pts, 6, 0);
        let scroll_pts: [(Vec3, f32); 5] = [
            (Vec3::new(side * 0.06, 3.88, 0.0), 0.016),
            (Vec3::new(side * 0.24, 4.02, 0.0), 0.015),
            (Vec3::new(side * 0.42, 4.22, 0.0), 0.014),
            (Vec3::new(side * 0.62, 4.36, 0.0), 0.014),
            (Vec3::new(side * 0.76, 4.44, 0.0), 0.014),
        ];
        append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &scroll_pts, 5, 0);
        let lantern_east: f32 = side * 0.85;
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(lantern_east, 4.60, 0.0),
            &[(0.0, 0.065), (0.05, 0.135), (0.075, 0.120)],
            (6, 0, 0.0),
            0,
        );
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(lantern_east, 4.67, 0.0),
            &[(0.0, 0.115), (0.14, 0.155), (0.28, 0.175), (0.31, 0.155)],
            (6, 0, 0.0),
            1,
        );
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(lantern_east, 4.97, 0.0),
            &[
                (0.0, 0.205),
                (0.05, 0.180),
                (0.14, 0.095),
                (0.20, 0.032),
                (0.28, 0.008),
            ],
            (6, 0, 0.0),
            0,
        );
    }
    let iron_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x1E293B), 0.34);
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

/// Builds a sculpted arched river bridge parapet with submerged granite piers descending to `-2.4m`, chamfered coping, balustrade pilasters, smooth curved steel tied-arch rib, and vertical steel suspender rods.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material arched river bridge parapet mesh.
#[must_use]
fn build_bridge_parapet_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(520);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(680);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(680);
    for &pier_east in [-8.1_f32, 8.1_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(pier_east - 0.72, -2.40, -0.44),
            Vec3::new(pier_east + 0.72, 1.38, 0.44),
            0,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(pier_east - 0.80, 1.38, -0.50),
            Vec3::new(pier_east + 0.80, 1.54, 0.50),
            1,
        );
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-7.4, -0.30, -0.26),
        Vec3::new(7.4, 0.32, 0.26),
        0,
    );
    append_eco_beveled_slat(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        (-7.45, 7.45),
        (1.04, 0.0, 0.0),
        (0.08, 0.32),
        1,
    );
    for baluster_idx in -6..=6_i32 {
        let baluster_east: f32 = (baluster_idx as f32) * 1.12;
        append_eco_lathe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(baluster_east, 0.30, 0.0),
            &[
                (0.0, 0.11),
                (0.14, 0.075),
                (0.34, 0.095),
                (0.56, 0.072),
                (0.68, 0.11),
            ],
            (8, 0, 0.0),
            1,
        );
    }
    let arch_steps: usize = 14;
    let mut arch_pts: Vec<(Vec3, f32)> = Vec::with_capacity(arch_steps + 1);
    for step in 0..=arch_steps {
        let span_frac: f32 = (step as f32) / (arch_steps as f32);
        let arch_east: f32 = -7.6 + span_frac * 15.2;
        let arch_elev: f32 = 1.12 + (span_frac * PI).sin() * 2.68;
        arch_pts.push((Vec3::new(arch_east, arch_elev, 0.0), 0.165));
    }
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &arch_pts, 8, 2);
    for rod_idx in 1..arch_steps {
        if rod_idx % 2 == 0 {
            let span_frac: f32 = (rod_idx as f32) / (arch_steps as f32);
            let rod_east: f32 = -7.6 + span_frac * 15.2;
            let rod_top_elev: f32 = 1.12 + (span_frac * PI).sin() * 2.68;
            append_eco_curved_tube(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                &[
                    (Vec3::new(rod_east, 1.06, 0.0), 0.036),
                    (Vec3::new(rod_east, rod_top_elev, 0.0), 0.036),
                ],
                6,
                2,
            );
        }
    }
    let stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.74)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xCBD5E1), 0.58)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x334155), 0.30),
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

/// Builds a smooth arched stone-and-timber pedestrian footbridge spanning `17.6m` over the carved river with submerged stone abutments, curved timber planks, smooth handrails, and individual balusters.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material arched footbridge mesh.
#[must_use]
fn build_footbridge_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(640);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(860);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(860);
    for &abutment_east in [-8.4_f32, 8.4_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(abutment_east - 0.85, -2.40, -1.78),
            Vec3::new(abutment_east + 0.85, 0.34, 1.78),
            0,
        );
    }
    let steps: usize = 16;
    let mut left_top_rail: Vec<(Vec3, f32)> = Vec::with_capacity(steps + 1);
    let mut right_top_rail: Vec<(Vec3, f32)> = Vec::with_capacity(steps + 1);
    let mut left_mid_rail: Vec<(Vec3, f32)> = Vec::with_capacity(steps + 1);
    let mut right_mid_rail: Vec<(Vec3, f32)> = Vec::with_capacity(steps + 1);
    let mut left_arch_rib: Vec<(Vec3, f32)> = Vec::with_capacity(steps + 1);
    let mut right_arch_rib: Vec<(Vec3, f32)> = Vec::with_capacity(steps + 1);
    for step in 0..=steps {
        let span_frac: f32 = (step as f32) / (steps as f32);
        let span_east: f32 = -8.6 + span_frac * 17.2;
        let deck_elev: f32 = 0.24 + (span_frac * PI).sin() * 1.48;
        left_top_rail.push((Vec3::new(span_east, deck_elev + 0.96, -1.58), 0.048));
        right_top_rail.push((Vec3::new(span_east, deck_elev + 0.96, 1.58), 0.048));
        left_mid_rail.push((Vec3::new(span_east, deck_elev + 0.50, -1.58), 0.026));
        right_mid_rail.push((Vec3::new(span_east, deck_elev + 0.50, 1.58), 0.026));
        left_arch_rib.push((Vec3::new(span_east, deck_elev - 0.22, -1.58), 0.16));
        right_arch_rib.push((Vec3::new(span_east, deck_elev - 0.22, 1.58), 0.16));
        if step < steps {
            let next_frac: f32 = ((step + 1) as f32) / (steps as f32);
            let next_east: f32 = -8.6 + next_frac * 17.2;
            let next_elev: f32 = 0.24 + (next_frac * PI).sin() * 1.48;
            let mid_elev: f32 = (deck_elev + next_elev) * 0.5;
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(span_east, mid_elev - 0.16, -1.56),
                Vec3::new(next_east - 0.04, mid_elev, 1.56),
                1,
            );
        }
        if step % 2 == 0 {
            for &rail_north in [-1.58_f32, 1.58_f32].iter() {
                append_eco_curved_tube(
                    &mut verts,
                    &mut tris,
                    &mut tri_mats,
                    &[
                        (Vec3::new(span_east, deck_elev - 0.08, rail_north), 0.040),
                        (Vec3::new(span_east, deck_elev + 0.96, rail_north), 0.036),
                    ],
                    6,
                    0,
                );
            }
        }
    }
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &left_top_rail, 6, 1);
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &right_top_rail, 6, 1);
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &left_mid_rail, 5, 0);
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &right_mid_rail, 5, 0);
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &left_arch_rib, 8, 0);
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &right_arch_rib, 8, 0);
    let stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xA8A29E), 0.72)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x92400E), 0.72)];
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

/// Builds a drivable 3D road bridge deck slab (`23.6m x 9.1m` at `y = 0.004`) with an arched stone underside soffit and submerged stone abutment piers anchored into the `-2.20m` carved riverbanks.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material road bridge deck and masonry vault mesh.
#[must_use]
fn build_road_bridge_deck_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(140);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(160);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(160);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-11.6, -0.34, -4.45),
        Vec3::new(11.6, 0.006, 4.45),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-11.4, -0.44, -4.62),
        Vec3::new(11.4, -0.26, 4.62),
        1,
    );
    for &pier_east in [-9.6_f32, 9.6_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(pier_east - 1.35, -2.45, -4.70),
            Vec3::new(pier_east + 1.35, -0.30, 4.70),
            1,
        );
    }
    let road_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E131C), 0.08, 0.24, 0.62)
        .with_surface_detail(SurfaceDetailMode::RoadSurface);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.74)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
    ];
    finalize_eco_mesh(
        ECO_MESH_BRIDGE_DECK,
        verts,
        tris,
        tri_mats,
        road_mat,
        sub_mats,
        true,
    )
}

/// Builds a contoured meandering north-south river water surface strip spanning `[north_start, north_end]` with zero overlap seams against neighboring strips.
///
/// # Arguments
///
/// - `&str` - Registered strip mesh name.
/// - `f32` - Starting world Z coordinate in meters.
/// - `f32` - Ending world Z coordinate in meters.
///
/// # Returns
///
/// - `Mesh3D` - Contoured translucent river water surface mesh at local `y = 0.0`.
#[must_use]
fn build_river_water_strip_mesh(name: &str, north_start: f32, north_end: f32) -> Mesh3D {
    let segs: usize = 6;
    let half_width: f32 = 9.4;
    let north_mid: f32 = (north_start + north_end) * 0.5;
    let east_mid: f32 = river_center_x(north_mid);
    let mut verts: Vec<Vertex3D> = Vec::with_capacity((segs + 1) * 2);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(segs * 2);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(segs * 2);
    let up_dir: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    for step in 0..=segs {
        let frac: f32 = (step as f32) / (segs as f32);
        let world_north: f32 = north_start + (north_end - north_start) * frac;
        let center_east: f32 = river_center_x(world_north);
        verts.push(Vertex3D::new(
            Vec3::new(
                center_east - half_width - east_mid,
                0.0,
                world_north - north_mid,
            ),
            up_dir,
        ));
        verts.push(Vertex3D::new(
            Vec3::new(
                center_east + half_width - east_mid,
                0.0,
                world_north - north_mid,
            ),
            up_dir,
        ));
    }
    for step in 0..segs {
        let base_idx: u32 = (step * 2) as u32;
        tris.push([base_idx, base_idx + 2, base_idx + 1]);
        tris.push([base_idx + 1, base_idx + 2, base_idx + 3]);
        tri_mats.push(0);
        tri_mats.push(0);
    }
    let river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E7490), 0.08, 0.08, 0.84)
        .with_surface_detail(SurfaceDetailMode::RiverWater);
    finalize_eco_mesh(name, verts, tris, tri_mats, river_mat, Vec::new(), false)
}

/// Builds a contoured east-west estuary water surface strip spanning `[east_start, east_end]` along north or south `side_sign * RIVER_ESTUARY_ABS_Z`.
///
/// # Arguments
///
/// - `&str` - Registered strip mesh name.
/// - `f32` - Starting world X coordinate in meters.
/// - `f32` - Ending world X coordinate in meters.
/// - `f32` - Estuary side sign (`-1.0` for north, `+1.0` for south).
///
/// # Returns
///
/// - `Mesh3D` - Contoured translucent estuary water surface mesh at local `y = 0.0`.
#[must_use]
fn build_estuary_water_strip_mesh(
    name: &str,
    east_start: f32,
    east_end: f32,
    side_sign: f32,
) -> Mesh3D {
    let segs: usize = 16;
    let base_half_width: f32 = 9.4;
    let east_mid: f32 = (east_start + east_end) * 0.5;
    let base_north: f32 = side_sign * RIVER_ESTUARY_ABS_Z;
    let mut verts: Vec<Vertex3D> = Vec::with_capacity((segs + 1) * 2);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(segs * 2);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(segs * 2);
    let up_dir: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    for step in 0..=segs {
        let frac: f32 = (step as f32) / (segs as f32);
        let world_east: f32 = east_start + (east_end - east_start) * frac;
        let center_north: f32 = base_north + 4.5 * (world_east * 0.032).sin();
        let flare_ratio: f32 = ((world_east - 130.0) / 30.0).clamp(0.0, 1.0);
        let flare_smooth: f32 = flare_ratio * flare_ratio * (3.0 - 2.0 * flare_ratio);
        let half_width: f32 = base_half_width + flare_smooth * 7.4;
        let overlap_lift: f32 = ((world_east - 142.0) / 10.0).clamp(0.0, 1.0) * 0.008;
        verts.push(Vertex3D::new(
            Vec3::new(
                world_east - east_mid,
                overlap_lift,
                center_north - half_width - base_north,
            ),
            up_dir,
        ));
        verts.push(Vertex3D::new(
            Vec3::new(
                world_east - east_mid,
                overlap_lift,
                center_north + half_width - base_north,
            ),
            up_dir,
        ));
    }
    for step in 0..segs {
        let base_idx: u32 = (step * 2) as u32;
        tris.push([base_idx, base_idx + 1, base_idx + 2]);
        tris.push([base_idx + 1, base_idx + 3, base_idx + 2]);
        tri_mats.push(0);
        tri_mats.push(0);
    }
    let river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E7490), 0.08, 0.08, 0.84)
        .with_surface_detail(SurfaceDetailMode::RiverWater);
    finalize_eco_mesh(name, verts, tris, tri_mats, river_mat, Vec::new(), false)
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
    for &balcony_elev in [0.34_f32, 0.56_f32, 0.76_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.34, balcony_elev, 0.48),
            Vec3::new(0.34, balcony_elev + 0.04, 0.505),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.34, balcony_elev + 0.04, 0.495),
            Vec3::new(0.34, balcony_elev + 0.085, 0.505),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.34, balcony_elev, -0.505),
            Vec3::new(0.34, balcony_elev + 0.04, -0.48),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.34, balcony_elev + 0.04, -0.505),
            Vec3::new(0.34, balcony_elev + 0.085, -0.495),
            2,
        );
    }
    for &pilaster_east in [-0.46_f32, -0.16_f32, 0.16_f32, 0.46_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(pilaster_east - 0.028, 0.16, 0.472),
            Vec3::new(pilaster_east + 0.028, 0.90, 0.498),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(pilaster_east - 0.028, 0.16, -0.498),
            Vec3::new(pilaster_east + 0.028, 0.90, -0.472),
            1,
        );
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.22, 0.14, 0.48),
        Vec3::new(0.22, 0.175, 0.51),
        2,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.24, 0.94, -0.22),
        Vec3::new(0.24, 1.00, 0.22),
        2,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.26, 0.94, -0.30),
        Vec3::new(0.40, 0.985, -0.14),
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
        Vec3::new(-0.49, 0.24, -0.49),
        Vec3::new(0.49, 0.275, 0.49),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.46, 0.275, -0.46),
        Vec3::new(0.46, 0.68, 0.46),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.485, 0.66, -0.485),
        Vec3::new(0.485, 0.695, 0.485),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.37, 0.695, -0.37),
        Vec3::new(0.37, 0.94, 0.37),
        0,
    );
    for sign_east in [-1.0_f32, 1.0_f32] {
        for sign_north in [-1.0_f32, 1.0_f32] {
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(sign_east * 0.44 - 0.035, 0.24, sign_north * 0.44 - 0.035),
                Vec3::new(sign_east * 0.44 + 0.035, 0.68, sign_north * 0.44 + 0.035),
                1,
            );
        }
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.24, 0.20, 0.46),
        Vec3::new(0.24, 0.235, 0.50),
        2,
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

/// Builds a realistic broad-canopy deciduous Oak tree with flared buttress roots, curved gnarled branching trunk, visible primary & secondary limbs, and 20 organically sculpted layered botanical foliage clusters.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain preserving sculptural organic canopy silhouette.
#[must_use]
fn build_tree_oak_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1800);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(2800);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(2800);
    let trunk_pts: [(Vec3, f32); 6] = [
        (Vec3::new(0.0, 0.0, 0.0), 0.46),
        (Vec3::new(0.03, 0.65, -0.02), 0.34),
        (Vec3::new(0.08, 1.65, 0.03), 0.30),
        (Vec3::new(0.04, 2.70, 0.06), 0.27),
        (Vec3::new(-0.04, 3.65, 0.02), 0.21),
        (Vec3::new(0.0, 4.55, 0.0), 0.13),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &trunk_pts, 10, 1);
    for root_idx in 0..4usize {
        let ang: f32 = (root_idx as f32) * FRAC_PI_2 + 0.42;
        let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(cos_ang * 0.22, 0.72, sin_ang * 0.22), 0.15),
                (Vec3::new(cos_ang * 0.50, 0.24, sin_ang * 0.50), 0.12),
                (Vec3::new(cos_ang * 0.74, 0.0, sin_ang * 0.74), 0.07),
            ],
            6,
            1,
        );
    }
    let limbs: [(Vec3, Vec3, Vec3, f32); 5] = [
        (
            Vec3::new(0.02, 2.85, 0.04),
            Vec3::new(0.95, 3.85, 0.45),
            Vec3::new(1.85, 4.65, 0.78),
            0.16,
        ),
        (
            Vec3::new(-0.02, 3.05, 0.02),
            Vec3::new(-1.05, 3.95, 0.52),
            Vec3::new(-1.90, 4.80, 0.85),
            0.15,
        ),
        (
            Vec3::new(0.0, 2.95, -0.04),
            Vec3::new(0.55, 3.90, -0.95),
            Vec3::new(1.05, 4.85, -1.78),
            0.15,
        ),
        (
            Vec3::new(-0.03, 3.20, -0.02),
            Vec3::new(-0.88, 4.15, -0.82),
            Vec3::new(-1.62, 5.05, -1.48),
            0.14,
        ),
        (
            Vec3::new(0.0, 3.65, 0.02),
            Vec3::new(0.18, 4.85, 0.25),
            Vec3::new(0.32, 5.95, 0.38),
            0.13,
        ),
    ];
    for (limb_idx, &(base_pt, mid_pt, tip_pt, base_rad)) in limbs.iter().enumerate() {
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (base_pt, base_rad),
                (mid_pt, base_rad * 0.70),
                (tip_pt, base_rad * 0.36),
            ],
            7,
            1,
        );
        let fork_dir: Vec3 = Vec3::new(
            -(tip_pt.get_z() - base_pt.get_z()),
            0.55,
            tip_pt.get_x() - base_pt.get_x(),
        )
        .normalize();
        let fork_tip: Vec3 = mid_pt
            .add(fork_dir.scale(1.05))
            .add(Vec3::new(0.0, 0.65, 0.0));
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[(mid_pt, base_rad * 0.58), (fork_tip, base_rad * 0.26)],
            5,
            1,
        );
        let twig_dir: Vec3 = Vec3::new(
            tip_pt.get_x() - mid_pt.get_x(),
            0.48,
            tip_pt.get_z() - mid_pt.get_z(),
        )
        .normalize();
        let twig_tip_left: Vec3 = tip_pt.add(twig_dir.scale(0.68)).add(fork_dir.scale(0.44));
        let twig_tip_right: Vec3 = tip_pt.add(twig_dir.scale(0.62)).sub(fork_dir.scale(0.42));
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[(tip_pt, base_rad * 0.32), (twig_tip_left, base_rad * 0.11)],
            4,
            1,
        );
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[(tip_pt, base_rad * 0.30), (twig_tip_right, base_rad * 0.11)],
            4,
            1,
        );
        let seed_base: f32 = (limb_idx as f32) * 2.1 + 0.7;
        let primary_slot: u16 = if limb_idx % 2 == 0 { 0 } else { 2 };
        let upper_slot: u16 = if limb_idx % 2 == 0 { 2 } else { 3 };
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            tip_pt.add(Vec3::new(0.0, 0.25, 0.0)),
            Vec3::new(1.18, 0.76, 1.12),
            (seed_base, 0.32),
            primary_slot,
        );
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            tip_pt.add(Vec3::new(0.0, 0.82, 0.0)),
            Vec3::new(0.95, 0.66, 0.92),
            (seed_base + 1.3, 0.34),
            upper_slot,
        );
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            fork_tip.add(Vec3::new(0.0, 0.18, 0.0)),
            Vec3::new(0.92, 0.64, 0.88),
            (seed_base + 2.7, 0.32),
            if limb_idx % 3 == 0 { 3 } else { 0 },
        );
    }
    let crown_caps: [(Vec3, Vec3, f32, u16); 5] = [
        (
            Vec3::new(0.0, 5.45, 0.0),
            Vec3::new(1.45, 0.86, 1.40),
            11.4,
            3,
        ),
        (
            Vec3::new(-0.65, 6.25, 0.35),
            Vec3::new(1.08, 0.74, 1.05),
            12.9,
            2,
        ),
        (
            Vec3::new(0.75, 6.15, -0.30),
            Vec3::new(1.10, 0.72, 1.04),
            14.2,
            2,
        ),
        (
            Vec3::new(0.10, 6.85, 0.05),
            Vec3::new(0.98, 0.68, 0.96),
            15.8,
            2,
        ),
        (
            Vec3::new(0.0, 4.55, 0.0),
            Vec3::new(1.25, 0.72, 1.20),
            17.1,
            3,
        ),
    ];
    for &(center, radii, seed, slot) in crown_caps.iter() {
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (seed, 0.30),
            slot,
        );
    }
    let canopy_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F7A3E), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5E4330), 0.88),
        PbrMaterial::dielectric(Color::hex(0x4D9B4C), 0.74)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
        PbrMaterial::dielectric(Color::hex(0x1E572C), 0.82)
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
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(280);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(420);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(420);
    append_eco_curved_tube(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        &[
            (Vec3::zero(), 0.38),
            (Vec3::new(0.05, 2.2, 0.0), 0.28),
            (Vec3::new(0.0, 4.2, 0.0), 0.18),
        ],
        6,
        1,
    );
    append_eco_organic_canopy_cluster(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(0.0, 5.2, 0.0),
        Vec3::new(2.45, 1.85, 2.45),
        (2.1, 0.26),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_OAK,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        canopy_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a realistic Mediterranean Italian Cypress with furrowed trunk base and 16 spiralling feathered vertical frond tufts forming an organic flame silhouette.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for Italian Cypress trees.
#[must_use]
fn build_tree_cypress_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1100);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(1700);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(1700);
    append_eco_curved_tube(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        &[
            (Vec3::new(0.0, 0.0, 0.0), 0.26),
            (Vec3::new(0.02, 1.4, 0.0), 0.17),
            (Vec3::new(0.0, 5.5, 0.0), 0.08),
        ],
        8,
        1,
    );
    let ring_count: usize = 6;
    for ring_idx in 0..ring_count {
        let height_frac: f32 = (ring_idx as f32) / ((ring_count - 1) as f32);
        let ring_elev: f32 = 1.95 + height_frac * 5.75;
        let crown_rad: f32 =
            (0.86 * (1.0 - height_frac * 0.72) * (0.72 + 0.38 * (height_frac * PI).sin()))
                .max(0.24);
        let tufts: usize = if ring_idx < 4 { 3 } else { 2 };
        for tuft_idx in 0..tufts {
            let ang: f32 = (tuft_idx as f32) * TAU / (tufts as f32) + (ring_idx as f32) * 1.15;
            let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
            let offset_rad: f32 = crown_rad * 0.34;
            let slot: u16 = if (ring_idx + tuft_idx) % 2 == 0 { 0 } else { 2 };
            append_eco_organic_canopy_cluster(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(cos_ang * offset_rad, ring_elev, sin_ang * offset_rad),
                Vec3::new(
                    crown_rad * 0.74,
                    1.05 * (1.0 - height_frac * 0.25),
                    crown_rad * 0.72,
                ),
                ((ring_idx * 4 + tuft_idx) as f32 * 1.7, 0.30),
                slot,
            );
        }
    }
    append_eco_organic_canopy_cluster(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 8.35, 0.0),
        Vec3::new(0.24, 0.78, 0.24),
        (19.5, 0.26),
        2,
    );
    let cypress_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x1B5439), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5A4131), 0.88),
        PbrMaterial::dielectric(Color::hex(0x2A704B), 0.74)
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
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(200);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(320);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(320);
    append_eco_curved_tube(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        &[(Vec3::zero(), 0.24), (Vec3::new(0.0, 1.5, 0.0), 0.16)],
        6,
        1,
    );
    append_eco_organic_canopy_cluster(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::new(0.92, 3.85, 0.92),
        (3.3, 0.24),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_CYPRESS,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        cypress_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a graceful riverside Weeping Willow with leaning gnarled trunk, wide arching boughs, layered crown foliage, and 18 cascading drooping willow vine curtains.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for riverside Weeping Willows.
#[must_use]
fn build_tree_willow_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1800);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(2600);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(2600);
    let trunk_pts: [(Vec3, f32); 5] = [
        (Vec3::new(0.0, 0.0, 0.0), 0.42),
        (Vec3::new(0.14, 1.15, 0.06), 0.32),
        (Vec3::new(0.24, 2.35, 0.10), 0.26),
        (Vec3::new(0.18, 3.45, 0.04), 0.20),
        (Vec3::new(0.08, 4.40, 0.0), 0.13),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &trunk_pts, 9, 1);
    for bough_idx in 0..5usize {
        let ang: f32 = (bough_idx as f32) * TAU / 5.0 + 0.25;
        let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
        let base_pt: Vec3 = Vec3::new(0.18, 3.10, 0.04);
        let mid_pt: Vec3 = Vec3::new(0.18 + cos_ang * 1.15, 4.45, 0.04 + sin_ang * 1.15);
        let tip_pt: Vec3 = Vec3::new(0.18 + cos_ang * 2.05, 4.95, 0.04 + sin_ang * 2.05);
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[(base_pt, 0.15), (mid_pt, 0.10), (tip_pt, 0.055)],
            6,
            1,
        );
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            tip_pt.add(Vec3::new(0.0, 0.32, 0.0)),
            Vec3::new(1.12, 0.72, 1.08),
            ((bough_idx as f32) * 2.3, 0.30),
            if bough_idx % 2 == 0 { 0 } else { 2 },
        );
    }
    append_eco_organic_canopy_cluster(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.12, 5.55, 0.04),
        Vec3::new(1.78, 0.92, 1.72),
        (9.4, 0.28),
        2,
    );
    let curtain_count: usize = 18;
    for curtain_idx in 0..curtain_count {
        let ang: f32 = (curtain_idx as f32) * TAU / (curtain_count as f32);
        let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
        let rad: f32 = 1.68 + ((curtain_idx % 3) as f32) * 0.28;
        let top_elev: f32 = 4.95 + ((curtain_idx % 2) as f32) * 0.35;
        let bot_elev: f32 = 1.45 + ((curtain_idx * 3) % 5) as f32 * 0.24;
        let mid_elev: f32 = (top_elev + bot_elev) * 0.5;
        let sway: f32 = ((curtain_idx as f32) * 1.7).sin() * 0.16;
        let strand: [(Vec3, f32); 4] = [
            (
                Vec3::new(cos_ang * (rad - 0.18), top_elev, sin_ang * (rad - 0.18)),
                0.16,
            ),
            (
                Vec3::new(cos_ang * rad + sway * 0.3, top_elev - 0.95, sin_ang * rad),
                0.19,
            ),
            (
                Vec3::new(
                    cos_ang * (rad + 0.10) + sway,
                    mid_elev,
                    sin_ang * (rad + 0.10),
                ),
                0.14,
            ),
            (
                Vec3::new(
                    cos_ang * (rad + 0.06) + sway * 1.3,
                    bot_elev,
                    sin_ang * (rad + 0.06),
                ),
                0.05,
            ),
        ];
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &strand,
            5,
            if curtain_idx % 2 == 0 { 0 } else { 2 },
        );
    }
    let willow_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x659E54), 0.76)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5E4939), 0.88),
        PbrMaterial::dielectric(Color::hex(0x88BC66), 0.72)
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
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(240);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(380);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(380);
    append_eco_curved_tube(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        &[(Vec3::zero(), 0.34), (Vec3::new(0.12, 3.6, 0.0), 0.18)],
        6,
        1,
    );
    append_eco_organic_canopy_cluster(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(2.45, 2.25, 2.45),
        (4.8, 0.28),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_WILLOW,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        willow_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds an ornamental spreading Japanese Cherry Blossom (Sakura) tree with dark crooked forked trunk, wide visible limbs, and 16 delicate multi-tone pink/blush/ivory blossom clusters.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for Cherry-Blossom trees.
#[must_use]
fn build_tree_cherry_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1600);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(2400);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(2400);
    let trunk_pts: [(Vec3, f32); 5] = [
        (Vec3::new(0.0, 0.0, 0.0), 0.34),
        (Vec3::new(-0.08, 0.85, 0.06), 0.25),
        (Vec3::new(0.06, 1.75, -0.04), 0.22),
        (Vec3::new(0.12, 2.55, 0.04), 0.17),
        (Vec3::new(0.02, 3.35, 0.02), 0.11),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &trunk_pts, 9, 1);
    let boughs: [(Vec3, Vec3, Vec3); 5] = [
        (
            Vec3::new(0.06, 1.95, 0.0),
            Vec3::new(0.95, 2.95, 0.45),
            Vec3::new(1.88, 3.72, 0.82),
        ),
        (
            Vec3::new(0.02, 2.05, 0.02),
            Vec3::new(-0.98, 3.05, 0.56),
            Vec3::new(-1.82, 3.85, 0.92),
        ),
        (
            Vec3::new(0.08, 2.15, -0.04),
            Vec3::new(0.65, 3.15, -0.92),
            Vec3::new(1.22, 3.95, -1.72),
        ),
        (
            Vec3::new(-0.02, 2.35, -0.02),
            Vec3::new(-0.85, 3.35, -0.85),
            Vec3::new(-1.55, 4.10, -1.52),
        ),
        (
            Vec3::new(0.04, 2.75, 0.02),
            Vec3::new(-0.15, 3.85, 0.22),
            Vec3::new(-0.22, 4.78, 0.30),
        ),
    ];
    for (idx, &(base_pt, mid_pt, tip_pt)) in boughs.iter().enumerate() {
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[(base_pt, 0.13), (mid_pt, 0.09), (tip_pt, 0.045)],
            6,
            1,
        );
        let seed_base: f32 = (idx as f32) * 2.5 + 1.1;
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            tip_pt.add(Vec3::new(0.0, 0.18, 0.0)),
            Vec3::new(1.12, 0.58, 1.08),
            (seed_base, 0.32),
            if idx % 2 == 0 { 0 } else { 2 },
        );
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            tip_pt.add(Vec3::new(0.0, 0.62, 0.0)),
            Vec3::new(0.86, 0.46, 0.84),
            (seed_base + 1.4, 0.34),
            if idx % 3 == 0 { 3 } else { 2 },
        );
    }
    let top_clouds: [(Vec3, Vec3, f32, u16); 4] = [
        (
            Vec3::new(0.0, 4.45, 0.0),
            Vec3::new(1.38, 0.68, 1.32),
            14.1,
            0,
        ),
        (
            Vec3::new(0.55, 4.95, 0.35),
            Vec3::new(0.96, 0.54, 0.94),
            15.6,
            2,
        ),
        (
            Vec3::new(-0.52, 5.05, -0.28),
            Vec3::new(0.92, 0.52, 0.90),
            17.2,
            3,
        ),
        (
            Vec3::new(0.0, 5.45, 0.0),
            Vec3::new(0.82, 0.46, 0.82),
            18.8,
            2,
        ),
    ];
    for &(center, radii, seed, slot) in top_clouds.iter() {
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (seed, 0.30),
            slot,
        );
    }
    let pink_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF472B6), 0.72)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4A2E2B), 0.86),
        PbrMaterial::dielectric(Color::hex(0xFBCFE8), 0.68)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
        PbrMaterial::dielectric(Color::hex(0xFFF1F7), 0.66)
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
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(200);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(320);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(320);
    append_eco_curved_tube(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        &[(Vec3::zero(), 0.30), (Vec3::new(0.04, 3.0, 0.0), 0.16)],
        6,
        1,
    );
    append_eco_organic_canopy_cluster(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(0.0, 4.2, 0.0),
        Vec3::new(2.35, 1.48, 2.35),
        (5.5, 0.28),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_CHERRY,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        pink_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a realistic tiered Coastal Conifer Pine with tall furrowed reddish-brown trunk, outward woody whorl branches, and 22 layered flat-fanned pine-needle bough clusters.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier LOD chain for Coastal Conifer Pines.
#[must_use]
fn build_tree_pine_lod() -> MeshLodChain {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1800);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(2700);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(2700);
    let trunk_pts: [(Vec3, f32); 6] = [
        (Vec3::new(0.0, 0.0, 0.0), 0.34),
        (Vec3::new(0.04, 1.45, -0.02), 0.25),
        (Vec3::new(0.06, 3.10, 0.03), 0.20),
        (Vec3::new(0.02, 4.75, 0.02), 0.14),
        (Vec3::new(-0.02, 6.20, 0.0), 0.09),
        (Vec3::new(0.0, 7.25, 0.0), 0.04),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &trunk_pts, 9, 1);
    let tiers: [(f32, f32, usize, f32); 5] = [
        (2.65, 1.72, 5, 0.15),
        (3.85, 1.48, 5, 0.78),
        (5.00, 1.18, 4, 0.42),
        (6.05, 0.84, 4, 1.05),
        (6.95, 0.48, 3, 0.25),
    ];
    for (tier_idx, &(tier_elev, reach, count, phase)) in tiers.iter().enumerate() {
        for branch_idx in 0..count {
            let ang: f32 = (branch_idx as f32) * TAU / (count as f32) + phase;
            let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
            let base_pt: Vec3 = Vec3::new(0.0, tier_elev + 0.16, 0.0);
            let mid_pt: Vec3 = Vec3::new(
                cos_ang * reach * 0.55,
                tier_elev - 0.04,
                sin_ang * reach * 0.55,
            );
            let tip_pt: Vec3 = Vec3::new(cos_ang * reach, tier_elev + 0.06, sin_ang * reach);
            append_eco_curved_tube(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                &[
                    (base_pt, 0.085 * (1.0 - tier_idx as f32 * 0.12)),
                    (mid_pt, 0.055),
                    (tip_pt, 0.030),
                ],
                5,
                1,
            );
            append_eco_organic_canopy_cluster(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                tip_pt.add(Vec3::new(-cos_ang * 0.25, 0.14, -sin_ang * 0.25)),
                Vec3::new(reach * 0.58 + 0.25, 0.34, reach * 0.58 + 0.25),
                ((tier_idx * 7 + branch_idx) as f32 * 1.9, 0.34),
                if (tier_idx + branch_idx) % 2 == 0 {
                    0
                } else {
                    2
                },
            );
        }
    }
    append_eco_organic_canopy_cluster(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 7.55, 0.0),
        Vec3::new(0.42, 0.62, 0.42),
        (23.1, 0.30),
        2,
    );
    let pine_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x225E41), 0.80)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x5C3F2D), 0.88),
        PbrMaterial::dielectric(Color::hex(0x317D54), 0.75)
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
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(200);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(320);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(320);
    append_eco_curved_tube(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        &[(Vec3::zero(), 0.28), (Vec3::new(0.0, 2.5, 0.0), 0.18)],
        6,
        1,
    );
    append_eco_organic_canopy_cluster(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(0.0, 4.6, 0.0),
        Vec3::new(1.92, 2.55, 1.92),
        (6.4, 0.28),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TREE_PINE,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        pine_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Builds a realistic multi-stem garden shrub with woody inner twigs and 10 organically crinkled irregular foliage sprig clusters (zero spheres).
///
/// # Returns
///
/// - `Mesh3D` - Multi-cluster organic shrub mesh.
#[must_use]
fn build_shrub_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(780);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(1180);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(1180);
    for stem_idx in 0..4usize {
        let ang: f32 = (stem_idx as f32) * FRAC_PI_2 + 0.35;
        let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(cos_ang * 0.08, 0.0, sin_ang * 0.08), 0.055),
                (Vec3::new(cos_ang * 0.34, 0.44, sin_ang * 0.34), 0.032),
            ],
            5,
            2,
        );
    }
    let tufts: [(Vec3, Vec3, f32, u16); 10] = [
        (
            Vec3::new(0.0, 0.62, 0.0),
            Vec3::new(0.54, 0.44, 0.52),
            0.8,
            0,
        ),
        (
            Vec3::new(0.48, 0.46, 0.22),
            Vec3::new(0.46, 0.38, 0.44),
            2.1,
            1,
        ),
        (
            Vec3::new(-0.46, 0.48, -0.20),
            Vec3::new(0.48, 0.40, 0.46),
            3.5,
            0,
        ),
        (
            Vec3::new(0.16, 0.44, -0.44),
            Vec3::new(0.44, 0.36, 0.42),
            4.9,
            1,
        ),
        (
            Vec3::new(-0.24, 0.42, 0.42),
            Vec3::new(0.44, 0.38, 0.44),
            6.2,
            0,
        ),
        (
            Vec3::new(0.28, 0.82, -0.10),
            Vec3::new(0.38, 0.32, 0.36),
            7.6,
            1,
        ),
        (
            Vec3::new(-0.22, 0.84, 0.14),
            Vec3::new(0.36, 0.30, 0.36),
            8.9,
            1,
        ),
        (
            Vec3::new(0.64, 0.32, -0.18),
            Vec3::new(0.34, 0.28, 0.34),
            10.3,
            0,
        ),
        (
            Vec3::new(-0.62, 0.34, 0.18),
            Vec3::new(0.36, 0.28, 0.34),
            11.7,
            1,
        ),
        (
            Vec3::new(0.0, 0.96, 0.0),
            Vec3::new(0.32, 0.24, 0.32),
            13.1,
            1,
        ),
    ];
    for &(center, radii, seed, slot) in tufts.iter() {
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            center,
            radii,
            (seed, 0.34),
            slot,
        );
    }
    let shrub_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2D7339), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4A964C), 0.74)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
        PbrMaterial::dielectric(Color::hex(0x5A402E), 0.88),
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

/// Builds a manicured architectural boxwood hedge inside a chamfered cut-stone planter with recessed plinth, coping rim, dark soil, and organically tufted leafy hedge mass.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material boxwood hedge planter mesh.
#[must_use]
fn build_boxwood_hedge_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(640);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(960);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(960);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.30, 0.0, -0.40),
        Vec3::new(1.30, 0.08, 0.40),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.34, 0.08, -0.43),
        Vec3::new(1.34, 0.34, 0.43),
        1,
    );
    append_eco_beveled_slat(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        (-1.38, 1.38),
        (0.37, 0.0, 0.0),
        (0.036, 0.46),
        1,
    );
    for idx in 0..7usize {
        let tuft_east: f32 = -1.02 + (idx as f32) * 0.34;
        let slot: u16 = if idx % 2 == 0 { 0 } else { 2 };
        append_eco_organic_canopy_cluster(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(tuft_east, 0.64, 0.0),
            Vec3::new(0.32, 0.32, 0.36),
            ((idx as f32) * 1.9 + 0.5, 0.24),
            slot,
        );
    }
    let hedge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x266B37), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xCBD5E1), 0.66)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::dielectric(Color::hex(0x378346), 0.75)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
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

/// Builds a realistic urban flowerbed with beveled cut-stone curb surround, dark mulch mound, arching leafy rosettes, and 12 multi-petal sculpted flower blooms on stems.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material urban flowerbed mesh.
#[must_use]
fn build_flowerbed_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(820);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(1100);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(1100);
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.26, 0.0, -0.70),
        Vec3::new(1.26, 0.18, 0.70),
        1,
    );
    append_eco_beveled_slat(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        (-1.28, 1.28),
        (0.20, -0.66, 0.0),
        (0.032, 0.075),
        1,
    );
    append_eco_beveled_slat(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        (-1.28, 1.28),
        (0.20, 0.66, 0.0),
        (0.032, 0.075),
        1,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-1.16, 0.16, -0.58),
        Vec3::new(1.16, 0.25, 0.58),
        6,
    );
    let blooms: [(f32, f32, f32, u16); 10] = [
        (-0.86, -0.26, 0.54, 2),
        (-0.56, 0.22, 0.58, 3),
        (-0.24, -0.30, 0.62, 4),
        (0.04, 0.14, 0.60, 5),
        (0.32, -0.22, 0.56, 2),
        (0.62, 0.26, 0.58, 3),
        (0.88, -0.18, 0.52, 4),
        (-0.72, 0.28, 0.50, 5),
        (0.14, -0.34, 0.54, 3),
        (0.76, -0.34, 0.50, 2),
    ];
    for (bloom_idx, &(flower_east, flower_north, flower_height, slot)) in blooms.iter().enumerate()
    {
        for leaf_idx in 0..4usize {
            let leaf_yaw: f32 = (leaf_idx as f32) * FRAC_PI_2 + (bloom_idx as f32) * 0.5;
            append_eco_leaf_blade(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(flower_east, 0.23, flower_north),
                (leaf_yaw, 0.24, 0.18, 0.042),
                0,
            );
        }
        let stem_top: Vec3 = Vec3::new(
            flower_east + ((bloom_idx as f32) * 1.3).sin() * 0.04,
            flower_height,
            flower_north,
        );
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(flower_east, 0.23, flower_north), 0.016),
                (stem_top, 0.012),
            ],
            5,
            0,
        );
        for petal_idx in 0..5usize {
            let petal_yaw: f32 = (petal_idx as f32) * TAU / 5.0 + (bloom_idx as f32) * 0.4;
            let (sin_petal, cos_petal): (f32, f32) = petal_yaw.sin_cos();
            let petal_tip: Vec3 = stem_top.add(Vec3::new(cos_petal * 0.14, 0.04, sin_petal * 0.14));
            let petal_side: Vec3 = Vec3::new(-sin_petal * 0.045, 0.0, cos_petal * 0.045);
            let petal_mid: Vec3 =
                stem_top.add(Vec3::new(cos_petal * 0.075, 0.032, sin_petal * 0.075));
            let mid_left: Vec3 = petal_mid.sub(petal_side);
            let mid_right: Vec3 = petal_mid.add(petal_side);
            let nrm: Vec3 = Vec3::new(0.0, 1.0, 0.0);
            let base: u32 = verts.len() as u32;
            verts.push(Vertex3D::new(stem_top, nrm));
            verts.push(Vertex3D::new(mid_left, nrm));
            verts.push(Vertex3D::new(petal_tip, nrm));
            verts.push(Vertex3D::new(mid_right, nrm));
            tris.push([base, base + 1, base + 2]);
            tris.push([base, base + 2, base + 3]);
            tri_mats.push(slot);
            tri_mats.push(slot);
        }
    }
    let leaf_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2F7D3B), 0.76)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x94A3B8), 0.72)
            .with_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::dielectric(Color::hex(0xE11D48), 0.60),
        PbrMaterial::dielectric(Color::hex(0xF59E0B), 0.60),
        PbrMaterial::dielectric(Color::hex(0xA855F7), 0.60),
        PbrMaterial::dielectric(Color::hex(0xFEF9C3), 0.58),
        PbrMaterial::dielectric(Color::hex(0x3B2A1E), 0.92),
    ];
    finalize_eco_mesh(
        ECO_MESH_FLOWERBED,
        verts,
        tris,
        tri_mats,
        leaf_mat,
        sub_mats,
        false,
    )
}

/// Builds a realistic riverside cluster of arching sword-shaped reed blades and curved cattail stalks with smooth cylindrical velvety brown seed heads.
///
/// # Returns
///
/// - `Mesh3D` - Multi-material riverside reeds mesh.
#[must_use]
fn build_river_reeds_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(680);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(840);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(840);
    let stalks: [(f32, f32, f32, f32); 7] = [
        (0.0, 0.0, 1.56, 0.14),
        (-0.24, 0.16, 1.34, -0.18),
        (0.26, -0.14, 1.44, 0.22),
        (-0.18, -0.24, 1.22, -0.16),
        (0.18, 0.26, 1.30, 0.16),
        (-0.08, 0.30, 1.18, 0.12),
        (0.32, 0.08, 1.26, -0.14),
    ];
    for (idx, &(stalk_east, stalk_north, stalk_height, lean)) in stalks.iter().enumerate() {
        let ang: f32 = (idx as f32) * 1.1;
        let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
        let top_east: f32 = stalk_east + cos_ang * lean;
        let top_north: f32 = stalk_north + sin_ang * lean;
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(stalk_east, 0.0, stalk_north), 0.024),
                (
                    Vec3::new(
                        stalk_east + cos_ang * lean * 0.4,
                        stalk_height * 0.5,
                        stalk_north + sin_ang * lean * 0.4,
                    ),
                    0.018,
                ),
                (Vec3::new(top_east, stalk_height, top_north), 0.011),
            ],
            6,
            0,
        );
        let cattail_base_elev: f32 = stalk_height - 0.36;
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (
                    Vec3::new(
                        stalk_east + cos_ang * lean * 0.72,
                        cattail_base_elev,
                        stalk_north + sin_ang * lean * 0.72,
                    ),
                    0.022,
                ),
                (
                    Vec3::new(
                        stalk_east + cos_ang * lean * 0.78,
                        cattail_base_elev + 0.05,
                        stalk_north + sin_ang * lean * 0.78,
                    ),
                    0.044,
                ),
                (
                    Vec3::new(
                        stalk_east + cos_ang * lean * 0.88,
                        cattail_base_elev + 0.22,
                        stalk_north + sin_ang * lean * 0.88,
                    ),
                    0.042,
                ),
                (
                    Vec3::new(
                        stalk_east + cos_ang * lean * 0.92,
                        cattail_base_elev + 0.27,
                        stalk_north + sin_ang * lean * 0.92,
                    ),
                    0.016,
                ),
            ],
            8,
            1,
        );
    }
    for blade_idx in 0..14usize {
        let yaw: f32 = (blade_idx as f32) * TAU / 14.0 + 0.2;
        let radial_off: f32 = 0.08 + ((blade_idx % 3) as f32) * 0.09;
        let (sin_yaw, cos_yaw): (f32, f32) = yaw.sin_cos();
        let blade_height: f32 = 0.92 + ((blade_idx * 3) % 5) as f32 * 0.11;
        append_eco_leaf_blade(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(cos_yaw * radial_off, 0.0, sin_yaw * radial_off),
            (
                yaw,
                blade_height,
                0.42 + ((blade_idx % 2) as f32) * 0.14,
                0.036,
            ),
            0,
        );
    }
    let reed_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x4D8B48), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x6B3A14), 0.88)];
    finalize_eco_mesh(
        ECO_MESH_RIVER_REEDS,
        verts,
        tris,
        tri_mats,
        reed_mat,
        sub_mats,
        false,
    )
}

/// Builds a weathered angular mossy granite river boulder cluster with stratified cleavage planes and grounded flat base.
///
/// # Returns
///
/// - `Mesh3D` - Mossy river boulder mesh.
#[must_use]
fn build_river_boulder_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(280);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(420);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(420);
    append_eco_weathered_rock(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.36, 0.0),
        Vec3::new(0.88, 0.56, 0.74),
        1.4,
        0,
    );
    append_eco_weathered_rock(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.48, 0.22, 0.28),
        Vec3::new(0.48, 0.34, 0.44),
        4.7,
        1,
    );
    append_eco_weathered_rock(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.46, 0.18, -0.24),
        Vec3::new(0.42, 0.28, 0.38),
        7.9,
        1,
    );
    let rock_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x64748B), 0.82)
        .with_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4E6852), 0.84)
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

/// Builds an organic park meadow grass clump of 16 curved tapering arching grass blades fanning outward from the root crown.
///
/// # Returns
///
/// - `Mesh3D` - Multi-blade tufted grass clump mesh.
#[must_use]
fn build_grass_clump_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(520);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(560);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(560);
    for idx in 0..16usize {
        let yaw: f32 = (idx as f32) * TAU / 16.0 + ((idx % 3) as f32) * 0.12;
        let root_rad: f32 = 0.04 + ((idx % 4) as f32) * 0.055;
        let (sin_yaw, cos_yaw): (f32, f32) = yaw.sin_cos();
        let height: f32 = 0.36 + ((idx * 5) % 7) as f32 * 0.045;
        let lean: f32 = 0.18 + ((idx % 3) as f32) * 0.08;
        append_eco_leaf_blade(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(cos_yaw * root_rad, 0.0, sin_yaw * root_rad),
            (yaw, height, lean, 0.028),
            if idx % 3 == 0 { 1 } else { 0 },
        );
    }
    let grass_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x469244), 0.78)
        .with_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x63AC53), 0.75)
            .with_surface_detail(SurfaceDetailMode::OrganicFoliage),
    ];
    finalize_eco_mesh(
        ECO_MESH_GRASS_CLUMP,
        verts,
        tris,
        tri_mats,
        grass_mat,
        sub_mats,
        false,
    )
}

/// Evaluates smooth deterministic 3D organic billow displacement in `[-1.0, 1.0]` for natural volumetric clouds, foliage tufts, and weathered rocks.
///
/// # Arguments
///
/// - `Vec3` - 3D sample point in local mesh space.
/// - `f32` - Deterministic phase seed.
///
/// # Returns
///
/// - `f32` - Smooth multi-octave billow perturbation.
#[must_use]
fn eco_organic_billow_3d(sample_pt: Vec3, seed: f32) -> f32 {
    let coord_east: f32 = sample_pt.get_x();
    let coord_elev: f32 = sample_pt.get_y();
    let coord_north: f32 = sample_pt.get_z();
    let wave_low: f32 = (coord_east * 1.15 + seed).sin()
        * (coord_north * 1.08 - seed * 0.7).cos()
        * (coord_elev * 1.25 + 0.6).cos();
    let wave_mid: f32 = (coord_east * 2.42 - coord_north * 1.95 + seed * 1.7).sin()
        * (coord_elev * 2.15 + coord_north * 1.45 - seed * 0.4).cos();
    let wave_high: f32 = (coord_east * 4.85 + coord_elev * 3.70 - seed * 2.3).cos()
        * (coord_north * 4.40 - coord_east * 2.85 + seed * 1.1).sin();
    wave_low * 0.54 + wave_mid * 0.31 + wave_high * 0.15
}

/// Evaluates an organically displaced cumulus cloud lobe surface point with a softly flattened condensation base.
///
/// # Arguments
///
/// - `Vec3` - Lobe center in local cloud coordinates.
/// - `Vec3` - Clamped ellipsoid radii along each axis.
/// - `Vec3` - Unit sphere sample direction.
/// - `f32` - Deterministic billow seed.
///
/// # Returns
///
/// - `Vec3` - Displaced 3D vertex position on the cloud lobe surface.
#[must_use]
fn sample_eco_cloud_lobe_point(center: Vec3, radii: Vec3, unit_dir: Vec3, seed: f32) -> Vec3 {
    let base_pt: Vec3 = Vec3::new(
        center.get_x() + unit_dir.get_x() * radii.get_x(),
        center.get_y() + unit_dir.get_y() * radii.get_y(),
        center.get_z() + unit_dir.get_z() * radii.get_z(),
    );
    let disp: f32 = eco_organic_billow_3d(base_pt.scale(0.55), seed);
    let top_boost: f32 = (unit_dir.get_y() * 0.5 + 0.5).clamp(0.0, 1.0);
    let rad_scale: f32 = 1.0 + disp * (0.14 + 0.14 * top_boost);
    let flat_elev: f32 = if unit_dir.get_y() < -0.18 {
        -0.18 + (unit_dir.get_y() + 0.18) * 0.42
    } else {
        unit_dir.get_y()
    };
    Vec3::new(
        center.get_x() + unit_dir.get_x() * radii.get_x() * rad_scale,
        center.get_y() + flat_elev * radii.get_y() * rad_scale,
        center.get_z() + unit_dir.get_z() * radii.get_z() * rad_scale,
    )
}

/// Appends an organically billowing FBM-displaced cumulus cloud lobe with a soft flattened condensation base and smooth recomputed vertex normals.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle buffer.
/// - `&mut Vec<u16>` - Destination per-triangle material slot table.
/// - `(Vec3, Vec3)` - Lobe `(center, radii)` in local cloud coordinates.
/// - `(usize, usize)` - `(lon_segs, lat_rings)` resolution (`>= (10, 6)`).
/// - `f32` - Deterministic billow seed.
/// - `u16` - Material slot index.
fn append_eco_cloud_lobe(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    tri_mats: &mut Vec<u16>,
    lobe_bounds: (Vec3, Vec3),
    grid: (usize, usize),
    seed: f32,
    mat_slot: u16,
) {
    let (center, radii): (Vec3, Vec3) = lobe_bounds;
    let lon_segs: usize = grid.0.max(10);
    let lat_rings: usize = grid.1.max(6);
    let base_vert: usize = verts.len();
    let base_tri: usize = tris.len();
    let clamped_radii: Vec3 = Vec3::new(
        radii.get_x().max(0.2),
        radii.get_y().max(0.2),
        radii.get_z().max(0.2),
    );
    verts.push(Vertex3D::new(
        sample_eco_cloud_lobe_point(center, clamped_radii, Vec3::new(0.0, 1.0, 0.0), seed),
        Vec3::new(0.0, 1.0, 0.0),
    ));
    for ring in 1..lat_rings {
        let phi: f32 = PI * (ring as f32) / (lat_rings as f32);
        let (sin_phi, cos_phi): (f32, f32) = phi.sin_cos();
        for seg in 0..lon_segs {
            let theta: f32 = TAU * (seg as f32) / (lon_segs as f32);
            let (sin_theta, cos_theta): (f32, f32) = theta.sin_cos();
            let pos: Vec3 = sample_eco_cloud_lobe_point(
                center,
                clamped_radii,
                Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta),
                seed,
            );
            verts.push(Vertex3D::new(pos, Vec3::zero()));
        }
    }
    verts.push(Vertex3D::new(
        sample_eco_cloud_lobe_point(center, clamped_radii, Vec3::new(0.0, -1.0, 0.0), seed),
        Vec3::new(0.0, -1.0, 0.0),
    ));
    let top_idx: u32 = base_vert as u32;
    let ring_start: u32 = top_idx + 1;
    let bot_idx: u32 = (verts.len() - 1) as u32;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        tris.push([top_idx, ring_start + next as u32, ring_start + seg as u32]);
        tri_mats.push(mat_slot);
    }
    for ring in 0..lat_rings.saturating_sub(2) {
        let upper_ring: u32 = ring_start + (ring * lon_segs) as u32;
        let lower_ring: u32 = ring_start + ((ring + 1) * lon_segs) as u32;
        for seg in 0..lon_segs {
            let next: usize = (seg + 1) % lon_segs;
            let upper_curr: u32 = upper_ring + seg as u32;
            let upper_next: u32 = upper_ring + next as u32;
            let lower_curr: u32 = lower_ring + seg as u32;
            let lower_next: u32 = lower_ring + next as u32;
            tris.push([upper_curr, upper_next, lower_next]);
            tris.push([upper_curr, lower_next, lower_curr]);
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
    let local_count: usize = verts.len() - base_vert;
    let mut accum: Vec<Vec3> = vec![Vec3::zero(); local_count];
    for tri in tris[base_tri..].iter() {
        let idx_first: usize = (tri[0] as usize) - base_vert;
        let idx_second: usize = (tri[1] as usize) - base_vert;
        let idx_third: usize = (tri[2] as usize) - base_vert;
        let pos_first: Vec3 = verts[tri[0] as usize].get_position();
        let pos_second: Vec3 = verts[tri[1] as usize].get_position();
        let pos_third: Vec3 = verts[tri[2] as usize].get_position();
        let fnrm: Vec3 = pos_second.sub(pos_first).cross(pos_third.sub(pos_first));
        accum[idx_first] = accum[idx_first].add(fnrm);
        accum[idx_second] = accum[idx_second].add(fnrm);
        accum[idx_third] = accum[idx_third].add(fnrm);
    }
    for (offset, norm_sum) in accum.into_iter().enumerate() {
        let len_sq: f32 = norm_sum.dot(norm_sum);
        let nrm: Vec3 = if len_sq > 1.0e-10 {
            norm_sum.scale(1.0 / len_sq.sqrt())
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        verts[base_vert + offset].set_normal(nrm);
    }
}

/// Builds a multi-lobe volumetric 3D cumulus cloud cluster mesh (`large_cluster == true` uses 8 organically displaced billowing lobes, else 5 puffs).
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
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(640);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(1100);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(1100);
    let name: &str = if large_cluster {
        ECO_MESH_CLOUD_LARGE
    } else {
        ECO_MESH_CLOUD_PUFF
    };
    if large_cluster {
        let lobes: [(Vec3, Vec3, f32); 8] = [
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(5.4, 2.35, 4.0), 0.7),
            (Vec3::new(-4.3, -0.22, 0.5), Vec3::new(3.8, 1.75, 3.1), 1.9),
            (Vec3::new(4.5, -0.18, -0.6), Vec3::new(4.0, 1.85, 3.2), 3.1),
            (Vec3::new(-1.5, 1.85, -0.25), Vec3::new(3.4, 2.25, 2.8), 4.4),
            (Vec3::new(2.1, 1.60, 0.55), Vec3::new(3.1, 2.00, 2.5), 5.8),
            (Vec3::new(0.3, -0.30, 2.8), Vec3::new(3.6, 1.55, 2.4), 7.2),
            (Vec3::new(-1.2, -0.25, -2.6), Vec3::new(3.3, 1.48, 2.3), 8.6),
            (Vec3::new(0.2, 2.75, 0.1), Vec3::new(2.3, 1.65, 2.1), 10.1),
        ];
        for &(center, radii, seed) in lobes.iter() {
            append_eco_cloud_lobe(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                (center, radii),
                (12, 7),
                seed,
                0,
            );
        }
    } else {
        let lobes: [(Vec3, Vec3, f32); 5] = [
            (Vec3::new(0.0, 0.0, 0.0), Vec3::new(3.8, 1.72, 2.8), 1.3),
            (Vec3::new(-2.7, -0.18, 0.35), Vec3::new(2.6, 1.32, 2.2), 2.7),
            (Vec3::new(2.8, -0.15, -0.25), Vec3::new(2.7, 1.38, 2.2), 4.1),
            (Vec3::new(0.25, 1.38, 0.05), Vec3::new(2.4, 1.55, 2.0), 5.5),
            (Vec3::new(-0.4, -0.15, 1.75), Vec3::new(2.2, 1.15, 1.7), 6.9),
        ];
        for &(center, radii, seed) in lobes.iter() {
            append_eco_cloud_lobe(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                (center, radii),
                (12, 7),
                seed,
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
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(180);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(240);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(240);
    let body_pts: [(Vec3, f32); 7] = [
        (Vec3::new(0.0, 0.05, -0.58), 0.075),
        (Vec3::new(0.0, 0.06, -0.44), 0.105),
        (Vec3::new(0.0, 0.03, -0.22), 0.145),
        (Vec3::new(0.0, 0.0, 0.04), 0.175),
        (Vec3::new(0.0, -0.01, 0.28), 0.135),
        (Vec3::new(0.0, 0.01, 0.50), 0.075),
        (Vec3::new(0.0, 0.02, 0.66), 0.030),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &body_pts, 10, 0);
    append_eco_curved_tube(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        &[
            (Vec3::new(0.0, 0.045, -0.60), 0.034),
            (Vec3::new(0.0, 0.038, -0.74), 0.018),
            (Vec3::new(0.0, 0.020, -0.82), 0.006),
        ],
        6,
        1,
    );
    for tail_idx in -2..=2_i32 {
        let ang: f32 = (tail_idx as f32) * 0.18;
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(0.0, 0.01, 0.48), 0.030),
                (
                    Vec3::new(ang.sin() * 0.40, 0.025, 0.50 + ang.cos() * 0.38),
                    0.020,
                ),
            ],
            5,
            2,
        );
    }
    let plumage_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xF8FAFC), 0.58);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xF59E0B), 0.44),
        PbrMaterial::dielectric(Color::hex(0x475569), 0.56),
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

/// Builds an articulated cambered-airfoil gull wing mesh rooted at `(0, 0, 0)` extending outward along `-X` (`left_wing == true`) or `+X` with swept inner arm and tapered primary feathers.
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
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(140);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(180);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(180);
    let sign: f32 = if left_wing { -1.0 } else { 1.0 };
    let inner_pts: [(Vec3, f32); 4] = [
        (Vec3::new(sign * 0.08, 0.02, -0.04), 0.065),
        (Vec3::new(sign * 0.34, 0.08, -0.08), 0.056),
        (Vec3::new(sign * 0.62, 0.11, -0.06), 0.046),
        (Vec3::new(sign * 0.84, 0.08, 0.02), 0.036),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &inner_pts, 6, 0);
    let outer_pts: [(Vec3, f32); 4] = [
        (Vec3::new(sign * 0.80, 0.08, 0.02), 0.036),
        (Vec3::new(sign * 1.04, 0.03, 0.10), 0.028),
        (Vec3::new(sign * 1.28, -0.02, 0.18), 0.018),
        (Vec3::new(sign * 1.46, -0.04, 0.25), 0.008),
    ];
    append_eco_curved_tube(&mut verts, &mut tris, &mut tri_mats, &outer_pts, 6, 1);
    for feather_idx in 0..4usize {
        let frac: f32 = (feather_idx as f32) / 3.0;
        let root_east: f32 = sign * (0.20 + frac * 0.72);
        let root_north: f32 = -0.04 + frac * 0.08;
        append_eco_curved_tube(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            &[
                (Vec3::new(root_east, 0.05, root_north), 0.028),
                (
                    Vec3::new(root_east + sign * 0.12, 0.02, root_north + 0.28),
                    0.014,
                ),
            ],
            5,
            if feather_idx >= 2 { 1 } else { 0 },
        );
    }
    let wing_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xE2E8F0), 0.58);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x334155), 0.54)];
    let name: &str = if left_wing {
        ECO_MESH_BIRD_WING_LEFT
    } else {
        ECO_MESH_BIRD_WING_RIGHT
    };
    finalize_eco_mesh(name, verts, tris, tri_mats, wing_mat, sub_mats, true)
}

/// Wraps the sculpted `LOD0` park bench with a clean sculpted `LOD1` silhouette for distant GPU rendering and fast static BVH/collision queries.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier sculpted park bench LOD chain.
#[must_use]
fn build_park_bench_lod() -> MeshLodChain {
    let lod0: Mesh3D = build_park_bench_mesh();
    let wood_mat: PbrMaterial = lod0.get_material();
    let sub_mats: Vec<PbrMaterial> = lod0.get_sub_materials().clone();
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_box(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(-0.94, 0.405, -0.20),
        Vec3::new(0.94, 0.475, 0.24),
        0,
    );
    append_eco_box(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(-0.94, 0.54, -0.235),
        Vec3::new(0.94, 0.90, -0.165),
        0,
    );
    for side in [-0.76_f32, 0.76_f32] {
        append_eco_box(
            &mut lod1_verts,
            &mut lod1_tris,
            &mut lod1_mats,
            Vec3::new(side - 0.045, 0.0, -0.25),
            Vec3::new(side + 0.045, 0.68, 0.25),
            1,
        );
    }
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_PARK_BENCH,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        wood_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Wraps the sculpted `LOD0` hooded street trash bin with a clean sculpted `LOD1` cylinder silhouette.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier sculpted trash bin LOD chain.
#[must_use]
fn build_trash_bin_lod() -> MeshLodChain {
    let lod0: Mesh3D = build_trash_bin_mesh();
    let body_mat: PbrMaterial = lod0.get_material();
    let sub_mats: Vec<PbrMaterial> = lod0.get_sub_materials().clone();
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(96);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(96);
    append_eco_lathe(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::zero(),
        &[
            (0.0, 0.28),
            (0.78, 0.30),
            (0.86, 0.32),
            (1.06, 0.24),
            (1.10, 0.04),
        ],
        (8, 0, 0.0),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_TRASH_BIN,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        body_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
}

/// Wraps the sculpted `LOD0` ornamental shrub with a clean sculpted organic `LOD1` canopy silhouette.
///
/// # Returns
///
/// - `MeshLodChain` - Two-tier sculpted shrub LOD chain.
#[must_use]
fn build_shrub_lod() -> MeshLodChain {
    let lod0: Mesh3D = build_shrub_mesh();
    let leaf_mat: PbrMaterial = lod0.get_material();
    let sub_mats: Vec<PbrMaterial> = lod0.get_sub_materials().clone();
    let mut lod1_verts: Vec<Vertex3D> = Vec::with_capacity(140);
    let mut lod1_tris: Vec<[u32; 3]> = Vec::with_capacity(180);
    let mut lod1_mats: Vec<u16> = Vec::with_capacity(180);
    append_eco_organic_canopy_cluster(
        &mut lod1_verts,
        &mut lod1_tris,
        &mut lod1_mats,
        Vec3::new(0.0, 0.56, 0.0),
        Vec3::new(0.88, 0.56, 0.84),
        (1.7, 0.22),
        0,
    );
    let lod1: Mesh3D = finalize_eco_mesh(
        ECO_MESH_SHRUB,
        lod1_verts,
        lod1_tris,
        lod1_mats,
        leaf_mat,
        sub_mats,
        true,
    );
    let mut chain: MeshLodChain = MeshLodChain::single_level(lod0);
    chain.get_mut_levels().push(lod1);
    chain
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
        sign_stop: world.register_mesh(MeshLodChain::with_mid_lod(build_roadside_sign_mesh(
            RoadsideSignKind3D::StopOctagon,
        ))),
        sign_crosswalk: world.register_mesh(MeshLodChain::with_mid_lod(build_roadside_sign_mesh(
            RoadsideSignKind3D::CrosswalkDiamond,
        ))),
        sign_speed: world.register_mesh(MeshLodChain::with_mid_lod(build_roadside_sign_mesh(
            RoadsideSignKind3D::SpeedLimit,
        ))),
        sign_wayfinding: world.register_mesh(MeshLodChain::with_mid_lod(build_roadside_sign_mesh(
            RoadsideSignKind3D::DirectionalBlade,
        ))),
        trash_bin: world.register_mesh(build_trash_bin_lod()),
        park_bench: world.register_mesh(build_park_bench_lod()),
        bollard: world.register_mesh(MeshLodChain::with_mid_lod(build_bollard_mesh())),
        fire_hydrant: world.register_mesh(MeshLodChain::with_mid_lod(build_fire_hydrant_mesh())),
        bus_shelter: world.register_mesh(MeshLodChain::with_mid_lod(build_bus_shelter_mesh())),
        promenade_lamp: world
            .register_mesh(MeshLodChain::with_mid_lod(build_promenade_lamp_mesh())),
        bridge_parapet: world
            .register_mesh(MeshLodChain::with_mid_lod(build_bridge_parapet_mesh())),
        bridge_deck: world.register_mesh(MeshLodChain::with_mid_lod(build_road_bridge_deck_mesh())),
        footbridge: world.register_mesh(MeshLodChain::with_mid_lod(build_footbridge_mesh())),
        river_embankment: world
            .register_mesh(MeshLodChain::with_mid_lod(build_river_embankment_mesh())),
        midrise_brick: world.register_mesh(MeshLodChain::from_mesh(build_midrise_brick_mesh())),
        terrace_stone: world.register_mesh(MeshLodChain::from_mesh(build_terrace_stone_mesh())),
        coastal_hill: world.register_mesh(MeshLodChain::from_mesh(build_coastal_hill_mesh())),
        tree_oak: world.register_mesh(build_tree_oak_lod()),
        tree_cypress: world.register_mesh(build_tree_cypress_lod()),
        tree_willow: world.register_mesh(build_tree_willow_lod()),
        tree_cherry: world.register_mesh(build_tree_cherry_lod()),
        tree_pine: world.register_mesh(build_tree_pine_lod()),
        shrub: world.register_mesh(build_shrub_lod()),
        boxwood_hedge: world.register_mesh(MeshLodChain::with_mid_lod(build_boxwood_hedge_mesh())),
        flowerbed: world.register_mesh(MeshLodChain::with_mid_lod(build_flowerbed_mesh())),
        river_reeds: world.register_mesh(MeshLodChain::with_mid_lod(build_river_reeds_mesh())),
        river_boulder: world.register_mesh(MeshLodChain::with_mid_lod(build_river_boulder_mesh())),
        grass_clump: world.register_mesh(MeshLodChain::with_mid_lod(build_grass_clump_mesh())),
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

/// Applies active red/amber/green lens materials for a single `TrafficSignalUnit3D` directly into `objs`.
///
/// # Arguments
///
/// - `&mut [SceneObject3D]` - Mutable scene object slice owning the lens objects.
/// - `&mut TrafficSignalUnit3D` - Signal unit whose lenses are updated.
/// - `TrafficLightPhase3D` - Target illumination phase.
fn apply_traffic_signal_phase(
    objs: &mut [SceneObject3D],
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
        apply_traffic_signal_phase(
            world.get_mut_objects().as_mut_slice(),
            &mut unit,
            init_phase,
        );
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
        (11.8, -33.2),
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
        let deck_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x0E131C), 0.08, 0.24, 0.62)
            .with_surface_detail(SurfaceDetailMode::RoadSurface);
        let _: usize = world.spawn_object(
            &format!("{ECO_PREFIX_BRIDGE_DECK}_{b_idx}"),
            kit.get_bridge_deck(),
            Transform3D::new(Vec3::new(rcx, 0.0, bz), 0.0, Vec3::splat(1.0)),
            deck_mat,
            false,
        );
        struct_count += 1;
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
    let emb_zs: [f32; 16] = [
        -240.0, -222.0, -194.0, -162.0, -140.0, -94.0, -76.0, -34.0, -16.0, 22.0, 52.0, 82.0,
        146.0, 178.0, 210.0, 236.0,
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
                    Vec3::new(rcx + side * 11.45, 0.0, ez),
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
    let strip_count: usize = 22;
    let strip_north_min: f32 = -264.0;
    let strip_north_step: f32 = 24.0;
    let mut water_serial: usize = 0;
    for idx in 0..strip_count {
        let north_start: f32 = strip_north_min + (idx as f32) * strip_north_step;
        let north_end: f32 = north_start + strip_north_step;
        let north_mid: f32 = (north_start + north_end) * 0.5;
        let east_mid: f32 = river_center_x(north_mid);
        let strip_mesh: usize =
            world.register_mesh(MeshLodChain::single_level(build_river_water_strip_mesh(
                &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_{idx}"),
                north_start,
                north_end,
            )));
        let strip_transform: Transform3D = Transform3D::new(
            Vec3::new(east_mid, RIVER_WATER_SURFACE_ELEV, north_mid),
            0.0,
            Vec3::splat(1.0),
        );
        let obj_idx: usize = world.spawn_object(
            &format!("{ECO_PREFIX_RIVER_WATER}_{water_serial}"),
            strip_mesh,
            strip_transform,
            river_mat,
            false,
        );
        eco_state.get_mut_river_water_objects().push(obj_idx);
        water_serial += 1;
    }
    for (estuary_idx, &side_sign) in [-1.0_f32, 1.0_f32].iter().enumerate() {
        let base_north: f32 = side_sign * RIVER_ESTUARY_ABS_Z;
        let east_start: f32 = river_center_x(base_north) + 8.5;
        let east_end_bay: f32 = 160.0;
        let east_mid_split: f32 = (east_start + east_end_bay) * 0.5;
        for (part_idx, &(seg_start, seg_end)) in
            [(east_start, east_mid_split), (east_mid_split, east_end_bay)]
                .iter()
                .enumerate()
        {
            let est_mesh: usize =
                world.register_mesh(MeshLodChain::single_level(build_estuary_water_strip_mesh(
                    &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_est_{estuary_idx}_{part_idx}"),
                    seg_start,
                    seg_end,
                    side_sign,
                )));
            let est_transform: Transform3D = Transform3D::new(
                Vec3::new(
                    (seg_start + seg_end) * 0.5,
                    RIVER_WATER_SURFACE_ELEV,
                    base_north,
                ),
                0.0,
                Vec3::splat(1.0),
            );
            let obj_idx: usize = world.spawn_object(
                &format!("{ECO_PREFIX_RIVER_WATER}_{water_serial}"),
                est_mesh,
                est_transform,
                river_mat,
                false,
            );
            eco_state.get_mut_river_water_objects().push(obj_idx);
            water_serial += 1;
        }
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
    let oak_coords: [(f32, f32, f32); 18] = [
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
        (-56.0, -124.0, 1.08),
        (-56.0, 124.0, 1.08),
        (-48.0, -226.0, 1.10),
        (-48.0, 226.0, 1.10),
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
    let willow_zs: [(f32, f32); 30] = [
        (-242.0, 1.0),
        (-238.0, -1.0),
        (-224.0, 1.0),
        (-224.0, -1.0),
        (-214.0, 1.0),
        (-210.0, -1.0),
        (-192.0, 1.0),
        (-192.0, -1.0),
        (-178.0, 1.0),
        (-176.0, -1.0),
        (-148.0, 1.0),
        (-150.0, -1.0),
        (-132.0, -1.0),
        (-132.0, 1.0),
        (-116.0, -1.0),
        (-116.0, 1.0),
        (-98.0, 1.0),
        (-84.0, -1.0),
        (-62.0, 1.0),
        (-26.0, -1.0),
        (16.0, -1.0),
        (36.0, 1.0),
        (66.0, -1.0),
        (94.0, 1.0),
        (116.0, -1.0),
        (116.0, 1.0),
        (158.0, 1.0),
        (164.0, -1.0),
        (194.0, 1.0),
        (228.0, -1.0),
    ];
    for (idx, &(willow_north, side)) in willow_zs.iter().enumerate() {
        let bank_off: f32 = if idx % 2 == 0 { 16.8 } else { 18.2 };
        let willow_east: f32 = river_center_x(willow_north) + side * bank_off;
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_TREE_WILLOW}_{idx}"),
            kit.get_tree_willow(),
            Transform3D::new(
                Vec3::new(willow_east, 0.0, willow_north),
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
    let pine_coords: [(f32, f32, f32); 24] = [
        (-108.0, -238.0, 1.14),
        (-108.0, -204.0, 1.12),
        (-108.0, -164.0, 1.15),
        (-108.0, 164.0, 1.15),
        (-108.0, 204.0, 1.12),
        (-108.0, 238.0, 1.14),
        (-94.0, -236.0, 1.10),
        (-94.0, 236.0, 1.10),
        (-74.0, -240.0, 1.12),
        (-36.0, -234.0, 1.10),
        (10.0, -228.0, 1.10),
        (24.0, -234.0, 1.10),
        (42.0, -236.0, 1.12),
        (88.0, -236.0, 1.12),
        (-74.0, 240.0, 1.12),
        (-36.0, 234.0, 1.10),
        (10.0, 228.0, 1.10),
        (24.0, 234.0, 1.10),
        (42.0, 236.0, 1.12),
        (88.0, 236.0, 1.12),
        (-58.0, -242.0, 1.12),
        (-58.0, 242.0, 1.12),
        (124.0, -236.0, 1.12),
        (124.0, 236.0, 1.12),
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
    let shrub_coords: [(f32, f32); 22] = [
        (-14.6, -6.0),
        (14.6, -6.0),
        (-14.6, 20.0),
        (14.6, 20.0),
        (-14.6, -54.0),
        (14.6, -54.0),
        (-14.6, 78.0),
        (14.6, 78.0),
        (-14.6, -98.0),
        (14.6, -98.0),
        (-14.6, 110.0),
        (14.6, 110.0),
        (-54.0, -64.0),
        (-54.0, 42.0),
        (river_center_x(-84.0) + 13.6, -84.0),
        (river_center_x(-42.0) + 13.6, -42.0),
        (river_center_x(16.0) + 13.6, 16.0),
        (river_center_x(62.0) + 13.6, 62.0),
        (river_center_x(-144.0) - 13.6, -144.0),
        (river_center_x(-28.0) - 13.6, -28.0),
        (river_center_x(44.0) - 13.6, 44.0),
        (river_center_x(164.0) - 13.6, 164.0),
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
    for (idx, &reed_north) in reed_zs.iter().enumerate() {
        let side: f32 = if idx.is_multiple_of(2) { 1.0 } else { -1.0 };
        let reed_east: f32 = river_center_x(reed_north) + side * 8.15;
        let reed_elev: f32 = river_bed_height(reed_east, reed_north);
        let base_pos: Vec3 = Vec3::new(reed_east, reed_elev, reed_north);
        let base_yaw: f32 = (idx as f32) * 0.85;
        let base_scale: Vec3 = Vec3::splat(1.05);
        let reed_transform: Transform3D = Transform3D::new(base_pos, base_yaw, base_scale);
        let local_bounds: AxisAlignedBox3D = world
            .get_mesh_library()
            .get(kit.get_river_reeds())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-0.5), Vec3::splat(0.5)));
        let cand_bounds: AxisAlignedBox3D = reed_transform.transform_bounds(local_bounds);
        if !tracker.can_place_static(cand_bounds, 0.16) {
            continue;
        }
        let obj_idx: usize = spawn_animated_eco_prop(
            world,
            &format!("{ECO_PREFIX_REED}_{idx}"),
            kit.get_river_reeds(),
            reed_transform,
            reed_mat,
            false,
        );
        tracker.reserve_static(cand_bounds);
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
    for (idx, &boulder_north) in boulder_zs.iter().enumerate() {
        let side: f32 = if idx.is_multiple_of(2) { -1.0 } else { 1.0 };
        let boulder_east: f32 = river_center_x(boulder_north) + side * 12.2;
        let boulder_elev: f32 = river_bed_height(boulder_east, boulder_north);
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &format!("{ECO_PREFIX_BOULDER}_{idx}"),
            kit.get_river_boulder(),
            Transform3D::new(
                Vec3::new(boulder_east, boulder_elev, boulder_north),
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
    register_interactive_city_props(world, &mut eco_state);
    eco_state.set_populated(true);
    world.set_city_ecosystem(eco_state);
    step_city_ecosystem(world, 0.016, 0.0);
}

/// Registers knockable urban street furniture (trash bins, fire hydrants, streetlamps, bollards, benches, signs) and crushable flora (flowerbeds, shrubs, reeds, grass) as dynamic interactive props.
///
/// # Arguments
///
/// - `&mut World3D` - Populated open-world city.
/// - `&mut CityEcosystemState3D` - Ecosystem state receiving interactive prop handles.
fn register_interactive_city_props(world: &mut World3D, eco_state: &mut CityEcosystemState3D) {
    let mut pending_props: Vec<InteractiveProp3D> = Vec::with_capacity(180);
    let mut lamp_head_map: Vec<(usize, usize, Transform3D)> = Vec::new();
    for (obj_idx, obj) in world.get_objects().iter().enumerate() {
        let obj_name: &str = obj.get_name().as_str();
        if let Some(suffix) = obj_name.strip_prefix(CITY_OBJ_LAMP_HEAD_PREFIX)
            && let Ok(lamp_serial) = suffix.parse::<usize>()
        {
            lamp_head_map.push((lamp_serial, obj_idx, obj.get_transform()));
        }
    }
    let light_positions: Vec<Vec3> = world
        .get_point_lights()
        .iter()
        .map(PointLight3D::get_position)
        .collect();
    for (obj_idx, obj) in world.get_objects().iter().enumerate() {
        let obj_name: &str = obj.get_name().as_str();
        let spec_opt: Option<(InteractivePropKind3D, f32, f32)> = if obj_name
            .starts_with(ECO_PREFIX_TRASH_BIN)
        {
            Some((InteractivePropKind3D::TrashBin, 0.65, 0.36))
        } else if obj_name.starts_with(ECO_PREFIX_HYDRANT) {
            Some((InteractivePropKind3D::FireHydrant, 0.56, 0.24))
        } else if obj_name.starts_with(ECO_PREFIX_PROMENADE_LAMP)
            || obj_name.starts_with(ECO_PREFIX_LAMP_POLE)
        {
            Some((InteractivePropKind3D::StreetLamp, 0.62, 0.22))
        } else if obj_name.starts_with(ECO_PREFIX_BOLLARD) {
            Some((InteractivePropKind3D::Bollard, 0.48, 0.18))
        } else if obj_name.starts_with(ECO_PREFIX_BENCH) {
            Some((InteractivePropKind3D::ParkBench, 0.96, 0.30))
        } else if obj_name.starts_with(ECO_PREFIX_ROAD_SIGN) {
            Some((InteractivePropKind3D::RoadSign, 0.50, 0.22))
        } else if obj_name.starts_with(ECO_PREFIX_FLOWERBED) {
            Some((InteractivePropKind3D::Flowerbed, 1.15, 0.0))
        } else if obj_name.starts_with(ECO_PREFIX_SHRUB) {
            Some((InteractivePropKind3D::FoliageClump, 1.05, 0.0))
        } else if obj_name.starts_with(ECO_PREFIX_REED) || obj_name.starts_with(ECO_PREFIX_GRASS) {
            Some((InteractivePropKind3D::FoliageClump, 0.92, 0.0))
        } else {
            None
        };
        let Some((prop_kind, hit_radius, rest_height)) = spec_opt else {
            continue;
        };
        let prop_tr: Transform3D = obj.get_transform();
        let mut entry: InteractiveProp3D =
            InteractiveProp3D::new_upright(obj_idx, prop_kind, prop_tr, hit_radius, rest_height);
        if let Some(suffix) = obj_name.strip_prefix(ECO_PREFIX_LAMP_POLE)
            && let Ok(lamp_serial) = suffix.parse::<usize>()
            && let Some(&(_, head_idx, head_tr)) = lamp_head_map
                .iter()
                .find(|&&(serial, _, _): &&(usize, usize, Transform3D)| serial == lamp_serial)
        {
            entry.set_attached_obj_index(Some(head_idx));
            entry.set_attached_local_offset(head_tr.get_position().sub(prop_tr.get_position()));
            entry.set_attached_base_scale(head_tr.get_scale());
            let head_pos: Vec3 = head_tr.get_position();
            let nearest_light: Option<usize> = light_positions
                .iter()
                .enumerate()
                .min_by(
                    |(_, left_pos): &(usize, &Vec3), (_, right_pos): &(usize, &Vec3)| {
                        let left_dist: f32 = left_pos.sub(head_pos).length_sq();
                        let right_dist: f32 = right_pos.sub(head_pos).length_sq();
                        left_dist.total_cmp(&right_dist)
                    },
                )
                .and_then(|(light_idx, light_pos): (usize, &Vec3)| {
                    if light_pos.sub(head_pos).length_sq() < 4.0 {
                        Some(light_idx)
                    } else {
                        None
                    }
                });
            entry.set_attached_light_index(nearest_light);
        }
        pending_props.push(entry);
    }
    for prop in pending_props.iter() {
        let primary_idx: usize = prop.get_object_index();
        if let Some(obj_mut) = world.get_mut_objects().get_mut(primary_idx) {
            obj_mut.set_is_dynamic(true);
            obj_mut.set_ray_trace_caster(false);
            obj_mut.set_solid_collider(false);
        }
        if let Some(attached_idx) = prop.get_attached_obj_index()
            && let Some(attached_mut) = world.get_mut_objects().get_mut(attached_idx)
        {
            attached_mut.set_is_dynamic(true);
            attached_mut.set_ray_trace_caster(false);
            attached_mut.set_solid_collider(false);
        }
    }
    let mut tree_anchors: Vec<(Vec3, bool)> = Vec::with_capacity(96);
    for obj in world.get_objects().iter() {
        let obj_name: &str = obj.get_name().as_str();
        let is_cherry: bool = obj_name.starts_with(ECO_PREFIX_TREE_CHERRY);
        let is_tree: bool =
            is_cherry || obj_name.starts_with("eco_tree_") || obj_name.starts_with("palm_");
        if is_tree {
            tree_anchors.push((obj.get_transform().get_position(), is_cherry));
        }
    }
    world.set_bvh_dirty(true);
    eco_state.set_interactive_props(pending_props);
    eco_state.set_tree_canopy_anchors(tree_anchors);
}

/// Emits stylized impact debris, electric sparks, water geyser bursts, or crushed petals/leaves for an interactive prop.
///
/// # Arguments
///
/// - `&mut NiagaraSystem3D` - Active 3D particle emitter system.
/// - `Vec3` - World-space emission origin.
/// - `Vec3` - Impact travel direction vector.
/// - `InteractivePropKind3D` - Category selecting particle palette and kinematics.
/// - `bool` - `true` for ongoing fire-hydrant vertical water geyser emission.
fn emit_interactive_prop_particles(
    niagara: &mut NiagaraSystem3D,
    origin: Vec3,
    impact_dir: Vec3,
    prop_kind: InteractivePropKind3D,
    is_geyser: bool,
) {
    if niagara.get_active_count() >= 256 {
        return;
    }
    let mut emitter: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
    if is_geyser {
        emitter.set_origin(origin.add(Vec3::new(0.0, 0.35, 0.0)));
        emitter.set_base_velocity(Vec3::new(0.0, 9.6, 0.0));
        emitter.set_velocity_spread(1.65);
        emitter.set_start_color(Color::rgba(220, 245, 255, 215));
        emitter.set_end_color(Color::rgba(145, 218, 248, 0));
        emitter.set_start_size_m(0.18);
        emitter.set_end_size_m(0.68);
        emitter.set_min_lifetime(0.45);
        emitter.set_max_lifetime(0.88);
        emitter.set_drag(0.85);
        emitter.set_turbulence(1.4);
        emitter.set_emissive_boost(0.35);
        niagara.emit_burst(3, &emitter);
        return;
    }
    match prop_kind {
        InteractivePropKind3D::Flowerbed => {
            emitter.set_origin(origin.add(Vec3::new(0.0, 0.35, 0.0)));
            emitter.set_base_velocity(impact_dir.scale(3.4).add(Vec3::new(0.0, 3.2, 0.0)));
            emitter.set_velocity_spread(2.4);
            emitter.set_start_color(Color::rgba(255, 130, 178, 235));
            emitter.set_end_color(Color::rgba(255, 224, 118, 0));
            emitter.set_start_size_m(0.14);
            emitter.set_end_size_m(0.26);
            emitter.set_min_lifetime(0.55);
            emitter.set_max_lifetime(1.15);
            emitter.set_drag(1.6);
            emitter.set_turbulence(2.6);
            emitter.set_emissive_boost(0.15);
            niagara.emit_burst(8, &emitter);
        }
        InteractivePropKind3D::FoliageClump => {
            emitter.set_origin(origin.add(Vec3::new(0.0, 0.32, 0.0)));
            emitter.set_base_velocity(impact_dir.scale(3.0).add(Vec3::new(0.0, 2.7, 0.0)));
            emitter.set_velocity_spread(2.1);
            emitter.set_start_color(Color::rgba(98, 198, 92, 230));
            emitter.set_end_color(Color::rgba(58, 138, 56, 0));
            emitter.set_start_size_m(0.14);
            emitter.set_end_size_m(0.28);
            emitter.set_min_lifetime(0.45);
            emitter.set_max_lifetime(0.95);
            emitter.set_drag(1.7);
            emitter.set_turbulence(2.3);
            emitter.set_emissive_boost(0.08);
            niagara.emit_burst(6, &emitter);
        }
        InteractivePropKind3D::StreetLamp => {
            emitter.set_origin(origin.add(Vec3::new(0.0, 1.2, 0.0)));
            emitter.set_base_velocity(impact_dir.scale(4.2).add(Vec3::new(0.0, 3.8, 0.0)));
            emitter.set_velocity_spread(3.6);
            emitter.set_start_color(Color::rgba(255, 238, 145, 255));
            emitter.set_end_color(Color::rgba(255, 142, 48, 0));
            emitter.set_start_size_m(0.10);
            emitter.set_end_size_m(0.24);
            emitter.set_min_lifetime(0.25);
            emitter.set_max_lifetime(0.62);
            emitter.set_drag(1.2);
            emitter.set_turbulence(2.2);
            emitter.set_emissive_boost(1.4);
            niagara.emit_burst(10, &emitter);
        }
        InteractivePropKind3D::FireHydrant => {
            emitter.set_origin(origin.add(Vec3::new(0.0, 0.45, 0.0)));
            emitter.set_base_velocity(Vec3::new(0.0, 10.2, 0.0));
            emitter.set_velocity_spread(2.4);
            emitter.set_start_color(Color::rgba(232, 248, 255, 240));
            emitter.set_end_color(Color::rgba(130, 212, 248, 0));
            emitter.set_start_size_m(0.22);
            emitter.set_end_size_m(0.75);
            emitter.set_min_lifetime(0.55);
            emitter.set_max_lifetime(1.05);
            emitter.set_drag(0.9);
            emitter.set_turbulence(1.8);
            emitter.set_emissive_boost(0.35);
            niagara.emit_burst(12, &emitter);
        }
        InteractivePropKind3D::TrashBin
        | InteractivePropKind3D::Bollard
        | InteractivePropKind3D::ParkBench
        | InteractivePropKind3D::RoadSign => {
            emitter.set_origin(origin.add(Vec3::new(0.0, 0.55, 0.0)));
            emitter.set_base_velocity(impact_dir.scale(3.6).add(Vec3::new(0.0, 2.8, 0.0)));
            emitter.set_velocity_spread(2.4);
            emitter.set_start_color(Color::rgba(255, 212, 128, 235));
            emitter.set_end_color(Color::rgba(196, 178, 152, 0));
            emitter.set_start_size_m(0.11);
            emitter.set_end_size_m(0.32);
            emitter.set_min_lifetime(0.28);
            emitter.set_max_lifetime(0.65);
            emitter.set_drag(1.5);
            emitter.set_turbulence(1.8);
            emitter.set_emissive_boost(0.75);
            niagara.emit_burst(7, &emitter);
        }
    }
}

/// Steps rigid knockable street props (trash bins, fire hydrants, streetlamps, bollards, benches, signs) and crushable urban flora with zero heap allocations.
///
/// # Arguments
///
/// - `&mut CityEcosystemState3D` - Mutable city ecosystem state holding interactive props and tree anchors.
/// - `&mut [SceneObject3D]` - Mutable scene object slice.
/// - `&[MeshLodChain]` - Registered mesh library slice for local AABB updates.
/// - `&mut [PointLight3D]` - Mutable scene point lights dimmed when lamps are knocked over.
/// - `&mut NiagaraSystem3D` - Active 3D particle emitter for impact bursts, geysers, and falling leaves.
/// - `(&[(Vec3, Vec3, bool)], u64, f32)` - Active vehicle `(position, velocity, is_player)` slice, simulation tick, and delta seconds.
///
/// # Returns
///
/// - `(bool, f32, f32)` - `(any_prop_changed, player_speed_drag, player_shake_impulse)`.
fn step_interactive_props(
    eco_state: &mut CityEcosystemState3D,
    objs_slice: &mut [SceneObject3D],
    meshes_slice: &[MeshLodChain],
    point_lights: &mut [PointLight3D],
    niagara: &mut NiagaraSystem3D,
    step_ctx: (&[(Vec3, Vec3, bool)], u64, f32),
) -> (bool, f32, f32) {
    let (vehicles, sim_tick, delta_secs): (&[(Vec3, Vec3, bool)], u64, f32) = step_ctx;
    if eco_state.get_interactive_props().is_empty() || delta_secs <= 1.0e-6 {
        return (false, 1.0, 0.0);
    }
    let mut player_shake_impulse: f32 = 0.0;
    let mut player_speed_drag: f32 = 1.0;
    let mut any_prop_changed: bool = false;
    let vehicle_radius: f32 = 1.65;
    let mut veh_min_x: f32 = f32::INFINITY;
    let mut veh_max_x: f32 = f32::NEG_INFINITY;
    let mut veh_min_z: f32 = f32::INFINITY;
    let mut veh_max_z: f32 = f32::NEG_INFINITY;
    for &(veh_pos, _, _) in vehicles.iter() {
        veh_min_x = veh_min_x.min(veh_pos.get_x());
        veh_max_x = veh_max_x.max(veh_pos.get_x());
        veh_min_z = veh_min_z.min(veh_pos.get_z());
        veh_max_z = veh_max_z.max(veh_pos.get_z());
    }
    let broad_pad: f32 = vehicle_radius + 1.5;
    let broad_min_x: f32 = veh_min_x - broad_pad;
    let broad_max_x: f32 = veh_max_x + broad_pad;
    let broad_min_z: f32 = veh_min_z - broad_pad;
    let broad_max_z: f32 = veh_max_z + broad_pad;
    for prop in eco_state.get_mut_interactive_props().iter_mut() {
        let cur_cd: f32 = prop.get_burst_cooldown_secs();
        if cur_cd > 0.0 {
            prop.set_burst_cooldown_secs((cur_cd - delta_secs).max(0.0));
        }
        if prop.get_geyser_timer_secs() > 0.0 {
            let next_geyser: f32 = (prop.get_geyser_timer_secs() - delta_secs).max(0.0);
            prop.set_geyser_timer_secs(next_geyser);
            if (sim_tick & 1) == 0 {
                emit_interactive_prop_particles(
                    niagara,
                    prop.get_base_position(),
                    Vec3::new(0.0, 1.0, 0.0),
                    InteractivePropKind3D::FireHydrant,
                    true,
                );
                any_prop_changed = true;
            }
        }
        let prop_pos: Vec3 = prop.get_position();
        let in_veh_broad: bool = !vehicles.is_empty()
            && prop_pos.get_x() >= broad_min_x
            && prop_pos.get_x() <= broad_max_x
            && prop_pos.get_z() >= broad_min_z
            && prop_pos.get_z() <= broad_max_z;
        if !in_veh_broad && !prop.get_knocked() && prop.get_crush_amount() <= 0.0 {
            continue;
        }
        let trigger_radius: f32 = prop.get_hit_radius() + vehicle_radius;
        let trigger_radius_sq: f32 = trigger_radius * trigger_radius;
        let mut hit_by_vehicle: Option<(Vec3, Vec3, bool)> = None;
        if in_veh_broad {
            for &(veh_pos, veh_vel, is_player) in vehicles.iter() {
                let delta_east: f32 = prop_pos.get_x() - veh_pos.get_x();
                let delta_north: f32 = prop_pos.get_z() - veh_pos.get_z();
                let dist_sq: f32 = delta_east * delta_east + delta_north * delta_north;
                if dist_sq <= trigger_radius_sq {
                    let speed_sq: f32 =
                        veh_vel.get_x() * veh_vel.get_x() + veh_vel.get_z() * veh_vel.get_z();
                    if speed_sq > 0.20 || !prop.get_knocked() {
                        hit_by_vehicle = Some((veh_pos, veh_vel, is_player));
                        break;
                    }
                }
            }
        }
        if prop.is_crushable_flora() {
            let mut crush_now: f32 = prop.get_crush_amount();
            if let Some((veh_pos, veh_vel, _)) = hit_by_vehicle {
                let speed_horiz: f32 = veh_vel.get_x().hypot(veh_vel.get_z());
                let (dir_east, dir_north): (f32, f32) = if speed_horiz > 0.35 {
                    (veh_vel.get_x() / speed_horiz, veh_vel.get_z() / speed_horiz)
                } else {
                    let away_east: f32 = prop_pos.get_x() - veh_pos.get_x();
                    let away_north: f32 = prop_pos.get_z() - veh_pos.get_z();
                    let away_len: f32 = away_east.hypot(away_north).max(0.01);
                    (away_east / away_len, away_north / away_len)
                };
                prop.set_crush_dir_east(dir_east);
                prop.set_crush_dir_north(dir_north);
                if crush_now < 0.72 && prop.get_burst_cooldown_secs() <= 0.0 {
                    emit_interactive_prop_particles(
                        niagara,
                        prop_pos,
                        Vec3::new(dir_east, 0.25, dir_north),
                        prop.get_prop_kind(),
                        false,
                    );
                    prop.set_burst_cooldown_secs(0.65);
                }
                crush_now = (crush_now + delta_secs * 9.5).min(1.0);
                prop.set_crush_amount(crush_now);
            } else if crush_now > 0.0 {
                crush_now = (crush_now - delta_secs * 0.10).max(0.0);
                prop.set_crush_amount(crush_now);
            }
            if crush_now > 0.002 {
                let lean_yaw: f32 = (-prop.get_crush_dir_east()).atan2(-prop.get_crush_dir_north());
                let base_scale: Vec3 = prop.get_base_scale();
                let flattened_scale: Vec3 = Vec3::new(
                    base_scale.get_x() * (1.0 + 0.26 * crush_now),
                    base_scale.get_y() * (1.0 - 0.78 * crush_now).max(0.18),
                    base_scale.get_z() * (1.0 + 0.26 * crush_now),
                );
                let tilt_pitch: f32 = -1.18 * crush_now;
                let crushed_rot: Quat = Quat::from_euler_yxz(lean_yaw, tilt_pitch, 0.0);
                let crushed_tr: Transform3D =
                    Transform3D::from_trs(prop.get_base_position(), crushed_rot, flattened_scale);
                apply_dynamic_transform_in_place(
                    objs_slice,
                    meshes_slice,
                    prop.get_object_index(),
                    crushed_tr,
                );
                any_prop_changed = true;
            }
            continue;
        }
        if let Some((veh_pos, veh_vel, is_player)) = hit_by_vehicle {
            let speed_horiz: f32 = veh_vel.get_x().hypot(veh_vel.get_z()).max(3.5);
            let away_east: f32 = prop_pos.get_x() - veh_pos.get_x();
            let away_north: f32 = prop_pos.get_z() - veh_pos.get_z();
            let away_len: f32 = away_east.hypot(away_north).max(0.01);
            let push_dir: Vec3 = Vec3::new(away_east / away_len, 0.0, away_north / away_len);
            let vel_dir: Vec3 = Vec3::new(veh_vel.get_x(), 0.0, veh_vel.get_z()).normalize();
            let launch_dir: Vec3 = push_dir.scale(0.55).add(vel_dir.scale(0.85)).normalize();
            let (launch_scale, lift_mps, spin_scale, drag_ratio, shake_gain): (
                f32,
                f32,
                f32,
                f32,
                f32,
            ) = match prop.get_prop_kind() {
                InteractivePropKind3D::TrashBin => (1.28, 4.4, 1.35, 0.985, 0.10),
                InteractivePropKind3D::FireHydrant => (0.92, 3.4, 1.05, 0.965, 0.20),
                InteractivePropKind3D::StreetLamp => (0.78, 2.2, 0.85, 0.955, 0.24),
                InteractivePropKind3D::Bollard => (1.15, 3.8, 1.25, 0.975, 0.14),
                InteractivePropKind3D::ParkBench => (0.88, 2.8, 0.95, 0.965, 0.18),
                InteractivePropKind3D::RoadSign => (1.22, 4.1, 1.30, 0.980, 0.12),
                InteractivePropKind3D::Flowerbed | InteractivePropKind3D::FoliageClump => {
                    (1.0, 2.0, 1.0, 1.0, 0.0)
                }
            };
            let first_knock: bool = !prop.get_knocked();
            if first_knock || prop.get_burst_cooldown_secs() <= 0.0 {
                let launch_speed: f32 = (speed_horiz * launch_scale).clamp(5.0, 28.0);
                let launch_vel: Vec3 = launch_dir.scale(launch_speed).add(Vec3::new(
                    0.0,
                    lift_mps + speed_horiz * 0.14,
                    0.0,
                ));
                prop.set_velocity(launch_vel);
                let tumble_pitch_rate: f32 =
                    -launch_dir.get_z() * (3.6 + speed_horiz * 0.22) * spin_scale;
                let tumble_roll_rate: f32 =
                    launch_dir.get_x() * (3.6 + speed_horiz * 0.22) * spin_scale;
                let spin_yaw: f32 = if away_east >= 0.0 { 2.8 } else { -2.8 } * spin_scale;
                prop.set_angular_velocity(Vec3::new(tumble_pitch_rate, spin_yaw, tumble_roll_rate));
                prop.set_knocked(true);
                prop.set_settled(false);
                if first_knock {
                    emit_interactive_prop_particles(
                        niagara,
                        prop_pos,
                        launch_dir,
                        prop.get_prop_kind(),
                        false,
                    );
                    if prop.get_prop_kind() == InteractivePropKind3D::FireHydrant {
                        prop.set_geyser_timer_secs(10.0);
                    }
                    if let Some(light_idx) = prop.get_attached_light_index()
                        && let Some(light_mut) = point_lights.get_mut(light_idx)
                    {
                        light_mut.set_intensity(0.15);
                    }
                    if is_player {
                        player_shake_impulse = player_shake_impulse.max(shake_gain);
                        player_speed_drag = player_speed_drag.min(drag_ratio);
                    }
                }
                prop.set_burst_cooldown_secs(0.28);
            }
        }
        if prop.get_knocked() && !prop.get_settled() {
            let mut cur_vel: Vec3 = prop.get_velocity();
            let mut cur_pos: Vec3 = prop.get_position();
            let mut ang_vel: Vec3 = prop.get_angular_velocity();
            cur_vel.set_y(cur_vel.get_y() - 15.5 * delta_secs);
            cur_pos = cur_pos.add(cur_vel.scale(delta_secs));
            let floor_elev: f32 = city_terrain_height(cur_pos.get_x(), cur_pos.get_z())
                .max(RIVER_WATER_SURFACE_ELEV)
                + prop.get_rest_height_offset();
            if cur_pos.get_y() <= floor_elev {
                cur_pos.set_y(floor_elev);
                if cur_vel.get_y() < -1.4 {
                    cur_vel.set_y(-cur_vel.get_y() * 0.36);
                    cur_vel.set_x(cur_vel.get_x() * 0.72);
                    cur_vel.set_z(cur_vel.get_z() * 0.72);
                    ang_vel = ang_vel.scale(0.68);
                } else {
                    cur_vel.set_y(0.0);
                    let ground_damp: f32 = (-5.8 * delta_secs).exp();
                    cur_vel.set_x(cur_vel.get_x() * ground_damp);
                    cur_vel.set_z(cur_vel.get_z() * ground_damp);
                    ang_vel = ang_vel.scale((-6.5 * delta_secs).exp());
                }
            }
            let rot_step_pitch: Quat =
                Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), ang_vel.get_x() * delta_secs);
            let rot_step_yaw: Quat =
                Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), ang_vel.get_y() * delta_secs);
            let rot_step_roll: Quat =
                Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), ang_vel.get_z() * delta_secs);
            let next_rot: Quat = rot_step_yaw
                .mul_quat(rot_step_pitch)
                .mul_quat(rot_step_roll)
                .mul_quat(prop.get_rotation());
            prop.set_position(cur_pos);
            prop.set_velocity(cur_vel);
            prop.set_angular_velocity(ang_vel);
            prop.set_rotation(next_rot);
            let lin_speed_sq: f32 = cur_vel.length_sq();
            let ang_speed_sq: f32 = ang_vel.length_sq();
            if cur_pos.get_y() <= floor_elev + 0.02 && lin_speed_sq < 0.04 && ang_speed_sq < 0.06 {
                prop.set_velocity(Vec3::zero());
                prop.set_angular_velocity(Vec3::zero());
                prop.set_settled(true);
            }
            let prop_tr: Transform3D =
                Transform3D::from_trs(cur_pos, next_rot, prop.get_base_scale());
            apply_dynamic_transform_in_place(
                objs_slice,
                meshes_slice,
                prop.get_object_index(),
                prop_tr,
            );
            if let Some(attached_idx) = prop.get_attached_obj_index() {
                let attached_pos: Vec3 =
                    cur_pos.add(next_rot.rotate_vec3(prop.get_attached_local_offset()));
                let attached_tr: Transform3D =
                    Transform3D::from_trs(attached_pos, next_rot, prop.get_attached_base_scale());
                apply_dynamic_transform_in_place(
                    objs_slice,
                    meshes_slice,
                    attached_idx,
                    attached_tr,
                );
            }
            any_prop_changed = true;
        }
    }
    if (sim_tick & 3) == 0
        && let Some(&(player_pos, player_vel, _)) = vehicles.first()
        && player_vel.length_sq() > 4.0
        && niagara.get_active_count() < 248
    {
        for &(tree_pos, is_cherry) in eco_state.get_tree_canopy_anchors().iter() {
            let delta_east: f32 = tree_pos.get_x() - player_pos.get_x();
            let delta_north: f32 = tree_pos.get_z() - player_pos.get_z();
            let dist_sq: f32 = delta_east * delta_east + delta_north * delta_north;
            if dist_sq < 11.5 {
                let mut leaf_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
                leaf_cfg.set_origin(tree_pos.add(Vec3::new(0.0, 4.4, 0.0)));
                leaf_cfg.set_base_velocity(Vec3::new(
                    player_vel.get_x() * 0.18,
                    -0.8,
                    player_vel.get_z() * 0.18,
                ));
                leaf_cfg.set_velocity_spread(2.4);
                if is_cherry {
                    leaf_cfg.set_start_color(Color::rgba(255, 178, 208, 235));
                    leaf_cfg.set_end_color(Color::rgba(255, 212, 228, 0));
                } else {
                    leaf_cfg.set_start_color(Color::rgba(92, 188, 86, 230));
                    leaf_cfg.set_end_color(Color::rgba(52, 124, 48, 0));
                }
                leaf_cfg.set_start_size_m(0.16);
                leaf_cfg.set_end_size_m(0.24);
                leaf_cfg.set_min_lifetime(0.85);
                leaf_cfg.set_max_lifetime(1.65);
                leaf_cfg.set_drag(2.2);
                leaf_cfg.set_turbulence(2.8);
                leaf_cfg.set_emissive_boost(0.10);
                niagara.emit_burst(5, &leaf_cfg);
                any_prop_changed = true;
                break;
            }
        }
    }
    (any_prop_changed, player_speed_drag, player_shake_impulse)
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
    let is_wet_weather: bool = world.is_wet_asphalt();
    let player_idx_opt: Option<usize> = world.vehicle_index();
    let sim_tick: u64 = world.get_sim_tick();
    let mut vehicles_buf: [(Vec3, Vec3, bool); 16] = [(Vec3::zero(), Vec3::zero(), false); 16];
    let mut vehicles_len: usize = 0;
    if let Some(player_idx) = player_idx_opt
        && let Some(player_obj) = world.get_objects().get(player_idx)
    {
        vehicles_buf[vehicles_len] = (
            player_obj.get_transform().get_position(),
            world.player_velocity(),
            true,
        );
        vehicles_len += 1;
    }
    let traffic_count: usize = world.traffic_vehicle_count();
    for slot_idx in 0..traffic_count {
        if vehicles_len >= vehicles_buf.len() {
            break;
        }
        if let Some((npc_pos, npc_vel)) = world.traffic_vehicle_kinematics(slot_idx) {
            vehicles_buf[vehicles_len] = (npc_pos, npc_vel, false);
            vehicles_len += 1;
        }
    }
    let mut any_visual_updated: bool = false;
    let (prop_changed, player_speed_drag, player_shake_impulse): (bool, f32, f32) = {
        let World3D {
            city_ecosystem,
            objects,
            mesh_library,
            point_lights,
            niagara,
            ..
        } = world;
        let objs_slice: &mut [SceneObject3D] = objects.as_mut_slice();
        let meshes_slice: &[MeshLodChain] = mesh_library.as_slice();
        for unit in city_ecosystem.get_mut_traffic_signals().iter_mut() {
            let next_phase: TrafficLightPhase3D =
                TrafficLightPhase3D::from_cycle_time(time_secs, unit.get_phase_offset_secs());
            if next_phase != unit.get_active_phase() {
                apply_traffic_signal_phase(objs_slice, unit, next_phase);
                any_visual_updated = true;
            }
        }
        let orbit_x: f32 = -78.0 + (time_secs * 0.14).sin() * 34.0;
        let orbit_y: f32 = 31.5 + (time_secs * 0.27).sin() * 6.5;
        let orbit_z: f32 = (time_secs * 0.09).cos() * 112.0;
        city_ecosystem
            .get_mut_bird_flock()
            .set_goal(Some(Vec3::new(orbit_x, orbit_y, orbit_z)));
        if dt > 1.0e-5 {
            city_ecosystem.get_mut_bird_flock().step(dt);
        }
        for agent in city_ecosystem
            .get_mut_bird_flock()
            .get_mut_agents()
            .iter_mut()
        {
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
        for cloud in city_ecosystem.get_mut_clouds().iter_mut() {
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
            apply_dynamic_transform_in_place(
                objs_slice,
                meshes_slice,
                cloud.get_object_index(),
                tr,
            );
            any_visual_updated = true;
        }
        let agents_slice: &[BoidsAgent3D] = city_ecosystem.get_bird_flock().get_agents().as_slice();
        for bird in city_ecosystem.get_birds().iter() {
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
        for sway in city_ecosystem.get_wind_sway_props().iter() {
            let wind_ang: f32 =
                (time_secs * 1.9 + sway.get_sway_phase()).sin() * sway.get_sway_amplitude();
            let rot: Quat =
                Quat::from_euler_yxz(sway.get_base_yaw_rad(), wind_ang * 0.65, wind_ang);
            let tr: Transform3D =
                Transform3D::from_trs(sway.get_base_position(), rot, sway.get_base_scale());
            apply_dynamic_transform_in_place(objs_slice, meshes_slice, sway.get_object_index(), tr);
            any_visual_updated = true;
        }
        let base_glint: f32 = if is_wet_weather { 0.035 } else { 0.05 };
        let glint_wave: f32 = base_glint + 0.045 * (time_secs * 1.65).sin();
        for (idx, &river_idx) in city_ecosystem.get_river_water_objects().iter().enumerate() {
            if let Some(obj) = objs_slice.get_mut(river_idx) {
                let phase_glint: f32 = (glint_wave
                    + 0.025 * ((time_secs * 1.2 + (idx as f32) * 0.7).cos()))
                .clamp(0.03, 0.14);
                let mut mat: PbrMaterial = obj.get_material();
                mat.set_roughness(phase_glint);
                obj.set_material(mat);
            }
        }
        step_interactive_props(
            city_ecosystem,
            objs_slice,
            meshes_slice,
            point_lights.as_mut_slice(),
            niagara,
            (&vehicles_buf[..vehicles_len], sim_tick, dt),
        )
    };
    if prop_changed {
        any_visual_updated = true;
    }
    if player_shake_impulse > 0.0 || player_speed_drag < 1.0 {
        world.apply_player_prop_impact_feedback(player_speed_drag, player_shake_impulse);
    }
    if any_visual_updated {
        world.bump_world_revision();
    }
}
