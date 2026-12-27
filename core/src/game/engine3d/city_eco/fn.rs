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
pub(crate) fn river_center_x(world_z: f32) -> f32 {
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
pub(crate) fn river_channel_distance(world_east: f32, world_north: f32) -> f32 {
    let main_z: f32 = world_north.clamp(RIVER_JUNCTION_NORTH_Z, RIVER_JUNCTION_SOUTH_Z);
    let main_cx: f32 = river_center_x(main_z);
    let dist_main: f32 = (world_east - main_cx).hypot(world_north - main_z);
    let est_n_x: f32 = world_east.clamp(RIVER_JUNCTION_NORTH_X, 162.0);
    let est_n_z: f32 = -RIVER_ESTUARY_ABS_Z + 4.5 * (est_n_x * 0.032).sin();
    let flare_n_t: f32 = ((est_n_x - 130.0) / 30.0).clamp(0.0, 1.0);
    let flare_n: f32 = flare_n_t * flare_n_t * (3.0 - 2.0 * flare_n_t) * 7.2;
    let dist_estuary_north: f32 =
        ((world_east - est_n_x).hypot(world_north - est_n_z) - flare_n).max(0.0);
    let est_s_x: f32 = world_east.clamp(RIVER_JUNCTION_SOUTH_X, 162.0);
    let est_s_z: f32 = RIVER_ESTUARY_ABS_Z + 4.5 * (est_s_x * 0.032).sin();
    let flare_s_t: f32 = ((est_s_x - 130.0) / 30.0).clamp(0.0, 1.0);
    let flare_s: f32 = flare_s_t * flare_s_t * (3.0 - 2.0 * flare_s_t) * 7.2;
    let dist_estuary_south: f32 =
        ((world_east - est_s_x).hypot(world_north - est_s_z) - flare_s).max(0.0);
    let dist_est: f32 = dist_estuary_north.min(dist_estuary_south);
    let fillet_k: f32 = RIVER_BEND_FILLET_RADIUS_M;
    let h_fillet: f32 = (0.5 + 0.5 * (dist_est - dist_main) / fillet_k).clamp(0.0, 1.0);
    let blended: f32 =
        dist_est + (dist_main - dist_est) * h_fillet - fillet_k * h_fillet * (1.0 - h_fillet);
    blended.max(0.0)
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
pub(crate) fn is_on_river_bridge_deck(world_east: f32, world_north: f32) -> bool {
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
pub(crate) fn river_bed_height(world_east: f32, world_north: f32) -> f32 {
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
    let mouth_floor: f32 = RIVER_WATER_SURFACE_ELEV - 0.14;
    if world_east > 142.0 && river_elev < mouth_floor {
        let delta_ratio: f32 = ((world_east - 142.0) / 18.0).clamp(0.0, 1.0);
        let delta_smooth: f32 = delta_ratio * delta_ratio * (3.0 - 2.0 * delta_ratio);
        river_elev += (mouth_floor - river_elev) * delta_smooth;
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
pub(crate) fn sample_water_surface_at(
    world_east: f32,
    world_north: f32,
    current_elev: f32,
    time_secs: f32,
) -> Option<(f32, f32, f32)> {
    if current_elev > -0.22 && is_on_river_bridge_deck(world_east, world_north) {
        return None;
    }
    let (spine_dist, _): (f32, f32) = World3D::loop_lateral_offset(world_east, world_north);
    let in_ocean_bay: bool = (world_east >= CITY_EAST_OCEAN_MIN_X - 0.35 && spine_dist > 78.2)
        || (world_north.abs() > 320.0 && world_east > -12.0);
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

/// Evaluates the smooth drivable surrounding mountain elevation in meters at `(world_east, world_north)` (`0.0m` across the flat city, loop, river, and eastern bay; climbing gently at `<= 21 deg` up to `45..64m` across the Western Sierra range and North/South coastal headlands).
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Mountain elevation in meters (`>= 0.0`).
#[must_use]
pub(crate) fn mountain_terrain_height(world_east: f32, world_north: f32) -> f32 {
    if world_east >= 136.0 || (world_east >= -148.0 && world_north.abs() <= 304.0) {
        return 0.0;
    }
    let west_t: f32 = ((-148.0 - world_east) / 235.0).clamp(0.0, 1.0);
    let west_env: f32 = west_t * west_t * (3.0 - 2.0 * west_t);
    let ns_t: f32 = ((world_north.abs() - 304.0) / 160.0).clamp(0.0, 1.0);
    let bay_taper_t: f32 = ((-16.0 - world_east) / 64.0).clamp(0.0, 1.0);
    let bay_taper: f32 = bay_taper_t * bay_taper_t * (3.0 - 2.0 * bay_taper_t);
    let ns_env: f32 = ns_t * ns_t * (3.0 - 2.0 * ns_t) * bay_taper;
    let range_env: f32 = west_env.max(ns_env);
    if range_env <= 1.0e-5 {
        return 0.0;
    }
    let warp_x: f32 = world_east + 22.0 * (world_north * 0.011).sin();
    let warp_z: f32 = world_north + 20.0 * (world_east * 0.012).cos();
    let ridge_a: f32 = 0.5 + 0.5 * (warp_z * 0.018 + 0.6).cos();
    let ridge_b: f32 = 0.5 + 0.5 * (warp_x * 0.015 - warp_z * 0.014 + 1.1).sin();
    let ridge_c: f32 = 0.5 + 0.5 * (warp_x * 0.028 + warp_z * 0.024 - 0.8).cos();
    let base_sierra: f32 = 31.0 + 10.0 * ridge_a + 6.0 * ridge_b + 2.5 * ridge_c;
    let west_h: f32 = west_env * base_sierra;
    let ns_h: f32 = ns_env * (28.5 + 9.5 * ridge_b + 5.5 * ridge_a + 2.0 * ridge_c);
    let mut elev: f32 = west_h.max(ns_h);
    let peak_d2_a: f32 = (world_east + 335.0).powi(2) + (world_north - 18.0).powi(2);
    let peak_d2_b: f32 = (world_east + 320.0).powi(2) + (world_north + 175.0).powi(2);
    let peak_d2_c: f32 = (world_east + 325.0).powi(2) + (world_north - 195.0).powi(2);
    let summit_boost: f32 = 11.0 * (-peak_d2_a / (104.0 * 104.0)).exp()
        + 9.0 * (-peak_d2_b / (100.0 * 100.0)).exp()
        + 9.0 * (-peak_d2_c / (100.0 * 100.0)).exp();
    elev += summit_boost * west_env;
    elev
}

/// Evaluates the exact rendered `city_ground` triangle-mesh elevation in meters at `(world_east, world_north)` so vehicles, props, and cameras never sink below or float above sloped terrain chords.
///
/// # Arguments
///
/// - `f32` - World-space X coordinate in meters.
/// - `f32` - World-space Z coordinate in meters.
///
/// # Returns
///
/// - `f32` - Exact piecewise-linear terrain mesh surface elevation in meters.
#[must_use]
pub(crate) fn city_ground_mesh_surface_height(world_east: f32, world_north: f32) -> f32 {
    CITY_GROUND_SURFACE_GRID
        .get_or_init(CityGroundSurfaceGrid3D::build_default)
        .sample_surface_height(world_east, world_north)
}

/// Evaluates the top drivable city surface elevation in meters at `(world_east, world_north)` (`0.0m` on flat ground and road bridges, down to `-2.20m` in the carved river channel, and climbing smoothly up to `64m` across surrounding drivable mountains), matching the rendered terrain triangles bit-for-bit.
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
pub(crate) fn city_terrain_height(world_east: f32, world_north: f32) -> f32 {
    if is_on_river_bridge_deck(world_east, world_north) {
        return 0.0;
    }
    city_ground_mesh_surface_height(world_east, world_north)
}

/// Evaluates the context-aware vehicle support height in meters so cars cross road bridges at `y = 0.0`, wade cleanly beneath bridges along the carved riverbed, and climb smoothly up the surrounding mountain slopes without clipping beneath rendered terrain triangles.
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
pub(crate) fn city_vehicle_ground_height(
    world_east: f32,
    world_north: f32,
    current_elev: f32,
) -> f32 {
    if current_elev > -0.65 && is_on_river_bridge_deck(world_east, world_north) {
        return 0.0;
    }
    city_ground_mesh_surface_height(world_east, world_north)
}

/// Builds a piecewise-sampled monotonic 1D axis from `(range_min, range_max)` with pinned exact seam breakpoints so flat city regions never share triangles with rising mountain slopes.
///
/// # Arguments
///
/// - `(f32, f32)` - Inclusive `(min_coord, max_coord)` bounds.
/// - `&[(f32, f32)]` - Ordered `(segment_end, max_step)` bands covering `[min_coord, max_coord]`.
///
/// # Returns
///
/// - `Vec<f32>` - Strictly increasing grid coordinates including every pinned seam.
#[must_use]
fn build_pinned_axis_samples(bounds: (f32, f32), bands: &[(f32, f32)]) -> Vec<f32> {
    let mut samples: Vec<f32> = Vec::with_capacity(140);
    let mut cur: f32 = bounds.0;
    samples.push(cur);
    for &(band_end, max_step) in bands.iter() {
        let seg_end: f32 = band_end.min(bounds.1);
        if seg_end <= cur + 0.05 {
            continue;
        }
        let span: f32 = seg_end - cur;
        let steps: usize = ((span / max_step.max(0.5)).ceil() as usize).max(1);
        let step_len: f32 = span / (steps as f32);
        for step_idx in 1..steps {
            samples.push(cur + step_len * (step_idx as f32));
        }
        samples.push(seg_end);
        cur = seg_end;
    }
    if cur < bounds.1 - 0.05 {
        samples.push(bounds.1);
    }
    samples
}

/// Computes the deterministic pinned `(east_samples, north_samples)` grid axes shared by `build_carved_city_ground_mesh` and `CityGroundSurfaceGrid3D`.
///
/// # Arguments
///
/// - `(f32, f32)` - World-space `(east_min, east_max)` bounds.
/// - `(f32, f32)` - World-space `(north_min, north_max)` bounds.
///
/// # Returns
///
/// - `(Vec<f32>, Vec<f32>)` - Sorted `(east_samples, north_samples)` vertex axes with pinned flat-to-mountain seams at `x = -148`, `x = 136`, and `|z| = 304`.
#[must_use]
pub(crate) fn city_ground_grid_axes(
    east_bounds: (f32, f32),
    north_bounds: (f32, f32),
) -> (Vec<f32>, Vec<f32>) {
    let east_bands: [(f32, f32); 6] = [
        (-148.0, 16.0),
        (-112.0, 12.0),
        (-72.0, 2.8),
        (136.0, 30.0),
        (160.0, 6.0),
        (east_bounds.1, 55.0),
    ];
    let north_bands: [(f32, f32); 5] = [
        (-304.0, 16.0),
        (-248.0, 4.5),
        (248.0, 13.0),
        (304.0, 4.5),
        (north_bounds.1, 16.0),
    ];
    (
        build_pinned_axis_samples(east_bounds, &east_bands),
        build_pinned_axis_samples(north_bounds, &north_bands),
    )
}

/// Builds the adaptive river-carved open-world city terrain mesh with fine sampling across the winding north-south river channel, estuaries, and drivable mountain slopes, pinned exact flat-to-mountain seams, and smooth terrain normals.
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
/// - `Mesh3D` - Carved 3D city ground terrain mesh with real riverbed depth and zero-seam mountain slopes.
#[must_use]
pub(crate) fn build_carved_city_ground_mesh(
    name: &str,
    east_bounds: (f32, f32),
    north_bounds: (f32, f32),
    center_xz: (f32, f32),
    material: PbrMaterial,
) -> Mesh3D {
    let (east_samples, north_samples): (Vec<f32>, Vec<f32>) =
        city_ground_grid_axes(east_bounds, north_bounds);
    let col_count: usize = east_samples.len();
    let row_count: usize = north_samples.len();
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(col_count * row_count);
    let eps: f32 = 0.65;
    for &world_north in north_samples.iter() {
        for &world_east in east_samples.iter() {
            let world_elev: f32 = river_bed_height(world_east, world_north)
                + mountain_terrain_height(world_east, world_north);
            let nrm: Vec3 = if world_elev.abs() > 1.0e-4 {
                let h_ep: f32 = river_bed_height(world_east + eps, world_north)
                    + mountain_terrain_height(world_east + eps, world_north);
                let h_em: f32 = river_bed_height(world_east - eps, world_north)
                    + mountain_terrain_height(world_east - eps, world_north);
                let h_np: f32 = river_bed_height(world_east, world_north + eps)
                    + mountain_terrain_height(world_east, world_north + eps);
                let h_nm: f32 = river_bed_height(world_east, world_north - eps)
                    + mountain_terrain_height(world_east, world_north - eps);
                let slope_east: f32 = (h_ep - h_em) / (2.0 * eps);
                let slope_north: f32 = (h_np - h_nm) / (2.0 * eps);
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
pub(crate) fn river_signed_distance(world_x: f32, world_z: f32) -> f32 {
    river_channel_distance(world_x, world_z) - RIVER_WATER_HALF_WIDTH_M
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
    let pole_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x3A3D42), 0.36);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x26282C), 0.42),
        PbrMaterial::dielectric(Color::hex(0x1C1E22), 0.48),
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
        PbrMaterial::neon(Color::hex(0x1D9458), 3.4),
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
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x8A8D90), 0.38);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x7D7B76), 0.78)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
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
            Vec3::new(panel_cx - 3.9, 0.02, 0.18),
            Vec3::new(panel_cx + 3.9, 1.72, 0.33),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.82, 1.62, 0.32),
            Vec3::new(panel_cx + 3.82, 1.68, 0.37),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.82, 0.06, 0.32),
            Vec3::new(panel_cx + 3.82, 0.12, 0.37),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.60, 1.12, 0.32),
            Vec3::new(panel_cx - 2.35, 1.54, 0.38),
            3,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 2.05, 1.30, 0.32),
            Vec3::new(panel_cx + 3.45, 1.50, 0.38),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 2.05, 0.80, 0.32),
            Vec3::new(panel_cx + 2.15, 1.00, 0.38),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 0.55, 0.22, 0.32),
            Vec3::new(panel_cx + 0.55, 0.52, 0.38),
            3,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.9, 0.02, -0.33),
            Vec3::new(panel_cx + 3.9, 1.72, -0.18),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.82, 1.62, -0.37),
            Vec3::new(panel_cx + 3.82, 1.68, -0.32),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.82, 0.06, -0.37),
            Vec3::new(panel_cx + 3.82, 0.12, -0.32),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(panel_cx - 3.4, 1.04, -0.38),
            Vec3::new(panel_cx + 2.2, 1.26, -0.32),
            2,
        );
    }
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x1E2228), 0.36);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::pbr(Color::hex(0x074A2C), 0.10, 0.34, 0.22)
            .set_emissive(Vec3::new(0.012, 0.095, 0.055)),
        PbrMaterial::neon(Color::hex(0xF2F6FA), 1.75),
        PbrMaterial::neon(Color::hex(0xF5B856), 1.65),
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
    let pole_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x8A8D90), 0.38);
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
                PbrMaterial::pbr(Color::hex(0xC41E1E), 0.08, 0.40, 0.18),
                PbrMaterial::neon(Color::hex(0xD6D4CE), 0.20),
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
                PbrMaterial::pbr(Color::hex(0xD89814), 0.08, 0.38, 0.20),
                PbrMaterial::dielectric(Color::hex(0x1D1F22), 0.58),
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
                PbrMaterial::pbr(Color::hex(0xD4D2CC), 0.06, 0.38, 0.16),
                PbrMaterial::dielectric(Color::hex(0x1E2024), 0.54),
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
                PbrMaterial::pbr(Color::hex(0x166A40), 0.08, 0.40, 0.18),
                PbrMaterial::pbr(Color::hex(0x185A94), 0.08, 0.40, 0.18),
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
        ((dir_east * 4.8 + dir_north * 4.4 + seed).sin() * (dir_elev * 4.2 - seed).cos()) * 0.24;
    let crown_puff: f32 = if dir_elev > 0.0 { dir_elev * 0.08 } else { 0.0 };
    let radius_mult: f32 = (1.0 + (disp + leaf_jag) * crinkle + crown_puff).clamp(0.66, 1.42);
    let shaped_elev: f32 = if dir_elev < -0.25 {
        -0.25 + (dir_elev + 0.25) * 0.65
    } else {
        dir_elev
    };
    Vec3::new(
        center.get_x() + dir_east * radii.get_x() * radius_mult,
        center.get_y() + shaped_elev * radii.get_y() * radius_mult,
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
    let tuft_count: usize = 8;
    let leaf_seed: f32 = shape.0;
    for tuft_idx in 0..tuft_count {
        let azimuth: f32 = (tuft_idx as f32) * (TAU / (tuft_count as f32)) + (leaf_seed * 0.61);
        let elev_angle: f32 = 0.05 + ((tuft_idx % 3) as f32) * 0.28;
        let (sin_az, cos_az): (f32, f32) = azimuth.sin_cos();
        let (sin_el, cos_el): (f32, f32) = elev_angle.sin_cos();
        let radial_dir: Vec3 = Vec3::new(cos_az * cos_el, sin_el, sin_az * cos_el).normalize();
        let anchor_pt: Vec3 = center.add(Vec3::new(
            radial_dir.get_x() * clamped_radii.get_x() * 0.80,
            radial_dir.get_y() * clamped_radii.get_y() * 0.80,
            radial_dir.get_z() * clamped_radii.get_z() * 0.80,
        ));
        let tangent_dir: Vec3 = Vec3::new(-sin_az, 0.18, cos_az).normalize();
        let tuft_len: f32 = clamped_radii.get_x().max(clamped_radii.get_z()) * 0.30;
        let tuft_half_w: f32 = tuft_len * 0.62;
        let tip_pt: Vec3 =
            anchor_pt
                .add(radial_dir.scale(tuft_len))
                .add(Vec3::new(0.0, tuft_len * 0.08, 0.0));
        let mid_pt: Vec3 = anchor_pt.add(radial_dir.scale(tuft_len * 0.52));
        let side_left: Vec3 = mid_pt.add(tangent_dir.scale(tuft_half_w));
        let side_right: Vec3 = mid_pt.sub(tangent_dir.scale(tuft_half_w));
        let leaf_norm: Vec3 = radial_dir.add(Vec3::new(0.0, 0.55, 0.0)).normalize();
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

/// Evaluates one fractured plane-cleaved angular granite rock surface vertex for unit direction `unit_dir`.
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
/// - `Vec3` - Grounded 3D angular granite rock surface position.
#[must_use]
fn sample_eco_rock_point(center: Vec3, radii: Vec3, seed: f32, unit_dir: Vec3) -> Vec3 {
    let dir_east: f32 = unit_dir.get_x();
    let dir_elev: f32 = unit_dir.get_y();
    let dir_north: f32 = unit_dir.get_z();
    let planes: [(Vec3, f32); 6] = [
        (Vec3::new(0.84, 0.42, 0.34).normalize(), 0.86),
        (Vec3::new(-0.78, 0.48, 0.40).normalize(), 0.84),
        (Vec3::new(0.28, 0.54, -0.79).normalize(), 0.85),
        (Vec3::new(-0.36, 0.32, -0.88).normalize(), 0.88),
        (Vec3::new(0.62, -0.25, -0.74).normalize(), 0.90),
        (Vec3::new(-0.22, 0.94, 0.26).normalize(), 0.82),
    ];
    let mut plane_rad: f32 = 1.24;
    let rot_s: f32 = seed.sin();
    let rot_c: f32 = seed.cos();
    let r_dir: Vec3 = Vec3::new(
        dir_east * rot_c - dir_north * rot_s,
        dir_elev,
        dir_east * rot_s + dir_north * rot_c,
    );
    for &(plane_n, plane_d) in planes.iter() {
        let proj: f32 = r_dir.dot(plane_n);
        if proj > 0.25 {
            plane_rad = plane_rad.min(plane_d / proj);
        }
    }
    let ridge_steps: f32 = ((dir_elev * 4.5 + dir_east * 1.9 + seed).sin()).abs() * 0.11;
    let crag_noise: f32 = eco_organic_billow_3d(
        Vec3::new(dir_east * 2.2, dir_elev * 1.9, dir_north * 2.2),
        seed,
    );
    let radius_fac: f32 = (plane_rad.min(1.18) + crag_noise * 0.18 - ridge_steps).clamp(0.56, 1.26);
    let flat_elev: f32 = if dir_elev < -0.30 {
        -0.30 + (dir_elev + 0.30) * 0.20
    } else {
        dir_elev
    };
    let pos_east: f32 = center.get_x() + dir_east * radii.get_x() * radius_fac;
    let pos_elev: f32 = (center.get_y() + flat_elev * radii.get_y() * radius_fac).max(0.0);
    let pos_north: f32 = center.get_z() + dir_north * radii.get_z() * radius_fac;
    Vec3::new(pos_east, pos_elev, pos_north)
}

/// Appends a sharp-faceted angular granite rock mass with flat grounded base, fractured plane cleavage, and crisp chiseled flat-face normals.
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
    let lon_segs: usize = 10;
    let lat_rings: usize = 6;
    let clamped_radii: Vec3 = Vec3::new(
        radii.get_x().max(0.15),
        radii.get_y().max(0.12),
        radii.get_z().max(0.15),
    );
    let mut ring_pts: Vec<Vec3> = Vec::with_capacity(2 + (lat_rings - 1) * lon_segs);
    ring_pts.push(sample_eco_rock_point(
        center,
        clamped_radii,
        seed,
        Vec3::new(0.0, 1.0, 0.0),
    ));
    for ring in 1..lat_rings {
        let phi: f32 = PI * (ring as f32) / (lat_rings as f32);
        let (sin_phi, cos_phi): (f32, f32) = phi.sin_cos();
        let twist: f32 = ((ring as f32) * 0.42) + seed * 0.3;
        for seg in 0..lon_segs {
            let theta: f32 = TAU * (seg as f32) / (lon_segs as f32) + twist;
            let (sin_theta, cos_theta): (f32, f32) = theta.sin_cos();
            let unit_dir: Vec3 = Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta);
            ring_pts.push(sample_eco_rock_point(center, clamped_radii, seed, unit_dir));
        }
    }
    ring_pts.push(sample_eco_rock_point(
        center,
        clamped_radii,
        seed,
        Vec3::new(0.0, -1.0, 0.0),
    ));
    let bot_idx: usize = ring_pts.len() - 1;
    /// Appends one flat-shaded faceted rock triangle with material slot `slot`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
    /// - `&mut Vec<[u32; 3]>` - Destination triangle index buffer.
    /// - `&mut Vec<u16>` - Destination material slot buffer.
    /// - `(Vec3, Vec3, Vec3)` - Triangle vertices `(p0, p1, p2)`.
    /// - `u16` - Assigned rock material slot.
    fn push_rock_tri(
        verts_out: &mut Vec<Vertex3D>,
        tris_out: &mut Vec<[u32; 3]>,
        mats_out: &mut Vec<u16>,
        pts: (Vec3, Vec3, Vec3),
        slot: u16,
    ) {
        let (p0, p1, p2): (Vec3, Vec3, Vec3) = pts;
        let raw_n: Vec3 = p1.sub(p0).cross(p2.sub(p0));
        let n_len: f32 = raw_n.length();
        if n_len < 1.0e-6 {
            return;
        }
        let nrm: Vec3 = raw_n.scale(1.0 / n_len);
        let base_v: u32 = verts_out.len() as u32;
        verts_out.push(Vertex3D::new(p0, nrm));
        verts_out.push(Vertex3D::new(p1, nrm));
        verts_out.push(Vertex3D::new(p2, nrm));
        tris_out.push([base_v, base_v + 1, base_v + 2]);
        mats_out.push(slot);
    }
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        push_rock_tri(
            verts,
            tris,
            tri_mats,
            (ring_pts[0], ring_pts[1 + next], ring_pts[1 + seg]),
            mat_slot,
        );
    }
    for ring in 0..lat_rings.saturating_sub(2) {
        let row_curr: usize = 1 + ring * lon_segs;
        let row_next: usize = 1 + (ring + 1) * lon_segs;
        for seg in 0..lon_segs {
            let next: usize = (seg + 1) % lon_segs;
            let p_bl: Vec3 = ring_pts[row_curr + seg];
            let p_br: Vec3 = ring_pts[row_curr + next];
            let p_tl: Vec3 = ring_pts[row_next + seg];
            let p_tr: Vec3 = ring_pts[row_next + next];
            push_rock_tri(verts, tris, tri_mats, (p_bl, p_br, p_tr), mat_slot);
            push_rock_tri(verts, tris, tri_mats, (p_bl, p_tr, p_tl), mat_slot);
        }
    }
    let last_ring: usize = 1 + (lat_rings.saturating_sub(2)) * lon_segs;
    for seg in 0..lon_segs {
        let next: usize = (seg + 1) % lon_segs;
        push_rock_tri(
            verts,
            tris,
            tri_mats,
            (
                ring_pts[bot_idx],
                ring_pts[last_ring + seg],
                ring_pts[last_ring + next],
            ),
            mat_slot,
        );
    }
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
    let body_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x5A5D61), 0.38);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x2D3035), 0.44),
        PbrMaterial::pbr(Color::hex(0x2A5D84), 0.12, 0.40, 0.20),
        PbrMaterial::dielectric(Color::hex(0x6D4A30), 0.76),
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
    let cedar_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x8A542A), 0.74);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::metallic(Color::hex(0x292B2E), 0.42),
        PbrMaterial::metallic(Color::hex(0xA8ACB0), 0.30),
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
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x6E7175), 0.34);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::neon(Color::hex(0xC88F22), 0.45)];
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
    let red_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xC6201E), 0.14, 0.38, 0.24);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::metallic(Color::hex(0xB2B5B8), 0.30)];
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
    let frame_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x34373C), 0.34);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::glass(Color::hex(0x495E6B), 0.08),
        PbrMaterial::neon(Color::hex(0xE6DEC8), 0.45),
        PbrMaterial::dielectric(Color::hex(0x8A542A), 0.74),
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
    let iron_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x25272B), 0.38);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::neon(Color::hex(0xFFE0A6), 1.8)];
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
            Vec3::new(pier_east - 0.80, 1.34, -0.50),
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
    let mut stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x8C8880), 0.78);
    let _: &mut PbrMaterial = stone_mat.set_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0xA6A299), 0.66)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x3D4045), 0.34),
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
    let mut stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x918B82), 0.76);
    let _: &mut PbrMaterial = stone_mat.set_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x6C4428), 0.76)];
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
    let mut stone_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x726E66), 0.80);
    let _: &mut PbrMaterial = stone_mat.set_surface_detail(SurfaceDetailMode::StoneCobble);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x8A867E), 0.74)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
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
        Vec3::new(11.6, 0.028, 4.45),
        0,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-11.4, -0.46, -4.62),
        Vec3::new(11.4, -0.28, 4.62),
        1,
    );
    for &pier_east in [-9.6_f32, 9.6_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(pier_east - 1.35, -2.45, -4.70),
            Vec3::new(pier_east + 1.35, -0.36, 4.70),
            1,
        );
    }
    let mut road_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x424D5C), 0.08, 0.24, 0.62);
    let _: &mut PbrMaterial = road_mat.set_surface_detail(SurfaceDetailMode::RoadSurface);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x8C8880), 0.78)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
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
/// - `(usize, usize)` - Longitudinal and cross-channel subdivision counts `(segs, cross_segs)`.
///
/// # Returns
///
/// - `Mesh3D` - Contoured translucent river water surface mesh at local `y = 0.0`.
#[must_use]
fn build_river_water_strip_mesh(
    name: &str,
    north_start: f32,
    north_end: f32,
    subdivs: (usize, usize),
) -> Mesh3D {
    let segs: usize = subdivs.0.max(1);
    let cross_segs: usize = subdivs.1.max(1);
    let cols: usize = cross_segs + 1;
    let half_width: f32 = RIVER_BANK_TOP_HALF_WIDTH_METERS;
    let north_mid: f32 = (north_start + north_end) * 0.5;
    let east_mid: f32 = river_center_x(north_mid);
    let mut verts: Vec<Vertex3D> = Vec::with_capacity((segs + 1) * cols);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(segs * cross_segs * 2);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(segs * cross_segs * 2);
    let up_dir: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    for step in 0..=segs {
        let frac: f32 = (step as f32) / (segs as f32);
        let world_north: f32 = north_start + (north_end - north_start) * frac;
        let center_east: f32 = river_center_x(world_north);
        for c_idx in 0..=cross_segs {
            let cf: f32 = ((c_idx as f32) / (cross_segs as f32)) * 2.0 - 1.0;
            verts.push(Vertex3D::new(
                Vec3::new(
                    center_east + half_width * cf - east_mid,
                    0.0,
                    world_north - north_mid,
                ),
                up_dir,
            ));
        }
    }
    for step in 0..segs {
        let row0: u32 = (step * cols) as u32;
        let row1: u32 = ((step + 1) * cols) as u32;
        for c_idx in 0..cross_segs {
            let v00: u32 = row0 + (c_idx as u32);
            let v01: u32 = v00 + 1;
            let v10: u32 = row1 + (c_idx as u32);
            let v11: u32 = v10 + 1;
            tris.push([v00, v10, v01]);
            tris.push([v01, v10, v11]);
            tri_mats.push(0);
            tri_mats.push(0);
        }
    }
    let mut river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x40AEBE), 0.08, 0.08, 0.84);
    let _: &mut PbrMaterial = river_mat.set_surface_detail(SurfaceDetailMode::RiverWater);
    finalize_eco_mesh(name, verts, tris, tri_mats, river_mat, Vec::new(), false)
}

/// Builds a seamless curved quarter-bend water mesh uniting the north-south river channel edge at `main_end_z` with the east-west estuary edge at `estuary_start_x` without gaps or double-blended overlaps.
///
/// # Arguments
///
/// - `&str` - Registered elbow mesh name.
/// - `f32` - Junction side sign (`-1.0` for north bend, `+1.0` for south bend).
/// - `f32` - Longitudinal world Z coordinate where the adjacent main N-S strip ends.
/// - `f32` - World X coordinate where the adjacent E-W estuary strip begins.
/// - `(usize, usize)` - Arc and radial subdivision counts `(arc_segs, rad_segs)`.
///
/// # Returns
///
/// - `(Mesh3D, Vec3)` - Upward-facing elbow water surface mesh and its world-space placement origin.
#[must_use]
fn build_river_elbow_water_mesh(
    name: &str,
    side_sign: f32,
    main_end_z: f32,
    estuary_start_x: f32,
    subdivs: (usize, usize),
) -> (Mesh3D, Vec3) {
    let half_width: f32 = RIVER_BANK_TOP_HALF_WIDTH_METERS;
    let (junc_x, junc_z): (f32, f32) = if side_sign < 0.0 {
        (RIVER_JUNCTION_NORTH_X, RIVER_JUNCTION_NORTH_Z)
    } else {
        (RIVER_JUNCTION_SOUTH_X, RIVER_JUNCTION_SOUTH_Z)
    };
    let cx0: f32 = river_center_x(main_end_z);
    let e_in0: (f32, f32) = (cx0 + half_width, main_end_z);
    let e_out0: (f32, f32) = (cx0 - half_width, main_end_z);
    let est_base_z: f32 = side_sign * RIVER_ESTUARY_ABS_Z;
    let cz1: f32 = est_base_z + 4.5 * (estuary_start_x * 0.032).sin();
    let e_in1: (f32, f32) = if side_sign < 0.0 {
        (estuary_start_x, cz1 + half_width)
    } else {
        (estuary_start_x, cz1 - half_width)
    };
    let e_out1: (f32, f32) = if side_sign < 0.0 {
        (estuary_start_x, cz1 - half_width)
    } else {
        (estuary_start_x, cz1 + half_width)
    };
    let in_ctrl: (f32, f32) = (e_in0.0, e_in1.1);
    let outer_x: f32 = e_out0.0.min(junc_x - 19.5);
    let outer_z: f32 = if side_sign < 0.0 {
        e_out1.1.min(junc_z - 19.5)
    } else {
        e_out1.1.max(junc_z + 19.5)
    };
    let out_c1: (f32, f32) = (outer_x, outer_z);
    let out_c2: (f32, f32) = (outer_x, outer_z);
    let origin: Vec3 = Vec3::new(junc_x, RIVER_WATER_SURFACE_ELEV, junc_z);
    let arc_segs: usize = subdivs.0.max(1);
    let rad_segs: usize = subdivs.1.max(1);
    let cols: usize = rad_segs + 1;
    let mut verts: Vec<Vertex3D> = Vec::with_capacity((arc_segs + 1) * cols);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(arc_segs * rad_segs * 2);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(arc_segs * rad_segs * 2);
    let up_dir: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    for a_idx in 0..=arc_segs {
        let t: f32 = (a_idx as f32) / (arc_segs as f32);
        let omt: f32 = 1.0 - t;
        let in_x: f32 = omt * omt * e_in0.0 + 2.0 * omt * t * in_ctrl.0 + t * t * e_in1.0;
        let in_z: f32 = omt * omt * e_in0.1 + 2.0 * omt * t * in_ctrl.1 + t * t * e_in1.1;
        let omt2: f32 = omt * omt;
        let t2: f32 = t * t;
        let out_x: f32 = omt2 * omt * e_out0.0
            + 3.0 * omt2 * t * out_c1.0
            + 3.0 * omt * t2 * out_c2.0
            + t2 * t * e_out1.0;
        let out_z: f32 = omt2 * omt * e_out0.1
            + 3.0 * omt2 * t * out_c1.1
            + 3.0 * omt * t2 * out_c2.1
            + t2 * t * e_out1.1;
        for r_idx in 0..=rad_segs {
            let rf: f32 = (r_idx as f32) / (rad_segs as f32);
            let wx: f32 = in_x + (out_x - in_x) * rf;
            let wz: f32 = in_z + (out_z - in_z) * rf;
            verts.push(Vertex3D::new(
                Vec3::new(wx - junc_x, 0.0, wz - junc_z),
                up_dir,
            ));
        }
    }
    for a_idx in 0..arc_segs {
        let row0: u32 = (a_idx * cols) as u32;
        let row1: u32 = ((a_idx + 1) * cols) as u32;
        for r_idx in 0..rad_segs {
            let v00: u32 = row0 + (r_idx as u32);
            let v01: u32 = v00 + 1;
            let v10: u32 = row1 + (r_idx as u32);
            let v11: u32 = v10 + 1;
            if side_sign < 0.0 {
                tris.push([v00, v10, v01]);
                tris.push([v01, v10, v11]);
            } else {
                tris.push([v00, v01, v10]);
                tris.push([v01, v11, v10]);
            }
            tri_mats.push(0);
            tri_mats.push(0);
        }
    }
    let mut river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x40AEBE), 0.08, 0.08, 0.84);
    let _: &mut PbrMaterial = river_mat.set_surface_detail(SurfaceDetailMode::RiverWater);
    let mesh: Mesh3D = finalize_eco_mesh(name, verts, tris, tri_mats, river_mat, Vec::new(), false);
    (mesh, origin)
}

/// Builds a contoured east-west estuary water surface strip spanning `[east_start, east_end]` along north or south `side_sign * RIVER_ESTUARY_ABS_Z`.
///
/// # Arguments
///
/// - `&str` - Registered strip mesh name.
/// - `f32` - Starting world X coordinate in meters.
/// - `f32` - Ending world X coordinate in meters.
/// - `f32` - Estuary side sign (`-1.0` for north, `+1.0` for south).
/// - `(usize, usize)` - Longitudinal and cross-channel subdivision counts `(segs, cross_segs)`.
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
    subdivs: (usize, usize),
) -> Mesh3D {
    let segs: usize = subdivs.0.max(1);
    let cross_segs: usize = subdivs.1.max(1);
    let cols: usize = cross_segs + 1;
    let base_half_width: f32 = RIVER_BANK_TOP_HALF_WIDTH_METERS;
    let east_mid: f32 = (east_start + east_end) * 0.5;
    let base_north: f32 = side_sign * RIVER_ESTUARY_ABS_Z;
    let mut verts: Vec<Vertex3D> = Vec::with_capacity((segs + 1) * cols);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(segs * cross_segs * 2);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(segs * cross_segs * 2);
    let up_dir: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    for step in 0..=segs {
        let frac: f32 = (step as f32) / (segs as f32);
        let world_east: f32 = east_start + (east_end - east_start) * frac;
        let center_north: f32 = base_north + 4.5 * (world_east * 0.032).sin();
        let flare_ratio: f32 = ((world_east - 130.0) / 30.0).clamp(0.0, 1.0);
        let flare_smooth: f32 = flare_ratio * flare_ratio * (3.0 - 2.0 * flare_ratio);
        let half_width: f32 = base_half_width + flare_smooth * 7.4;
        let overlap_lift: f32 = ((world_east - 142.0) / 10.0).clamp(0.0, 1.0) * 0.008;
        for c_idx in 0..=cross_segs {
            let cf: f32 = ((c_idx as f32) / (cross_segs as f32)) * 2.0 - 1.0;
            verts.push(Vertex3D::new(
                Vec3::new(
                    world_east - east_mid,
                    overlap_lift,
                    center_north + half_width * cf - base_north,
                ),
                up_dir,
            ));
        }
    }
    for step in 0..segs {
        let row0: u32 = (step * cols) as u32;
        let row1: u32 = ((step + 1) * cols) as u32;
        for c_idx in 0..cross_segs {
            let v00: u32 = row0 + (c_idx as u32);
            let v01: u32 = v00 + 1;
            let v10: u32 = row1 + (c_idx as u32);
            let v11: u32 = v10 + 1;
            tris.push([v00, v01, v10]);
            tris.push([v01, v11, v10]);
            tri_mats.push(0);
            tri_mats.push(0);
        }
    }
    let mut river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x40AEBE), 0.08, 0.08, 0.84);
    let _: &mut PbrMaterial = river_mat.set_surface_detail(SurfaceDetailMode::RiverWater);
    finalize_eco_mesh(name, verts, tris, tri_mats, river_mat, Vec::new(), false)
}

/// Builds a mid-rise red/terracotta architectural brick residential block with stone podium, balconies, cornices, and rooftop HVAC penthouse.
///
/// # Returns
///
/// - `Mesh3D` - Unit-normalized (`1 x 1 x 1`) multi-material brick residential mesh.
#[must_use]
fn build_midrise_brick_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(280);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(240);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(240);
    let r0: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.000, 0.0, 0.480, 0.480);
    let r1: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.160, 0.0, 0.480, 0.480);
    let r2: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.160, 0.0, 0.440, 0.440);
    let r3: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.900, 0.0, 0.440, 0.440);
    let r4: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.900, 0.0, 0.480, 0.480);
    let r5: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.480, 0.480);
    let r6: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.240, 0.220);
    let r7: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 1.000, 0.0, 0.240, 0.220);
    let shell_rings: [(&[Vec3], u16); 8] = [
        (&r0, 1),
        (&r1, 1),
        (&r2, 1),
        (&r3, 0),
        (&r4, 1),
        (&r5, 1),
        (&r6, 2),
        (&r7, 2),
    ];
    Mesh3D::push_stepped_polygon_shell(&mut verts, &mut tris, &mut tri_mats, &shell_rings, (1, 2));
    for &balcony_elev in [0.34_f32, 0.56_f32, 0.76_f32].iter() {
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.33, balcony_elev, 0.420),
            Vec3::new(0.33, balcony_elev + 0.036, 0.498),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.312, balcony_elev + 0.018, 0.462),
            Vec3::new(0.312, balcony_elev + 0.084, 0.480),
            2,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.33, balcony_elev, -0.498),
            Vec3::new(0.33, balcony_elev + 0.036, -0.420),
            1,
        );
        append_eco_box(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            Vec3::new(-0.312, balcony_elev + 0.018, -0.480),
            Vec3::new(0.312, balcony_elev + 0.084, -0.462),
            2,
        );
    }
    for sign_east in [-1.0_f32, 1.0_f32] {
        for sign_north in [-1.0_f32, 1.0_f32] {
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(sign_east * 0.436 - 0.026, 0.140, sign_north * 0.436 - 0.026),
                Vec3::new(sign_east * 0.436 + 0.026, 0.920, sign_north * 0.436 + 0.026),
                1,
            );
        }
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.22, 0.112, 0.460),
        Vec3::new(0.22, 0.144, 0.500),
        2,
    );
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.27, 0.922, -0.30),
        Vec3::new(0.41, 0.985, -0.14),
        2,
    );
    let mut brick_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xAE4F38), 0.04, 0.78, 0.12);
    let _: &mut PbrMaterial = brick_mat.set_surface_detail(SurfaceDetailMode::MasonryBrick);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0xA6A096), 0.68)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x4A4D50), 0.44),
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

/// Builds a watertight closed stepped-shell `LOD1` mesh matching `build_midrise_brick_mesh` with zero open edges and preserved sub-materials.
///
/// # Returns
///
/// - `Mesh3D` - Watertight closed `LOD1` brick residential mesh.
#[must_use]
fn build_midrise_brick_lod1() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(64);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(64);
    let r0: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.000, 0.0, 0.480, 0.480);
    let r1: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.160, 0.0, 0.480, 0.480);
    let r2: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.160, 0.0, 0.440, 0.440);
    let r3: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.900, 0.0, 0.440, 0.440);
    let r4: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.900, 0.0, 0.480, 0.480);
    let r5: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.480, 0.480);
    let r6: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.240, 0.220);
    let r7: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 1.000, 0.0, 0.240, 0.220);
    let shell_rings: [(&[Vec3], u16); 8] = [
        (&r0, 1),
        (&r1, 1),
        (&r2, 1),
        (&r3, 0),
        (&r4, 1),
        (&r5, 1),
        (&r6, 2),
        (&r7, 2),
    ];
    Mesh3D::push_stepped_polygon_shell(&mut verts, &mut tris, &mut tri_mats, &shell_rings, (1, 2));
    let mut brick_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xAE4F38), 0.04, 0.78, 0.12);
    let _: &mut PbrMaterial = brick_mat.set_surface_detail(SurfaceDetailMode::MasonryBrick);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0xA6A096), 0.68)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x4A4D50), 0.44),
    ];
    finalize_eco_mesh(
        &format!("{ECO_MESH_MIDRISE_BRICK}_{MESH_LOD1_SUFFIX}"),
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
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(240);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(200);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(200);
    let r0: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.000, 0.0, 0.475, 0.475);
    let r1: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.240, 0.0, 0.475, 0.475);
    let r2: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.240, 0.0, 0.495, 0.495);
    let r3: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.275, 0.0, 0.495, 0.495);
    let r4: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.275, 0.0, 0.440, 0.440);
    let r5: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.660, 0.0, 0.440, 0.440);
    let r6: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.660, 0.0, 0.480, 0.480);
    let r7: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.695, 0.0, 0.480, 0.480);
    let r8: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.695, 0.0, 0.365, 0.365);
    let r9: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.365, 0.365);
    let r10: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.220, 0.220);
    let r11: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.970, 0.0, 0.220, 0.220);
    let r12: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.970, 0.0, 0.080, 0.080);
    let r13: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 1.000, 0.0, 0.080, 0.080);
    let shell_rings: [(&[Vec3], u16); 14] = [
        (&r0, 1),
        (&r1, 1),
        (&r2, 1),
        (&r3, 1),
        (&r4, 1),
        (&r5, 0),
        (&r6, 1),
        (&r7, 1),
        (&r8, 1),
        (&r9, 0),
        (&r10, 2),
        (&r11, 2),
        (&r12, 2),
        (&r13, 1),
    ];
    Mesh3D::push_stepped_polygon_shell(&mut verts, &mut tris, &mut tri_mats, &shell_rings, (1, 1));
    for sign_east in [-1.0_f32, 1.0_f32] {
        for sign_north in [-1.0_f32, 1.0_f32] {
            append_eco_box(
                &mut verts,
                &mut tris,
                &mut tri_mats,
                Vec3::new(sign_east * 0.432 - 0.030, 0.258, sign_north * 0.432 - 0.030),
                Vec3::new(sign_east * 0.432 + 0.030, 0.678, sign_north * 0.432 + 0.030),
                1,
            );
        }
    }
    append_eco_box(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.24, 0.190, 0.455),
        Vec3::new(0.24, 0.222, 0.500),
        2,
    );
    let mut facade_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xC8BCAA), 0.08, 0.62, 0.18);
    let _: &mut PbrMaterial = facade_mat.set_surface_detail(SurfaceDetailMode::ArchitecturalFacade);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x8F8C86), 0.66)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x36383C), 0.38),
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

/// Builds a watertight closed stepped-shell `LOD1` mesh matching `build_terrace_stone_mesh` with zero open edges and preserved sub-materials.
///
/// # Returns
///
/// - `Mesh3D` - Watertight closed `LOD1` terraced building mesh.
#[must_use]
fn build_terrace_stone_lod1() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(96);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(64);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(64);
    let r0: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.000, 0.0, 0.485, 0.485);
    let r1: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.275, 0.0, 0.485, 0.485);
    let r2: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.275, 0.0, 0.440, 0.440);
    let r3: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.695, 0.0, 0.440, 0.440);
    let r4: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.695, 0.0, 0.365, 0.365);
    let r5: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 0.940, 0.0, 0.365, 0.365);
    let r6: [Vec3; 4] = Mesh3D::building_rect_ring(0.0, 1.000, 0.0, 0.220, 0.220);
    let shell_rings: [(&[Vec3], u16); 7] = [
        (&r0, 1),
        (&r1, 1),
        (&r2, 1),
        (&r3, 0),
        (&r4, 1),
        (&r5, 0),
        (&r6, 2),
    ];
    Mesh3D::push_stepped_polygon_shell(&mut verts, &mut tris, &mut tri_mats, &shell_rings, (1, 2));
    let mut facade_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xC8BCAA), 0.08, 0.62, 0.18);
    let _: &mut PbrMaterial = facade_mat.set_surface_detail(SurfaceDetailMode::ArchitecturalFacade);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x8F8C86), 0.66)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::metallic(Color::hex(0x36383C), 0.38),
    ];
    finalize_eco_mesh(
        &format!("{ECO_MESH_TERRACE_STONE}_{MESH_LOD1_SUFFIX}"),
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
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(420);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(320);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(320);
    append_eco_weathered_rock(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.0, 0.34, 0.0),
        Vec3::new(0.56, 0.56, 0.50),
        1.7,
        0,
    );
    append_eco_weathered_rock(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.28, 0.24, -0.18),
        Vec3::new(0.38, 0.38, 0.34),
        4.3,
        1,
    );
    append_eco_weathered_rock(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(-0.30, 0.22, 0.20),
        Vec3::new(0.36, 0.34, 0.36),
        7.1,
        2,
    );
    let granite_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x6E6D6A), 0.90);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4D4E4F), 0.92),
        PbrMaterial::dielectric(Color::hex(0x4A563C), 0.88),
    ];
    finalize_eco_mesh(
        ECO_MESH_COASTAL_HILL,
        verts,
        tris,
        tri_mats,
        granite_mat,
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
    let mut canopy_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x327630), 0.80);
    let _: &mut PbrMaterial = canopy_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4E4136), 0.90),
        *PbrMaterial::dielectric(Color::hex(0x428638), 0.76)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
        *PbrMaterial::dielectric(Color::hex(0x225622), 0.84)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let mut cypress_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x225E30), 0.80);
    let _: &mut PbrMaterial = cypress_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4B3E33), 0.90),
        *PbrMaterial::dielectric(Color::hex(0x30743A), 0.76)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let mut bough_anchors: Vec<(Vec3, f32)> = Vec::with_capacity(30);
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
            Vec3::new(1.18, 0.76, 1.14),
            ((bough_idx as f32) * 2.3, 0.28),
            if bough_idx % 2 == 0 { 0 } else { 2 },
        );
        for sub_idx in 0..6usize {
            let sub_ang: f32 = ang + ((sub_idx as f32) - 2.5) * 0.24;
            let (s_sub, c_sub): (f32, f32) = sub_ang.sin_cos();
            let rad_frac: f32 = 0.68 + ((sub_idx % 3) as f32) * 0.18;
            let anchor: Vec3 = Vec3::new(
                0.18 + c_sub * (2.15 * rad_frac),
                4.55 + ((sub_idx % 2) as f32) * 0.42,
                0.04 + s_sub * (2.15 * rad_frac),
            );
            bough_anchors.push((anchor, sub_ang));
        }
    }
    append_eco_organic_canopy_cluster(
        &mut verts,
        &mut tris,
        &mut tri_mats,
        Vec3::new(0.12, 5.55, 0.04),
        Vec3::new(1.82, 0.94, 1.76),
        (9.4, 0.26),
        2,
    );
    for (curtain_idx, &(anchor, ang)) in bough_anchors.iter().enumerate() {
        let (sin_ang, cos_ang): (f32, f32) = ang.sin_cos();
        let rad_out: Vec3 = Vec3::new(cos_ang, 0.0, sin_ang);
        let side_tan: Vec3 = Vec3::new(-sin_ang, 0.0, cos_ang);
        let drop_len: f32 = 2.05 + ((curtain_idx * 5) % 6) as f32 * 0.24;
        let segs: usize = 5;
        let mat_slot: u16 = if curtain_idx.is_multiple_of(2) { 0 } else { 2 };
        let base_v: u32 = verts.len() as u32;
        for step in 0..=segs {
            let t: f32 = (step as f32) / (segs as f32);
            let out_arch: f32 = (t * 0.34).min(0.24) + (t * PI).sin() * 0.08;
            let sway_lat: f32 = ((curtain_idx as f32) * 1.4 + t * 2.1).sin() * 0.09 * t;
            let center_p: Vec3 = anchor
                .add(rad_out.scale(out_arch))
                .add(side_tan.scale(sway_lat))
                .add(Vec3::new(0.0, -drop_len * t, 0.0));
            let half_w: f32 = (0.075 * (1.0 - t * 0.72)).max(0.014);
            let nrm: Vec3 = rad_out
                .add(Vec3::new(0.0, 0.28 * (1.0 - t), 0.0))
                .normalize();
            verts.push(Vertex3D::new(center_p.sub(side_tan.scale(half_w)), nrm));
            verts.push(Vertex3D::new(center_p.add(side_tan.scale(half_w)), nrm));
        }
        for step in 0..segs {
            let row0: u32 = base_v + (step * 2) as u32;
            let row1: u32 = row0 + 2;
            tris.push([row0, row0 + 1, row1 + 1]);
            tris.push([row0, row1 + 1, row1]);
            tris.push([row0, row1 + 1, row0 + 1]);
            tris.push([row0, row1, row1 + 1]);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
            tri_mats.push(mat_slot);
        }
    }
    let mut willow_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x467E36), 0.78);
    let _: &mut PbrMaterial = willow_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x54473B), 0.90),
        *PbrMaterial::dielectric(Color::hex(0x588C42), 0.74)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let mut pink_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xDCA8B6), 0.74);
    let _: &mut PbrMaterial = pink_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x463532), 0.88),
        *PbrMaterial::dielectric(Color::hex(0xE8C0CC), 0.72)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
        *PbrMaterial::dielectric(Color::hex(0xE4CFD4), 0.70)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let mut pine_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x246234), 0.82);
    let _: &mut PbrMaterial = pine_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0x4E3D31), 0.90),
        *PbrMaterial::dielectric(Color::hex(0x32743E), 0.78)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let mut shrub_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2E7432), 0.80);
    let _: &mut PbrMaterial = shrub_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x3E8438), 0.76)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
        PbrMaterial::dielectric(Color::hex(0x4D3D31), 0.90),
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
    let mut hedge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x286A2C), 0.80);
    let _: &mut PbrMaterial = hedge_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x9E9990), 0.72)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        *PbrMaterial::dielectric(Color::hex(0x387C36), 0.76)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let mut leaf_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2E7230), 0.78);
    let _: &mut PbrMaterial = leaf_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x8A867E), 0.76)
            .set_surface_detail(SurfaceDetailMode::StoneCobble),
        PbrMaterial::dielectric(Color::hex(0xC82834), 0.66),
        PbrMaterial::dielectric(Color::hex(0xE09C1E), 0.66),
        PbrMaterial::dielectric(Color::hex(0x7B5EB0), 0.66),
        PbrMaterial::dielectric(Color::hex(0xCFC7B4), 0.64),
        PbrMaterial::dielectric(Color::hex(0x382B21), 0.92),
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
    let mut reed_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x3C7636), 0.80);
    let _: &mut PbrMaterial = reed_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x5C3B22), 0.90)];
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
    let rock_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x6B6A66), 0.88);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x48543E), 0.90)];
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
    let mut grass_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x3A7A32), 0.80);
    let _: &mut PbrMaterial = grass_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let sub_mats: Vec<PbrMaterial> = vec![
        *PbrMaterial::dielectric(Color::hex(0x4C8A3C), 0.78)
            .set_surface_detail(SurfaceDetailMode::OrganicFoliage),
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
    let dx: f32 = unit_dir.get_x();
    let dy: f32 = unit_dir.get_y();
    let dz: f32 = unit_dir.get_z();
    let base_pt: Vec3 = Vec3::new(
        center.get_x() + dx * radii.get_x(),
        center.get_y() + dy * radii.get_y(),
        center.get_z() + dz * radii.get_z(),
    );
    let disp: f32 = eco_organic_billow_3d(base_pt.scale(0.32), seed);
    let turret_a: f32 = (-((dx - 0.12).powi(2) + (dz + 0.08).powi(2)) * 2.4).exp();
    let turret_b: f32 = (-((dx + 0.48).powi(2) + (dz - 0.18).powi(2)) * 3.1).exp();
    let turret_c: f32 = (-((dx - 0.52).powi(2) + (dz - 0.22).powi(2)) * 3.4).exp();
    let top_mask: f32 = ((dy - 0.02) / 0.65).clamp(0.0, 1.0);
    let turret_lift: f32 = (turret_a * 0.42 + turret_b * 0.28 + turret_c * 0.24) * top_mask;
    let rad_scale: f32 = (1.0 + disp * (0.14 + 0.16 * top_mask)).clamp(0.76, 1.32);
    let flat_elev: f32 = if dy < -0.14 {
        -0.14 + (dy + 0.14) * 0.24
    } else {
        dy + turret_lift
    };
    Vec3::new(
        center.get_x() + dx * radii.get_x() * rad_scale,
        center.get_y() + flat_elev * radii.get_y() * (0.94 + disp * 0.12),
        center.get_z() + dz * radii.get_z() * rad_scale,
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
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(420);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(780);
    let mut tri_mats: Vec<u16> = Vec::with_capacity(780);
    let name: &str = if large_cluster {
        ECO_MESH_CLOUD_LARGE
    } else {
        ECO_MESH_CLOUD_PUFF
    };
    if large_cluster {
        append_eco_cloud_lobe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            (Vec3::zero(), Vec3::new(8.6, 3.25, 6.2)),
            (28, 14),
            1.7,
            0,
        );
    } else {
        append_eco_cloud_lobe(
            &mut verts,
            &mut tris,
            &mut tri_mats,
            (Vec3::zero(), Vec3::new(5.8, 2.35, 4.4)),
            (22, 12),
            4.3,
            0,
        );
    }
    let mut cloud_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xDDDAD4), 0.96);
    let _: &mut PbrMaterial = cloud_mat.set_surface_detail(SurfaceDetailMode::VolumetricCloud);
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
    let plumage_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xD2CEC6), 0.62);
    let sub_mats: Vec<PbrMaterial> = vec![
        PbrMaterial::dielectric(Color::hex(0xBA852C), 0.48),
        PbrMaterial::dielectric(Color::hex(0x4A4E54), 0.60),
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
    let wing_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xBFC2C6), 0.62);
    let sub_mats: Vec<PbrMaterial> = vec![PbrMaterial::dielectric(Color::hex(0x3A3E44), 0.58)];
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
        bus_shelter: world.register_mesh(MeshLodChain::single_level(build_bus_shelter_mesh())),
        promenade_lamp: world
            .register_mesh(MeshLodChain::with_mid_lod(build_promenade_lamp_mesh())),
        bridge_parapet: world
            .register_mesh(MeshLodChain::single_level(build_bridge_parapet_mesh())),
        bridge_deck: world.register_mesh(MeshLodChain::single_level(build_road_bridge_deck_mesh())),
        footbridge: world.register_mesh(MeshLodChain::single_level(build_footbridge_mesh())),
        river_embankment: world
            .register_mesh(MeshLodChain::single_level(build_river_embankment_mesh())),
        midrise_brick: world.register_mesh(MeshLodChain::from_lod_levels(
            build_midrise_brick_mesh(),
            build_midrise_brick_lod1(),
        )),
        terrace_stone: world.register_mesh(MeshLodChain::from_lod_levels(
            build_terrace_stone_mesh(),
            build_terrace_stone_lod1(),
        )),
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
        (TrafficLightPhase3D::Red, true) => PbrMaterial::neon(Color::hex(0xD62822), 3.4),
        (TrafficLightPhase3D::Amber, true) => PbrMaterial::neon(Color::hex(0xD98A18), 3.2),
        (TrafficLightPhase3D::Green, true) => PbrMaterial::neon(Color::hex(0x1D9458), 3.4),
        (TrafficLightPhase3D::Red, false) => {
            PbrMaterial::pbr(Color::hex(0x3B1414), 0.10, 0.28, 0.22)
        }
        (TrafficLightPhase3D::Amber, false) => {
            PbrMaterial::pbr(Color::hex(0x3B260E), 0.10, 0.28, 0.22)
        }
        (TrafficLightPhase3D::Green, false) => {
            PbrMaterial::pbr(Color::hex(0x123322), 0.10, 0.28, 0.22)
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
        *PbrMaterial::pbr(Color::hex(0xAE4F38), 0.04, 0.78, 0.12)
            .set_surface_detail(SurfaceDetailMode::MasonryBrick),
        *PbrMaterial::pbr(Color::hex(0x9E4632), 0.04, 0.80, 0.10)
            .set_surface_detail(SurfaceDetailMode::MasonryBrick),
        *PbrMaterial::pbr(Color::hex(0xBE6E46), 0.04, 0.76, 0.14)
            .set_surface_detail(SurfaceDetailMode::MasonryBrick),
    ];
    let facade_palettes: [PbrMaterial; 4] = [
        *PbrMaterial::pbr(Color::hex(0xC8BCAA), 0.08, 0.62, 0.18)
            .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        *PbrMaterial::pbr(Color::hex(0x20547A), 0.68, 0.14, 0.76)
            .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        *PbrMaterial::pbr(Color::hex(0x263B50), 0.74, 0.12, 0.80)
            .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
        *PbrMaterial::pbr(Color::hex(0x1C5A58), 0.66, 0.15, 0.72)
            .set_surface_detail(SurfaceDetailMode::ArchitecturalFacade),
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
        let is_west_pass: bool = z_cursor.abs() < 22.0
            || (z_cursor + 118.0).abs() < 20.0
            || (z_cursor - 118.0).abs() < 20.0;
        if !is_west_pass {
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
        if x_cursor.abs() > 18.0 {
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
        }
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
    let crag_specs: [(f32, f32, f32, f32, f32); 10] = [
        (-286.0, -252.0, 22.0, 14.0, 26.0),
        (-332.0, -172.0, 26.0, 17.0, 28.0),
        (-312.0, -76.0, 24.0, 15.0, 24.0),
        (-342.0, 24.0, 28.0, 19.0, 30.0),
        (-322.0, 178.0, 25.0, 16.0, 27.0),
        (-278.0, 266.0, 22.0, 14.0, 25.0),
        (-96.0, -408.0, 26.0, 15.0, 20.0),
        (-204.0, -392.0, 24.0, 14.0, 19.0),
        (-92.0, 408.0, 26.0, 15.0, 20.0),
        (-202.0, 392.0, 24.0, 14.0, 19.0),
    ];
    let crag_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x6E6D6A), 0.90);
    let mut hill_count: usize = 0;
    for (idx, &(hx, hz, sx, sy, sz)) in crag_specs.iter().enumerate() {
        let name: String = format!("{ECO_PREFIX_COASTAL_HILL}_{idx}");
        let base_elev: f32 = (city_terrain_height(hx, hz) - 1.8).max(0.0);
        let placed: Option<usize> = try_spawn_static_eco(
            world,
            tracker,
            &name,
            kit.get_coastal_hill(),
            Transform3D::new(
                Vec3::new(hx, base_elev, hz),
                (idx as f32) * 0.72,
                Vec3::new(sx, sy, sz),
            ),
            crag_mat,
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
    let pole_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x3A3D42), 0.36);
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
    let steel_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x1E2228), 0.36);
    let gantry_specs: [(f32, f32); 3] = [(0.0, -39.4), (0.0, 84.0), (128.0, -28.0)];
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
        (139.4, -14.0, PI, RoadsideSignKind3D::CrosswalkDiamond),
        (116.6, 2.0, 0.0, RoadsideSignKind3D::DirectionalBlade),
        (139.4, 24.0, PI, RoadsideSignKind3D::SpeedLimit),
        (116.6, -58.0, 0.0, RoadsideSignKind3D::StopOctagon),
        (139.4, -68.0, PI, RoadsideSignKind3D::DirectionalBlade),
        (116.6, 30.0, 0.0, RoadsideSignKind3D::CrosswalkDiamond),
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
    let bin_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x5A5D61), 0.38);
    let bin_coords: [(f32, f32); 18] = [
        (139.8, -5.0),
        (139.8, -33.2),
        (116.2, 20.0),
        (139.8, 20.0),
        (116.2, -64.0),
        (139.8, -54.0),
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
    let bench_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x8A542A), 0.74);
    let bench_specs: [(f32, f32, f32); 16] = [
        (115.2, 0.0, FRAC_PI_2),
        (140.8, -2.0, -FRAC_PI_2),
        (115.2, 26.0, FRAC_PI_2),
        (140.8, 30.0, -FRAC_PI_2),
        (-12.8, 72.0, FRAC_PI_2),
        (140.8, -66.0, -FRAC_PI_2),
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
    let bollard_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x6E7175), 0.34);
    let bollard_coords: [(f32, f32); 18] = [
        (138.9, -11.0),
        (138.9, -9.5),
        (117.1, 21.5),
        (117.1, 23.0),
        (138.9, 4.0),
        (138.9, 5.5),
        (-10.9, 56.5),
        (-10.9, 58.0),
        (138.9, -62.0),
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
    let hydrant_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xC6201E), 0.14, 0.38, 0.24);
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
    let shelter_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x34373C), 0.34);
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
    let lamp_mat: PbrMaterial = PbrMaterial::metallic(Color::hex(0x25272B), 0.38);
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
    let mut bridge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x8C8880), 0.78);
    let _: &mut PbrMaterial = bridge_mat.set_surface_detail(SurfaceDetailMode::StoneCobble);
    let mut struct_count: usize = 0;
    for (b_idx, &bz) in RIVER_ROAD_BRIDGE_Z.iter().enumerate() {
        let rcx: f32 = river_center_x(bz);
        let mut deck_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x424D5C), 0.08, 0.24, 0.62);
        let _: &mut PbrMaterial = deck_mat.set_surface_detail(SurfaceDetailMode::RoadSurface);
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
    let mut emb_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x726E66), 0.80);
    let _: &mut PbrMaterial = emb_mat.set_surface_detail(SurfaceDetailMode::StoneCobble);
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
    let mut river_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x40AEBE), 0.08, 0.08, 0.84);
    let _: &mut PbrMaterial = river_mat.set_surface_detail(SurfaceDetailMode::RiverWater);
    let strip_count: usize = 22;
    let strip_north_min: f32 = -250.0;
    let strip_north_max: f32 = 248.0;
    let strip_north_step: f32 = (strip_north_max - strip_north_min) / (strip_count as f32);
    let mut water_serial: usize = 0;
    for idx in 0..strip_count {
        let north_start: f32 = strip_north_min + (idx as f32) * strip_north_step;
        let north_end: f32 = if idx + 1 == strip_count {
            strip_north_max
        } else {
            north_start + strip_north_step
        };
        let north_mid: f32 = (north_start + north_end) * 0.5;
        let east_mid: f32 = river_center_x(north_mid);
        let strip_lod0: Mesh3D = build_river_water_strip_mesh(
            &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_{idx}"),
            north_start,
            north_end,
            (16, 6),
        );
        let strip_lod1: Mesh3D = build_river_water_strip_mesh(
            &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_{idx}_{MESH_LOD1_SUFFIX}"),
            north_start,
            north_end,
            (8, 1),
        );
        let strip_mesh: usize =
            world.register_mesh(MeshLodChain::from_two_levels(strip_lod0, strip_lod1));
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
        let (main_end_z, junc_x): (f32, f32) = if side_sign < 0.0 {
            (strip_north_min, RIVER_JUNCTION_NORTH_X)
        } else {
            (strip_north_max, RIVER_JUNCTION_SOUTH_X)
        };
        let east_start: f32 = junc_x + 18.0;
        let (elbow_lod0, elbow_origin): (Mesh3D, Vec3) = build_river_elbow_water_mesh(
            &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_elbow_{estuary_idx}"),
            side_sign,
            main_end_z,
            east_start,
            (16, 4),
        );
        let (elbow_lod1, _): (Mesh3D, Vec3) = build_river_elbow_water_mesh(
            &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_elbow_{estuary_idx}_{MESH_LOD1_SUFFIX}"),
            side_sign,
            main_end_z,
            east_start,
            (12, 1),
        );
        let elbow_mesh: usize =
            world.register_mesh(MeshLodChain::from_two_levels(elbow_lod0, elbow_lod1));
        let elbow_obj: usize = world.spawn_object(
            &format!("{ECO_PREFIX_RIVER_WATER}_{water_serial}"),
            elbow_mesh,
            Transform3D::new(elbow_origin, 0.0, Vec3::splat(1.0)),
            river_mat,
            false,
        );
        eco_state.get_mut_river_water_objects().push(elbow_obj);
        water_serial += 1;
        let east_end_bay: f32 = 160.0;
        let east_mid_split: f32 = (east_start + east_end_bay) * 0.5;
        for (part_idx, &(seg_start, seg_end)) in
            [(east_start, east_mid_split), (east_mid_split, east_end_bay)]
                .iter()
                .enumerate()
        {
            let est_lod0: Mesh3D = build_estuary_water_strip_mesh(
                &format!("{ECO_MESH_RIVER_STRIP_PREFIX}_est_{estuary_idx}_{part_idx}"),
                seg_start,
                seg_end,
                side_sign,
                (24, 6),
            );
            let est_lod1: Mesh3D = build_estuary_water_strip_mesh(
                &format!(
                    "{ECO_MESH_RIVER_STRIP_PREFIX}_est_{estuary_idx}_{part_idx}_{MESH_LOD1_SUFFIX}"
                ),
                seg_start,
                seg_end,
                side_sign,
                (20, 1),
            );
            let est_mesh: usize =
                world.register_mesh(MeshLodChain::from_two_levels(est_lod0, est_lod1));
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
    let mut oak_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x327630), 0.80);
    let _: &mut PbrMaterial = oak_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut cypress_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x225E30), 0.80);
    let _: &mut PbrMaterial = cypress_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut willow_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x467E36), 0.78);
    let _: &mut PbrMaterial = willow_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut cherry_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xDCA8B6), 0.74);
    let _: &mut PbrMaterial = cherry_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut pine_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x246234), 0.82);
    let _: &mut PbrMaterial = pine_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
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
    let mut shrub_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2E7432), 0.80);
    let _: &mut PbrMaterial = shrub_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut hedge_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x286A2C), 0.80);
    let _: &mut PbrMaterial = hedge_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut flower_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x2E7230), 0.78);
    let _: &mut PbrMaterial = flower_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
    let mut shrub_hedge_count: usize = 0;
    let shrub_coords: [(f32, f32); 22] = [
        (113.4, -6.0),
        (142.6, -6.0),
        (113.4, 20.0),
        (142.6, 20.0),
        (113.4, -54.0),
        (142.6, -54.0),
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
        (114.2, -10.0, FRAC_PI_2),
        (141.8, -10.0, FRAC_PI_2),
        (114.2, 14.0, FRAC_PI_2),
        (141.8, 14.0, FRAC_PI_2),
        (114.2, -68.0, FRAC_PI_2),
        (141.8, -68.0, FRAC_PI_2),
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
    let mut reed_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x3C7636), 0.80);
    let _: &mut PbrMaterial = reed_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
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
    let boulder_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x6B6A66), 0.88);
    let boulder_zs: [f32; 12] = [
        -234.0, -188.0, -144.0, -86.0, -40.0, 18.0, 48.0, 78.0, 142.0, 174.0, 208.0, 236.0,
    ];
    for (idx, &boulder_north) in boulder_zs.iter().enumerate() {
        let side: f32 = if idx.is_multiple_of(2) { -1.0 } else { 1.0 };
        let offsets: [f32; 4] = [side * 14.8, side * 16.6, side * 18.4, -side * 15.6];
        for &bank_offset in offsets.iter() {
            let boulder_east: f32 = river_center_x(boulder_north) + bank_offset;
            let boulder_elev: f32 = city_terrain_height(boulder_east, boulder_north);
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
                break;
            }
        }
    }
    let mut grass_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0x3A7A32), 0.80);
    let _: &mut PbrMaterial = grass_mat.set_surface_detail(SurfaceDetailMode::OrganicFoliage);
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
    let mut cloud_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xDDDAD4), 0.96);
    let _: &mut PbrMaterial = cloud_mat.set_surface_detail(SurfaceDetailMode::VolumetricCloud);
    let cloud_specs: [(f32, f32, f32, f32, bool); 20] = [
        (-280.0, 152.0, -310.0, 3.6, true),
        (-130.0, 168.0, -255.0, 3.2, false),
        (36.0, 162.0, -295.0, 3.9, true),
        (182.0, 158.0, -242.0, 3.3, false),
        (312.0, 174.0, -278.0, 4.1, true),
        (-310.0, 166.0, -124.0, 3.5, false),
        (-112.0, 184.0, -138.0, 4.0, true),
        (78.0, 192.0, -96.0, 3.3, false),
        (246.0, 158.0, -112.0, 4.2, true),
        (-268.0, 170.0, 34.0, 3.7, true),
        (-16.0, 198.0, 56.0, 3.4, false),
        (164.0, 176.0, 68.0, 3.8, true),
        (332.0, 154.0, 42.0, 3.5, false),
        (-286.0, 162.0, 198.0, 3.9, true),
        (-74.0, 186.0, 224.0, 3.3, false),
        (112.0, 168.0, 212.0, 4.0, true),
        (276.0, 150.0, 248.0, 3.6, false),
        (-164.0, 178.0, 342.0, 3.8, true),
        (48.0, 164.0, 336.0, 3.3, false),
        (234.0, 188.0, 352.0, 4.1, true),
    ];
    for (idx, &(cx, cy, cz, sc, is_large)) in cloud_specs.iter().enumerate() {
        let mesh_id: usize = if is_large {
            kit.get_cloud_large()
        } else {
            kit.get_cloud_puff()
        };
        let pos: Vec3 = Vec3::new(cx, cy, cz);
        let base_scale: Vec3 = Vec3::new(sc * 1.25, sc * 0.72, sc * 1.05);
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
    let body_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xD2CEC6), 0.62);
    let wing_mat: PbrMaterial = PbrMaterial::dielectric(Color::hex(0xBFC2C6), 0.62);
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
pub(crate) fn populate_city_ecosystem_and_furniture(world: &mut World3D) {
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
        let local_bounds: AxisAlignedBox3D = world
            .get_mesh_library()
            .get(obj.get_mesh_id())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| {
                AxisAlignedBox3D::new(
                    Vec3::new(-hit_radius * 0.5, 0.0, -hit_radius * 0.5),
                    Vec3::new(
                        hit_radius * 0.5,
                        rest_height.max(0.5) * 2.0,
                        hit_radius * 0.5,
                    ),
                )
            });
        let mut entry: InteractiveProp3D = InteractiveProp3D::new_upright(
            obj_idx,
            prop_kind,
            prop_tr,
            local_bounds,
            hit_radius,
            rest_height,
        );
        if let Some(suffix) = obj_name.strip_prefix(ECO_PREFIX_LAMP_POLE)
            && let Ok(lamp_serial) = suffix.parse::<usize>()
            && let Some(&(_, head_idx, head_tr)) = lamp_head_map
                .iter()
                .find(|&&(serial, _, _): &&(usize, usize, Transform3D)| serial == lamp_serial)
        {
            entry.set_attached_obj_index(Some(head_idx));
            entry.set_attached_local_offset(head_tr.get_position().sub(prop_tr.get_position()));
            entry.set_attached_base_scale(head_tr.get_scale());
            let head_local: AxisAlignedBox3D = world
                .get_objects()
                .get(head_idx)
                .and_then(|h_obj: &SceneObject3D| world.get_mesh_library().get(h_obj.get_mesh_id()))
                .and_then(|chain: &MeshLodChain| chain.get_levels().first())
                .map(Mesh3D::get_bounds)
                .unwrap_or_else(|| {
                    AxisAlignedBox3D::new(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5))
                });
            entry.set_attached_local_bounds(head_local);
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
            emitter.set_start_color(Color::rgba(202, 152, 162, 225));
            emitter.set_end_color(Color::rgba(210, 186, 138, 0));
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
            emitter.set_start_color(Color::rgba(86, 112, 56, 225));
            emitter.set_end_color(Color::rgba(58, 78, 40, 0));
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

/// Applies a physically consistent 3D rigid-body normal and Coulomb friction impulse with angular torque to `prop` against a kinematic or static body.
///
/// # Arguments
///
/// - `&mut InteractiveProp3D` - Target rigid prop whose linear and angular velocities are updated.
/// - `Vec3` - World-space contact point.
/// - `Vec3` - Unit contact normal pointing into `prop`.
/// - `Vec3` - Linear velocity of the colliding other surface (zero for static walls/ground).
/// - `f32` - Coefficient of restitution in `[0.0, 1.0]`.
/// - `f32` - Coulomb friction coefficient.
fn apply_prop_rigid_impulse(
    prop: &mut InteractiveProp3D,
    contact_pt: Vec3,
    normal_into_prop: Vec3,
    other_vel: Vec3,
    restitution: f32,
    friction: f32,
) {
    let com: Vec3 = prop.com_world();
    let lever: Vec3 = contact_pt.sub(com);
    let inv_mass: f32 = 1.0 / prop.get_mass_kg().max(1.0);
    let mut lin_vel: Vec3 = prop.get_velocity();
    let mut ang_vel: Vec3 = prop.get_angular_velocity();
    let pt_vel: Vec3 = lin_vel.add(ang_vel.cross(lever));
    let rel_vel: Vec3 = pt_vel.sub(other_vel);
    let vn: f32 = rel_vel.dot(normal_into_prop);
    if vn >= 0.0 {
        return;
    }
    let r_cross_n: Vec3 = lever.cross(normal_into_prop);
    let ang_term_n: f32 = prop
        .apply_world_inv_inertia(r_cross_n)
        .cross(lever)
        .dot(normal_into_prop);
    let eff_inv_mass_n: f32 = (inv_mass + ang_term_n).max(1.0e-5);
    let eff_restitution: f32 = if -vn > 1.35 { restitution } else { 0.0 };
    let jn: f32 = -(1.0 + eff_restitution) * vn / eff_inv_mass_n;
    let impulse_n: Vec3 = normal_into_prop.scale(jn);
    lin_vel = lin_vel.add(impulse_n.scale(inv_mass));
    ang_vel = ang_vel.add(prop.apply_world_inv_inertia(lever.cross(impulse_n)));
    let post_rel: Vec3 = lin_vel.add(ang_vel.cross(lever)).sub(other_vel);
    let post_vn: f32 = post_rel.dot(normal_into_prop);
    let tan_vec: Vec3 = post_rel.sub(normal_into_prop.scale(post_vn));
    let tan_len: f32 = tan_vec.length();
    if tan_len > 1.0e-4 {
        let tan_dir: Vec3 = tan_vec.scale(1.0 / tan_len);
        let r_cross_t: Vec3 = lever.cross(tan_dir);
        let ang_term_t: f32 = prop
            .apply_world_inv_inertia(r_cross_t)
            .cross(lever)
            .dot(tan_dir);
        let eff_inv_mass_t: f32 = (inv_mass + ang_term_t).max(1.0e-5);
        let max_jt: f32 = jn * friction;
        let jt: f32 = (-tan_len / eff_inv_mass_t).clamp(-max_jt, max_jt);
        let impulse_t: Vec3 = tan_dir.scale(jt);
        lin_vel = lin_vel.add(impulse_t.scale(inv_mass));
        ang_vel = ang_vel.add(prop.apply_world_inv_inertia(lever.cross(impulse_t)));
    }
    let lin_speed: f32 = lin_vel.length();
    if lin_speed > 32.0 {
        lin_vel = lin_vel.scale(32.0 / lin_speed);
    }
    let ang_speed: f32 = ang_vel.length();
    if ang_speed > 13.5 {
        ang_vel = ang_vel.scale(13.5 / ang_speed);
    }
    prop.set_velocity(lin_vel);
    prop.set_angular_velocity(ang_vel);
}

/// Resolves exact 8-corner OBB ground contact (including any attached lamp head) with position lifting and torque impulses so knocked props never sink below terrain and naturally tip flat onto the ground.
///
/// # Arguments
///
/// - `&mut InteractiveProp3D` - Active knocked rigid prop.
/// - `f32` - Restitution coefficient.
/// - `f32` - Ground Coulomb friction coefficient.
/// - `f32` - Substep delta seconds.
///
/// # Returns
///
/// - `bool` - `true` when at least one OBB corner is resting on or penetrating terrain.
fn resolve_prop_ground_contact(
    prop: &mut InteractiveProp3D,
    restitution: f32,
    friction: f32,
    sub_dt: f32,
) -> bool {
    let mut contact_pts: [Vec3; 16] = [Vec3::zero(); 16];
    let mut contact_len: usize = 0;
    let mut max_pen: f32 = 0.0;
    /// Samples all eight corners of `obb` against the terrain surface and records contacts.
    ///
    /// # Arguments
    ///
    /// - `OrientedBox3D` - Oriented prop bounding box.
    /// - `&mut [Vec3; 16]` - Contact point accumulator array.
    /// - `&mut usize` - Active contact point count.
    /// - `&mut f32` - Deepest observed penetration in meters.
    fn sample_obb(
        obb: OrientedBox3D,
        pts: &mut [Vec3; 16],
        len_ref: &mut usize,
        max_pen_ref: &mut f32,
    ) {
        let axes: [Vec3; 3] = obb.get_axes();
        let half: Vec3 = obb.get_half_extents();
        let center: Vec3 = obb.get_center();
        for sx in [-1.0_f32, 1.0_f32] {
            for sy in [-1.0_f32, 1.0_f32] {
                for sz in [-1.0_f32, 1.0_f32] {
                    let corner: Vec3 = center
                        .add(axes[0].scale(sx * half.get_x()))
                        .add(axes[1].scale(sy * half.get_y()))
                        .add(axes[2].scale(sz * half.get_z()));
                    let floor_y: f32 = city_terrain_height(corner.get_x(), corner.get_z());
                    let pen: f32 = floor_y - corner.get_y();
                    if pen > -0.012 {
                        if pen > *max_pen_ref {
                            *max_pen_ref = pen;
                        }
                        if *len_ref < pts.len() {
                            pts[*len_ref] = Vec3::new(corner.get_x(), floor_y, corner.get_z());
                            *len_ref += 1;
                        }
                    }
                }
            }
        }
    }
    sample_obb(
        prop.world_obb(),
        &mut contact_pts,
        &mut contact_len,
        &mut max_pen,
    );
    if let Some(att_obb) = prop.attached_world_obb() {
        sample_obb(att_obb, &mut contact_pts, &mut contact_len, &mut max_pen);
    }
    if max_pen > 0.0 {
        let mut com: Vec3 = prop.com_world();
        com.set_y(com.get_y() + max_pen);
        prop.set_from_com(com, prop.get_rotation());
    }
    if contact_len == 0 {
        return false;
    }
    let up_normal: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let mut sum_pt: Vec3 = Vec3::zero();
    for pt in contact_pts[..contact_len].iter().copied() {
        apply_prop_rigid_impulse(prop, pt, up_normal, Vec3::zero(), restitution, friction);
        sum_pt = sum_pt.add(pt);
    }
    let avg_pt: Vec3 = sum_pt.scale(1.0 / (contact_len as f32));
    let com_now: Vec3 = prop.com_world();
    let support_arm: Vec3 = Vec3::new(
        com_now.get_x() - avg_pt.get_x(),
        0.0,
        com_now.get_z() - avg_pt.get_z(),
    );
    if contact_len <= 2 && support_arm.length_sq() > 0.0004 {
        let tip_torque: Vec3 = support_arm.cross(Vec3::new(0.0, -prop.get_mass_kg() * 9.81, 0.0));
        let ang_kick: Vec3 = prop.apply_world_inv_inertia(tip_torque.scale(sub_dt * 1.4));
        prop.set_angular_velocity(prop.get_angular_velocity().add(ang_kick));
    }
    let ground_lin_damp: f32 = (-2.6 * sub_dt).exp();
    let ground_ang_damp: f32 = (-3.2 * sub_dt).exp();
    let mut v: Vec3 = prop.get_velocity();
    v.set_x(v.get_x() * ground_lin_damp);
    v.set_z(v.get_z() * ground_lin_damp);
    prop.set_velocity(v);
    prop.set_angular_velocity(prop.get_angular_velocity().scale(ground_ang_damp));
    true
}

/// Resolves exact OBB-vs-static-world mesh collisions for `prop` (and any attached child head) against buildings, walls, trees, bridge parapets, and seawalls.
///
/// # Arguments
///
/// - `&mut InteractiveProp3D` - Active knocked rigid prop.
/// - `&[SceneObject3D]` - World scene object slice.
/// - `&[MeshLodChain]` - Registered mesh library slice.
/// - `&StaticColliderGrid3D` - Static collider spatial hash grid.
/// - `bool` - Whether the static BVH/grid is dirty.
/// - `(f32, f32)` - `(restitution, friction)` surface parameters.
///
/// # Returns
///
/// - `bool` - `true` when any static wall/obstacle contact was resolved.
fn resolve_prop_static_collisions(
    prop: &mut InteractiveProp3D,
    objs_slice: &[SceneObject3D],
    meshes_slice: &[MeshLodChain],
    static_grid: &StaticColliderGrid3D,
    bvh_dirty: bool,
    surface: (f32, f32),
) -> bool {
    let (restitution, friction): (f32, f32) = surface;
    let obj_idx: usize = prop.get_object_index();
    let mut any_hit: bool = false;
    for _ in 0..3usize {
        let mut deepest_hit: Option<MeshCollisionHit3D> = World3D::query_obb_collision_from_parts(
            objs_slice,
            meshes_slice,
            static_grid,
            bvh_dirty,
            prop.world_obb(),
            Some(obj_idx),
            true,
        );
        if let Some(att_obb) = prop.attached_world_obb()
            && let Some(att_hit) = World3D::query_obb_collision_from_parts(
                objs_slice,
                meshes_slice,
                static_grid,
                bvh_dirty,
                att_obb,
                prop.get_attached_obj_index(),
                true,
            )
            && deepest_hit
                .map(|cur: MeshCollisionHit3D| att_hit.get_penetration() > cur.get_penetration())
                .unwrap_or(true)
        {
            deepest_hit = Some(att_hit);
        }
        let Some(hit) = deepest_hit else {
            break;
        };
        let mut push_n: Vec3 = hit.get_normal();
        let n_len: f32 = push_n.length();
        if n_len < 1.0e-5 {
            break;
        }
        push_n = push_n.scale(1.0 / n_len);
        let push_dist: f32 = hit.get_penetration() + 0.008;
        let next_com: Vec3 = prop.com_world().add(push_n.scale(push_dist));
        prop.set_from_com(next_com, prop.get_rotation());
        apply_prop_rigid_impulse(
            prop,
            hit.get_contact_point(),
            push_n,
            Vec3::zero(),
            restitution,
            friction,
        );
        any_hit = true;
    }
    any_hit
}

/// Syncs an interactive prop's primary and optional attached child `SceneObject3D` transforms and cached world bounds in place.
///
/// # Arguments
///
/// - `&InteractiveProp3D` - Updated interactive prop.
/// - `&mut [SceneObject3D]` - Mutable world scene object slice.
/// - `&[MeshLodChain]` - Registered mesh library slice.
fn sync_interactive_prop_scene_objects(
    prop: &InteractiveProp3D,
    objs_slice: &mut [SceneObject3D],
    meshes_slice: &[MeshLodChain],
) {
    let rot: Quat = prop.get_rotation();
    let base_pos: Vec3 = prop.get_position();
    let prop_tr: Transform3D = Transform3D::from_trs(base_pos, rot, prop.get_base_scale());
    apply_dynamic_transform_in_place(objs_slice, meshes_slice, prop.get_object_index(), prop_tr);
    if let Some(attached_idx) = prop.get_attached_obj_index() {
        let attached_pos: Vec3 = base_pos.add(rot.rotate_vec3(prop.get_attached_local_offset()));
        let attached_tr: Transform3D =
            Transform3D::from_trs(attached_pos, rot, prop.get_attached_base_scale());
        apply_dynamic_transform_in_place(objs_slice, meshes_slice, attached_idx, attached_tr);
    }
}

/// Steps rigid knockable street props (trash bins, fire hydrants, streetlamps, bollards, benches, signs) with true 3D COM rigid-body dynamics, static obstacle collision, vehicle OBB contact, prop-vs-prop collision, and 8-corner ground resting, plus crushable urban flora with zero heap allocations.
///
/// # Arguments
///
/// - `&mut CityEcosystemState3D` - Mutable city ecosystem state holding interactive props and tree anchors.
/// - `&mut [SceneObject3D]` - Mutable scene object slice.
/// - `&[MeshLodChain]` - Registered mesh library slice for local AABB updates.
/// - `&StaticColliderGrid3D` - Spatial hash grid over static world obstacles.
/// - `&mut [PointLight3D]` - Mutable scene point lights dimmed when lamps are knocked over.
/// - `&mut NiagaraSystem3D` - Active 3D particle emitter for impact bursts, geysers, and falling leaves.
/// - `InteractivePropStepCtx<'_>` - Active vehicle collider slice, simulation tick, delta seconds, static BVH dirty flag, and playable horizontal bounds.
///
/// # Returns
///
/// - `(bool, f32, f32)` - `(any_prop_changed, player_speed_drag, player_shake_impulse)`.
fn step_interactive_props(
    eco_state: &mut CityEcosystemState3D,
    objs_slice: &mut [SceneObject3D],
    meshes_slice: &[MeshLodChain],
    static_grid: &StaticColliderGrid3D,
    point_lights: &mut [PointLight3D],
    niagara: &mut NiagaraSystem3D,
    step_ctx: InteractivePropStepCtx<'_>,
) -> (bool, f32, f32) {
    let (vehicles, sim_tick, delta_secs, bvh_dirty, ground_bounds): InteractivePropStepCtx<'_> =
        step_ctx;
    if eco_state.get_interactive_props().is_empty() || delta_secs <= 1.0e-6 {
        return (false, 1.0, 0.0);
    }
    let mut player_shake_impulse: f32 = 0.0;
    let mut player_speed_drag: f32 = 1.0;
    let mut any_prop_changed: bool = false;
    let mut veh_min_x: f32 = f32::INFINITY;
    let mut veh_max_x: f32 = f32::NEG_INFINITY;
    let mut veh_min_z: f32 = f32::INFINITY;
    let mut veh_max_z: f32 = f32::NEG_INFINITY;
    for &(veh_obb, _, _) in vehicles.iter() {
        let vb: AxisAlignedBox3D = veh_obb.to_world_bounds();
        veh_min_x = veh_min_x.min(vb.get_min().get_x());
        veh_max_x = veh_max_x.max(vb.get_max().get_x());
        veh_min_z = veh_min_z.min(vb.get_min().get_z());
        veh_max_z = veh_max_z.max(vb.get_max().get_z());
    }
    let broad_pad: f32 = 2.6;
    let broad_min_x: f32 = veh_min_x - broad_pad;
    let broad_max_x: f32 = veh_max_x + broad_pad;
    let broad_min_z: f32 = veh_min_z - broad_pad;
    let broad_max_z: f32 = veh_max_z + broad_pad;
    let mut active_indices: [usize; 64] = [0; 64];
    let mut active_len: usize = 0;
    let prop_count: usize = eco_state.get_interactive_props().len();
    for prop_idx in 0..prop_count {
        let prop: &mut InteractiveProp3D = &mut eco_state.get_mut_interactive_props()[prop_idx];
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
        if prop.is_crushable_flora() {
            let prop_obb: OrientedBox3D = prop.world_obb();
            let mut hit_by_veh: Option<(Vec3, Vec3)> = None;
            if in_veh_broad {
                for &(veh_obb, veh_vel, _) in vehicles.iter() {
                    if prop_obb.intersects_oriented_box(&veh_obb) {
                        hit_by_veh = Some((veh_obb.get_center(), veh_vel));
                        break;
                    }
                }
            }
            let mut crush_now: f32 = prop.get_crush_amount();
            if let Some((veh_pos, veh_vel)) = hit_by_veh {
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
        let (mass_kg, restitution, friction, shear_speed): (f32, f32, f32, f32) =
            prop.get_prop_kind().physical_params();
        let mut wake_by_vehicle: bool = false;
        if in_veh_broad {
            let prop_obb: OrientedBox3D = prop.world_obb();
            for &(veh_obb, veh_vel, is_player) in vehicles.iter() {
                let mut hit_opt: Option<(Vec3, f32, Vec3)> =
                    prop_obb.intersect_oriented_box_3d(&veh_obb);
                if hit_opt.is_none()
                    && let Some(att_obb) = prop.attached_world_obb()
                {
                    hit_opt = att_obb.intersect_oriented_box_3d(&veh_obb);
                }
                let Some((hit_normal, hit_pen, hit_contact)) = hit_opt else {
                    continue;
                };
                let veh_speed: f32 = veh_vel.get_x().hypot(veh_vel.get_z());
                let first_knock: bool = !prop.get_knocked();
                if first_knock && veh_speed < shear_speed * 0.45 && hit_pen < 0.06 {
                    continue;
                }
                let push_n: Vec3 = if hit_normal.length_sq() > 1.0e-5 {
                    hit_normal.normalize()
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                let next_com: Vec3 = prop.com_world().add(push_n.scale(hit_pen + 0.018));
                prop.set_from_com(next_com, prop.get_rotation());
                let speed_lift: f32 = ((veh_speed - 4.5) / 26.0).clamp(0.0, 1.0) * 0.18;
                let impulse_normal: Vec3 = Vec3::new(
                    push_n.get_x(),
                    (push_n.get_y() + speed_lift).min(0.55),
                    push_n.get_z(),
                )
                .normalize();
                let effective_veh_vel: Vec3 = if veh_speed > 0.25 {
                    veh_vel.add(Vec3::new(0.0, speed_lift * veh_speed * 0.38, 0.0))
                } else {
                    push_n.scale(0.85)
                };
                let speed_rest_t: f32 = ((veh_speed - 3.5) / 14.0).clamp(0.0, 1.0);
                let hit_restitution: f32 = 0.08 + speed_rest_t * (restitution + 0.24);
                apply_prop_rigid_impulse(
                    prop,
                    hit_contact,
                    impulse_normal,
                    effective_veh_vel,
                    hit_restitution.min(0.56),
                    friction * 0.45,
                );
                prop.set_knocked(true);
                prop.set_settled(false);
                prop.set_sleep_timer_secs(0.0);
                wake_by_vehicle = true;
                if first_knock || prop.get_burst_cooldown_secs() <= 0.0 {
                    let impact_dir: Vec3 = if veh_speed > 0.5 {
                        Vec3::new(veh_vel.get_x(), 0.0, veh_vel.get_z()).normalize()
                    } else {
                        push_n
                    };
                    if first_knock {
                        emit_interactive_prop_particles(
                            niagara,
                            prop.com_world(),
                            impact_dir,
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
                            let speed_factor: f32 = (veh_speed / 24.0).clamp(0.15, 1.0);
                            let mass_ratio: f32 = mass_kg / (1550.0 + mass_kg);
                            let drag_ratio: f32 =
                                (1.0 - mass_ratio * 0.65 * speed_factor).clamp(0.92, 0.996);
                            let shake_gain: f32 =
                                (mass_ratio * 2.6 * speed_factor).clamp(0.04, 0.26);
                            player_shake_impulse = player_shake_impulse.max(shake_gain);
                            player_speed_drag = player_speed_drag.min(drag_ratio);
                        }
                    }
                    prop.set_burst_cooldown_secs(0.30);
                }
                break;
            }
        }
        if !prop.get_knocked() || (prop.get_settled() && !wake_by_vehicle) {
            continue;
        }
        let max_lin: f32 = prop.get_velocity().length();
        let max_ang: f32 = prop.get_angular_velocity().length();
        let step_disp: f32 = (max_lin + max_ang * 1.2) * delta_secs;
        let substeps: usize = ((step_disp / 0.16).ceil() as usize).clamp(1, 6);
        let sub_dt: f32 = delta_secs / (substeps as f32);
        let mut on_ground: bool = false;
        let (g_min_x, g_max_x, g_min_z, g_max_z): (f32, f32, f32, f32) = ground_bounds;
        for _ in 0..substeps {
            let mut lin_vel: Vec3 = prop.get_velocity();
            let mut ang_vel: Vec3 = prop.get_angular_velocity();
            let com_before: Vec3 = prop.com_world();
            let terrain_here: f32 = city_terrain_height(com_before.get_x(), com_before.get_z());
            let in_water: bool = terrain_here < RIVER_WATER_SURFACE_ELEV - 0.08
                && com_before.get_y() < RIVER_WATER_SURFACE_ELEV;
            let gravity_acc: f32 = if in_water { 4.2 } else { 9.81 };
            lin_vel.set_y(lin_vel.get_y() - gravity_acc * sub_dt);
            let air_drag: f32 = if in_water {
                (-3.6 * sub_dt).exp()
            } else {
                (-0.18 * sub_dt).exp()
            };
            let ang_drag: f32 = if in_water {
                (-4.2 * sub_dt).exp()
            } else {
                (-0.35 * sub_dt).exp()
            };
            lin_vel = lin_vel.scale(air_drag);
            ang_vel = ang_vel.scale(ang_drag);
            let mut next_com: Vec3 = com_before.add(lin_vel.scale(sub_dt));
            if next_com.get_x() < g_min_x + 1.2 {
                next_com.set_x(g_min_x + 1.2);
                lin_vel.set_x(lin_vel.get_x().abs() * restitution);
            } else if next_com.get_x() > g_max_x - 1.2 {
                next_com.set_x(g_max_x - 1.2);
                lin_vel.set_x(-lin_vel.get_x().abs() * restitution);
            }
            if next_com.get_z() < g_min_z + 1.2 {
                next_com.set_z(g_min_z + 1.2);
                lin_vel.set_z(lin_vel.get_z().abs() * restitution);
            } else if next_com.get_z() > g_max_z - 1.2 {
                next_com.set_z(g_max_z - 1.2);
                lin_vel.set_z(-lin_vel.get_z().abs() * restitution);
            }
            let ang_speed: f32 = ang_vel.length();
            let next_rot: Quat = if ang_speed > 1.0e-4 {
                let axis: Vec3 = ang_vel.scale(1.0 / ang_speed);
                Quat::from_axis_angle(axis, ang_speed * sub_dt)
                    .mul_quat(prop.get_rotation())
                    .normalize()
            } else {
                prop.get_rotation().normalize()
            };
            prop.set_velocity(lin_vel);
            prop.set_angular_velocity(ang_vel);
            prop.set_from_com(next_com, next_rot);
            if in_veh_broad {
                let cur_obb: OrientedBox3D = prop.world_obb();
                for &(veh_obb, veh_vel, _) in vehicles.iter() {
                    if let Some((vn, vp, vc)) = cur_obb.intersect_oriented_box_3d(&veh_obb) {
                        let lifted_com: Vec3 = prop.com_world().add(vn.scale(vp + 0.015));
                        prop.set_from_com(lifted_com, prop.get_rotation());
                        apply_prop_rigid_impulse(
                            prop,
                            vc,
                            vn,
                            veh_vel,
                            restitution,
                            friction * 0.4,
                        );
                    }
                }
            }
            let _: bool = resolve_prop_static_collisions(
                prop,
                objs_slice,
                meshes_slice,
                static_grid,
                bvh_dirty,
                (restitution, friction),
            );
            on_ground = resolve_prop_ground_contact(prop, restitution, friction, sub_dt);
            let _: bool = resolve_prop_static_collisions(
                prop,
                objs_slice,
                meshes_slice,
                static_grid,
                bvh_dirty,
                (restitution, friction),
            );
        }
        let slender_tall: bool = matches!(
            prop.get_prop_kind(),
            InteractivePropKind3D::StreetLamp
                | InteractivePropKind3D::RoadSign
                | InteractivePropKind3D::Bollard
        );
        let world_up_y: f32 = prop
            .get_rotation()
            .rotate_vec3(Vec3::new(0.0, 1.0, 0.0))
            .get_y();
        let precariously_upright: bool = slender_tall && world_up_y.abs() > 0.35;
        if on_ground && precariously_upright && prop.get_angular_velocity().length_sq() < 1.2 {
            let nudge_axis: Vec3 = Vec3::new(
                if (prop.get_object_index() & 1) == 0 {
                    1.0
                } else {
                    -1.0
                },
                0.0,
                0.45,
            )
            .normalize();
            prop.set_angular_velocity(
                prop.get_angular_velocity()
                    .add(nudge_axis.scale(2.2 * delta_secs)),
            );
        }
        let lin_speed_sq: f32 = prop.get_velocity().length_sq();
        let ang_speed_sq: f32 = prop.get_angular_velocity().length_sq();
        if on_ground && !precariously_upright && lin_speed_sq < 0.03 && ang_speed_sq < 0.05 {
            let next_sleep: f32 = prop.get_sleep_timer_secs() + delta_secs;
            prop.set_sleep_timer_secs(next_sleep);
            if next_sleep >= 0.35 {
                prop.set_velocity(Vec3::zero());
                prop.set_angular_velocity(Vec3::zero());
                prop.set_settled(true);
            }
        } else {
            prop.set_sleep_timer_secs(0.0);
        }
        sync_interactive_prop_scene_objects(prop, objs_slice, meshes_slice);
        any_prop_changed = true;
        if active_len < active_indices.len() {
            active_indices[active_len] = prop_idx;
            active_len += 1;
        }
    }
    if active_len > 0 {
        let props_slice: &mut [InteractiveProp3D] =
            eco_state.get_mut_interactive_props().as_mut_slice();
        for &act_idx in active_indices[..active_len].iter() {
            let obb_a: OrientedBox3D = props_slice[act_idx].world_obb();
            let aabb_a: AxisAlignedBox3D = obb_a.to_world_bounds();
            for other_idx in 0..prop_count {
                if other_idx == act_idx || props_slice[other_idx].is_crushable_flora() {
                    continue;
                }
                let obb_b: OrientedBox3D = props_slice[other_idx].world_obb();
                let aabb_b: AxisAlignedBox3D = obb_b.to_world_bounds();
                let overlap_aabb: bool = aabb_a.get_max().get_x() >= aabb_b.get_min().get_x()
                    && aabb_b.get_max().get_x() >= aabb_a.get_min().get_x()
                    && aabb_a.get_max().get_y() >= aabb_b.get_min().get_y()
                    && aabb_b.get_max().get_y() >= aabb_a.get_min().get_y()
                    && aabb_a.get_max().get_z() >= aabb_b.get_min().get_z()
                    && aabb_b.get_max().get_z() >= aabb_a.get_min().get_z();
                if !overlap_aabb {
                    continue;
                }
                let Some((normal_ba, pen, contact_pt)) = obb_a.intersect_oriented_box_3d(&obb_b)
                else {
                    continue;
                };
                let vel_a: Vec3 = props_slice[act_idx].get_velocity();
                let vel_b: Vec3 = props_slice[other_idx].get_velocity();
                let rel_speed: f32 = vel_a.sub(vel_b).length();
                let (mass_a, rest_a, fric_a, _): (f32, f32, f32, f32) =
                    props_slice[act_idx].get_prop_kind().physical_params();
                let (mass_b, rest_b, fric_b, shear_b): (f32, f32, f32, f32) =
                    props_slice[other_idx].get_prop_kind().physical_params();
                let b_can_move: bool = props_slice[other_idx].get_knocked()
                    || (rel_speed * (mass_a / (mass_a + mass_b)) >= shear_b * 0.55);
                if b_can_move {
                    let inv_a: f32 = 1.0 / mass_a;
                    let inv_b: f32 = 1.0 / mass_b;
                    let inv_sum: f32 = (inv_a + inv_b).max(1.0e-5);
                    let shift_a: f32 = (pen + 0.006) * (inv_a / inv_sum);
                    let shift_b: f32 = (pen + 0.006) * (inv_b / inv_sum);
                    let com_a: Vec3 = props_slice[act_idx]
                        .com_world()
                        .add(normal_ba.scale(shift_a));
                    let rot_a: Quat = props_slice[act_idx].get_rotation();
                    props_slice[act_idx].set_from_com(com_a, rot_a);
                    let com_b: Vec3 = props_slice[other_idx]
                        .com_world()
                        .sub(normal_ba.scale(shift_b));
                    let rot_b: Quat = props_slice[other_idx].get_rotation();
                    props_slice[other_idx].set_from_com(com_b, rot_b);
                    let rest_pair: f32 = rest_a.min(rest_b);
                    let fric_pair: f32 = (fric_a + fric_b) * 0.5;
                    apply_prop_rigid_impulse(
                        &mut props_slice[act_idx],
                        contact_pt,
                        normal_ba,
                        vel_b,
                        rest_pair,
                        fric_pair,
                    );
                    apply_prop_rigid_impulse(
                        &mut props_slice[other_idx],
                        contact_pt,
                        normal_ba.scale(-1.0),
                        vel_a,
                        rest_pair,
                        fric_pair,
                    );
                    props_slice[other_idx].set_knocked(true);
                    props_slice[other_idx].set_settled(false);
                    props_slice[other_idx].set_sleep_timer_secs(0.0);
                    let _: bool = resolve_prop_static_collisions(
                        &mut props_slice[other_idx],
                        objs_slice,
                        meshes_slice,
                        static_grid,
                        bvh_dirty,
                        (rest_b, fric_b),
                    );
                    let _: bool = resolve_prop_ground_contact(
                        &mut props_slice[other_idx],
                        rest_b,
                        fric_b,
                        delta_secs,
                    );
                    sync_interactive_prop_scene_objects(
                        &props_slice[other_idx],
                        objs_slice,
                        meshes_slice,
                    );
                } else {
                    let com_a: Vec3 = props_slice[act_idx]
                        .com_world()
                        .add(normal_ba.scale(pen + 0.006));
                    let rot_a: Quat = props_slice[act_idx].get_rotation();
                    props_slice[act_idx].set_from_com(com_a, rot_a);
                    apply_prop_rigid_impulse(
                        &mut props_slice[act_idx],
                        contact_pt,
                        normal_ba,
                        Vec3::zero(),
                        rest_a,
                        fric_a,
                    );
                }
                let _: bool = resolve_prop_static_collisions(
                    &mut props_slice[act_idx],
                    objs_slice,
                    meshes_slice,
                    static_grid,
                    bvh_dirty,
                    (rest_a, fric_a),
                );
                let _: bool = resolve_prop_ground_contact(
                    &mut props_slice[act_idx],
                    rest_a,
                    fric_a,
                    delta_secs,
                );
                sync_interactive_prop_scene_objects(
                    &props_slice[act_idx],
                    objs_slice,
                    meshes_slice,
                );
                any_prop_changed = true;
            }
        }
    }
    if (sim_tick & 3) == 0
        && let Some(&(player_obb, player_vel, _)) = vehicles.first()
        && player_vel.length_sq() > 4.0
        && niagara.get_active_count() < 248
    {
        let player_pos: Vec3 = player_obb.get_center();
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
                    leaf_cfg.set_start_color(Color::rgba(216, 176, 184, 225));
                    leaf_cfg.set_end_color(Color::rgba(228, 206, 212, 0));
                } else {
                    leaf_cfg.set_start_color(Color::rgba(86, 112, 56, 225));
                    leaf_cfg.set_end_color(Color::rgba(54, 76, 38, 0));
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
pub(crate) fn step_city_ecosystem(world: &mut World3D, dt_secs: f32, time_secs: f32) {
    if !world.get_city_ecosystem().get_populated() {
        return;
    }
    let dt: f32 = dt_secs.clamp(0.0, 0.1);
    let is_wet_weather: bool = world.is_wet_asphalt();
    let player_idx_opt: Option<usize> = world.vehicle_index();
    let sim_tick: u64 = world.get_sim_tick();
    let bvh_dirty: bool = world.get_bvh_dirty();
    let ground_bounds: (f32, f32, f32, f32) = world.ground_play_bounds().unwrap_or((
        CITY_GROUND_X_MIN,
        CITY_GROUND_X_MAX,
        CITY_GROUND_Z_MIN,
        CITY_GROUND_Z_MAX,
    ));
    let default_obb: OrientedBox3D =
        OrientedBox3D::from_bounds(AxisAlignedBox3D::new(Vec3::splat(-0.5), Vec3::splat(0.5)));
    let mut vehicles_buf: [(OrientedBox3D, Vec3, bool); 16] =
        [(default_obb, Vec3::zero(), false); 16];
    let mut vehicles_len: usize = 0;
    if let Some(player_idx) = player_idx_opt
        && let Some(player_obj) = world.get_objects().get(player_idx)
    {
        let player_local: AxisAlignedBox3D = world
            .get_mesh_library()
            .get(player_obj.get_mesh_id())
            .and_then(|chain: &MeshLodChain| chain.get_levels().first())
            .map(Mesh3D::get_bounds)
            .unwrap_or_else(|| {
                AxisAlignedBox3D::new(Vec3::new(-0.98, 0.0, -2.3), Vec3::new(0.98, 1.35, 2.3))
            });
        vehicles_buf[vehicles_len] = (
            player_obj.get_transform().to_oriented_box(player_local),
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
        if let Some((npc_obb, npc_vel)) = world.traffic_vehicle_obb_kinematics(slot_idx) {
            vehicles_buf[vehicles_len] = (npc_obb, npc_vel, false);
            vehicles_len += 1;
        }
    }
    let mut any_visual_updated: bool = false;
    let (prop_changed, player_speed_drag, player_shake_impulse): (bool, f32, f32) = {
        let World3D {
            city_ecosystem,
            objects,
            mesh_library,
            static_collider_grid,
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
            if pos.get_x() > 395.0 {
                pos.set_x(-345.0);
            } else if pos.get_x() < -350.0 {
                pos.set_x(390.0);
            }
            if pos.get_z() > 410.0 {
                pos.set_z(-410.0);
            } else if pos.get_z() < -410.0 {
                pos.set_z(410.0);
            }
            cloud.set_position(pos);
            let tr: Transform3D =
                Transform3D::new(pos, cloud.get_yaw_rad(), cloud.get_base_scale());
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
            static_collider_grid.as_ref(),
            point_lights.as_mut_slice(),
            niagara,
            (
                &vehicles_buf[..vehicles_len],
                sim_tick,
                dt,
                bvh_dirty,
                ground_bounds,
            ),
        )
    };
    if prop_changed {
        any_visual_updated = true;
        world.set_dynamic_bvh_dirty(true);
        world.bump_lights_revision();
    }
    if player_shake_impulse > 0.0 || player_speed_drag < 1.0 {
        world.apply_player_prop_impact_feedback(player_speed_drag, player_shake_impulse);
    }
    if any_visual_updated {
        world.bump_world_revision();
    }
}
