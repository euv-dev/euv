use super::*;

fn clip_polygon_half_plane(
    poly: &[(f32, f32)],
    edge_a: (f32, f32),
    edge_b: (f32, f32),
) -> Vec<(f32, f32)> {
    let mut output: Vec<(f32, f32)> = Vec::new();
    let count: usize = poly.len();
    if count == 0 {
        return output;
    }
    let edge_dx: f32 = edge_b.0 - edge_a.0;
    let edge_dy: f32 = edge_b.1 - edge_a.1;
    let mut prev: (f32, f32) = poly[count - 1];
    let mut prev_dist: f32 = edge_dx * (prev.1 - edge_a.1) - edge_dy * (prev.0 - edge_a.0);
    for &curr in poly.iter() {
        let curr_dist: f32 = edge_dx * (curr.1 - edge_a.1) - edge_dy * (curr.0 - edge_a.0);
        let prev_inside: bool = prev_dist >= -1.0e-6;
        let curr_inside: bool = curr_dist >= -1.0e-6;
        if curr_inside {
            if !prev_inside {
                let denom: f32 = prev_dist - curr_dist;
                if denom.abs() > 1.0e-9 {
                    let frac: f32 = prev_dist / denom;
                    output.push((
                        prev.0 + (curr.0 - prev.0) * frac,
                        prev.1 + (curr.1 - prev.1) * frac,
                    ));
                }
            }
            output.push(curr);
        } else if prev_inside {
            let denom: f32 = prev_dist - curr_dist;
            if denom.abs() > 1.0e-9 {
                let frac: f32 = prev_dist / denom;
                output.push((
                    prev.0 + (curr.0 - prev.0) * frac,
                    prev.1 + (curr.1 - prev.1) * frac,
                ));
            }
        }
        prev = curr;
        prev_dist = curr_dist;
    }
    output
}

fn triangle_overlap_area_2d(tri_a: [(f32, f32); 3], tri_b: [(f32, f32); 3]) -> f32 {
    let cross_a: f32 = (tri_a[1].0 - tri_a[0].0) * (tri_a[2].1 - tri_a[0].1)
        - (tri_a[1].1 - tri_a[0].1) * (tri_a[2].0 - tri_a[0].0);
    let ccw_a: [(f32, f32); 3] = if cross_a >= 0.0 {
        tri_a
    } else {
        [tri_a[0], tri_a[2], tri_a[1]]
    };
    let mut poly: Vec<(f32, f32)> = vec![tri_b[0], tri_b[1], tri_b[2]];
    for edge_idx in 0..3usize {
        let edge_a: (f32, f32) = ccw_a[edge_idx];
        let edge_b: (f32, f32) = ccw_a[(edge_idx + 1) % 3];
        poly = clip_polygon_half_plane(&poly, edge_a, edge_b);
        if poly.len() < 3 {
            return 0.0;
        }
    }
    let mut doubled_area: f32 = 0.0;
    for vert_idx in 0..poly.len() {
        let pt_a: (f32, f32) = poly[vert_idx];
        let pt_b: (f32, f32) = poly[(vert_idx + 1) % poly.len()];
        doubled_area += pt_a.0 * pt_b.1 - pt_b.0 * pt_a.1;
    }
    doubled_area.abs() * 0.5
}

fn find_coplanar_overlaps(mesh: &Mesh3D, min_clearance: f32) -> Vec<String> {
    let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
    let tris: &[[u32; 3]] = mesh.get_indices().as_slice();
    let tri_mats: &[u16] = mesh.get_tri_materials().as_slice();
    let mut records: Vec<(Vec3, Vec3, Vec3, Vec3, Vec3, Vec3, u16)> =
        Vec::with_capacity(tris.len());
    for (tri_idx, &[idx_0, idx_1, idx_2]) in tris.iter().enumerate() {
        let pos_0: Vec3 = verts[idx_0 as usize].get_position();
        let pos_1: Vec3 = verts[idx_1 as usize].get_position();
        let pos_2: Vec3 = verts[idx_2 as usize].get_position();
        let raw_normal: Vec3 = pos_1.sub(pos_0).cross(pos_2.sub(pos_0));
        if raw_normal.length_sq() <= 1.0e-12 {
            continue;
        }
        let unit_normal: Vec3 = raw_normal.normalize();
        let min_pt: Vec3 = Vec3::new(
            pos_0.get_x().min(pos_1.get_x()).min(pos_2.get_x()),
            pos_0.get_y().min(pos_1.get_y()).min(pos_2.get_y()),
            pos_0.get_z().min(pos_1.get_z()).min(pos_2.get_z()),
        );
        let max_pt: Vec3 = Vec3::new(
            pos_0.get_x().max(pos_1.get_x()).max(pos_2.get_x()),
            pos_0.get_y().max(pos_1.get_y()).max(pos_2.get_y()),
            pos_0.get_z().max(pos_1.get_z()).max(pos_2.get_z()),
        );
        let mat_slot: u16 = tri_mats.get(tri_idx).copied().unwrap_or(0);
        records.push((pos_0, pos_1, pos_2, unit_normal, min_pt, max_pt, mat_slot));
    }
    let mut findings: Vec<String> = Vec::new();
    for first_idx in 0..records.len() {
        let (a0, a1, a2, norm_a, min_a, max_a, mat_a): (Vec3, Vec3, Vec3, Vec3, Vec3, Vec3, u16) =
            records[first_idx];
        let ref_vec: Vec3 = if norm_a.get_y().abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u_axis: Vec3 = ref_vec.cross(norm_a).normalize();
        let v_axis: Vec3 = norm_a.cross(u_axis);
        let tri_a_2d: [(f32, f32); 3] = [
            (0.0, 0.0),
            (a1.sub(a0).dot(u_axis), a1.sub(a0).dot(v_axis)),
            (a2.sub(a0).dot(u_axis), a2.sub(a0).dot(v_axis)),
        ];
        for (second_idx, &(b0, b1, b2, norm_b, min_b, max_b, mat_b)) in
            records.iter().enumerate().skip(first_idx + 1)
        {
            if max_a.get_x() + min_clearance < min_b.get_x()
                || max_b.get_x() + min_clearance < min_a.get_x()
                || max_a.get_y() + min_clearance < min_b.get_y()
                || max_b.get_y() + min_clearance < min_a.get_y()
                || max_a.get_z() + min_clearance < min_b.get_z()
                || max_b.get_z() + min_clearance < min_a.get_z()
            {
                continue;
            }
            let normal_dot: f32 = norm_a.dot(norm_b);
            if normal_dot.abs() < 0.995 {
                continue;
            }
            let dist_0: f32 = b0.sub(a0).dot(norm_a).abs();
            let dist_1: f32 = b1.sub(a0).dot(norm_a).abs();
            let dist_2: f32 = b2.sub(a0).dot(norm_a).abs();
            let min_sep: f32 = dist_0.min(dist_1).min(dist_2);
            if min_sep >= min_clearance {
                continue;
            }
            let tri_b_2d: [(f32, f32); 3] = [
                (b0.sub(a0).dot(u_axis), b0.sub(a0).dot(v_axis)),
                (b1.sub(a0).dot(u_axis), b1.sub(a0).dot(v_axis)),
                (b2.sub(a0).dot(u_axis), b2.sub(a0).dot(v_axis)),
            ];
            let overlap_area: f32 = triangle_overlap_area_2d(tri_a_2d, tri_b_2d);
            if overlap_area > 1.0e-5 {
                let facing: &str = if normal_dot > 0.0 { "SAME" } else { "OPP" };
                findings.push(format!(
                    "tri({first_idx},{second_idx}) {facing} mat({mat_a},{mat_b}) sep={min_sep:.5} area={overlap_area:.5}"
                ));
            }
        }
    }
    findings
}

#[test]
fn all_six_building_archetypes_have_zero_coplanar_overlaps() {
    let base_mat: PbrMaterial = PbrMaterial::default();
    let archetypes: [(&str, Mesh3D); 6] = [
        (
            "art_deco",
            Mesh3D::building_art_deco_tower("art_deco", base_mat),
        ),
        (
            "chamfered",
            Mesh3D::building_chamfered_glass_tower("chamfered", base_mat),
        ),
        (
            "twisted",
            Mesh3D::building_twisted_spire_tower("twisted", base_mat),
        ),
        (
            "cantilever",
            Mesh3D::building_cantilever_tech_tower("cantilever", base_mat),
        ),
        (
            "cylindrical",
            Mesh3D::building_cylindrical_landmark("cylindrical", base_mat),
        ),
        (
            "boutique",
            Mesh3D::building_boutique_podium_block("boutique", base_mat),
        ),
    ];
    for (label, mesh) in archetypes.iter() {
        assert!(mesh.get_is_closed(), "{label} must remain a closed solid");
        let bounds: AxisAlignedBox3D = mesh.get_bounds();
        assert!(
            bounds.get_min().get_x() >= -0.501 && bounds.get_max().get_x() <= 0.501,
            "{label} X bounds out of unit footprint"
        );
        assert!(
            bounds.get_min().get_y() >= -0.001 && bounds.get_max().get_y() <= 1.001,
            "{label} Y bounds out of unit height"
        );
        assert!(
            bounds.get_min().get_z() >= -0.501 && bounds.get_max().get_z() <= 0.501,
            "{label} Z bounds out of unit footprint"
        );
        let findings: Vec<String> = find_coplanar_overlaps(mesh, 0.0115);
        assert!(
            findings.is_empty(),
            "{label} must have zero coplanar or near-coplanar overlaps (<0.0115), found {}: {:?}",
            findings.len(),
            &findings[..findings.len().min(8)]
        );
    }
}

#[test]
fn open_world_city_buildings_have_disjoint_footprints() {
    let world: World3D = World3D::create_open_world_city();
    let objects: &[SceneObject3D] = world.get_objects().as_slice();
    let mut buildings: Vec<(&str, AxisAlignedBox3D)> = Vec::new();
    for obj in objects.iter() {
        let name: &str = obj.get_name();
        if name.starts_with("tower_")
            || name.starts_with("landmark_tower_")
            || name.starts_with("skyline_")
            || name.starts_with("rim_tower_")
        {
            buildings.push((name, obj.get_world_bounds()));
        }
    }
    assert!(buildings.len() >= 40);
    for first_idx in 0..buildings.len() {
        let (name_a, bounds_a): (&str, AxisAlignedBox3D) = buildings[first_idx];
        for &(name_b, bounds_b) in buildings.iter().skip(first_idx + 1) {
            let overlap_x: f32 = bounds_a.get_max().get_x().min(bounds_b.get_max().get_x())
                - bounds_a.get_min().get_x().max(bounds_b.get_min().get_x());
            let overlap_z: f32 = bounds_a.get_max().get_z().min(bounds_b.get_max().get_z())
                - bounds_a.get_min().get_z().max(bounds_b.get_min().get_z());
            assert!(
                !(overlap_x > 0.01 && overlap_z > 0.01),
                "city buildings {name_a} and {name_b} overlap in XZ ({overlap_x:.3} x {overlap_z:.3})"
            );
        }
    }
}

#[test]
fn all_five_gpu_world3d_shaders_use_continuous_wall_tangent_and_toksvig_aa() {
    let glsl_shared: &str = include_str!("../../src/platform/backend/const.rs");
    for &(name, alias_src) in [
        ("webgl2", include_str!("../../src/platform/web/const.rs")),
        (
            "linux_gles3",
            include_str!("../../src/platform/linux/const.rs"),
        ),
        (
            "android_gles3",
            include_str!("../../src/platform/android/const.rs"),
        ),
    ]
    .iter()
    {
        assert!(
            alias_src.contains("GLSL_ES3_SCENE_3D_MESH_FRAG"),
            "{name} must bind canonical GLSL_ES3_SCENE_3D_MESH_FRAG"
        );
    }
    let shaders: [(&str, &str); 3] = [
        ("metal", MSL_GPU_SCENE_SHADER),
        ("glsl_es300_shared", glsl_shared),
        (
            "windows_d3d11",
            include_str!("../../src/platform/windows/const.rs"),
        ),
    ];
    for &(backend_name, source) in shaders.iter() {
        assert!(
            source.contains("wall_tan"),
            "{backend_name} World3d facade shader must compute continuous wall_tan"
        );
        assert!(
            source.contains("toksvig_r"),
            "{backend_name} World3d facade shader must apply Toksvig specular roughness AA"
        );
        assert!(
            source.contains("euv_box_pulse"),
            "{backend_name} World3d facade shader must analytically box-filter window pulses"
        );
        assert!(
            !source.contains("(abs(norm.x) > abs(norm.z))"),
            "{backend_name} World3d facade shader must not contain legacy 45-degree axis flip"
        );
        assert!(
            !source.contains("(abs(o_rad.x) >= abs(o_rad.y))"),
            "{backend_name} World3d reflection shader must not contain legacy axis flip"
        );
    }
}

#[test]
fn cpu_renderer3d_chamfered_and_cylindrical_facades_remain_shimmer_free_under_micro_yaw() {
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let eye: Vec3 = Vec3::new(1.0, 8.5, -40.0);
    let base_target: Vec3 = Vec3::new(-23.0, 16.0, -60.0);
    let base_dir: Vec3 = base_target.sub(eye);
    let yaw_steps: [f32; 3] = [0.0, 0.0004, 0.0008];
    let mut frames: Vec<Vec<u8>> = Vec::with_capacity(3);
    for &yaw_offset in yaw_steps.iter() {
        let (sin_y, cos_y): (f32, f32) = yaw_offset.sin_cos();
        let rotated_dir: Vec3 = Vec3::new(
            base_dir.get_x() * cos_y - base_dir.get_z() * sin_y,
            base_dir.get_y(),
            base_dir.get_x() * sin_y + base_dir.get_z() * cos_y,
        );
        let cam: &mut Camera3D = world.get_mut_camera();
        cam.set_position(eye);
        cam.look_at(eye.add(rotated_dir));
        let pixels: Vec<u8> = renderer
            .render_world_rgba(&mut world, 240, 135, &quality)
            .to_vec();
        frames.push(pixels);
    }
    let pixel_count: usize = frames[0].len() / 4;
    let mut severe_osc_pixels: usize = 0;
    for px_idx in 0..pixel_count {
        let base: usize = px_idx * 4;
        let luma_0: f32 = 0.2126 * (frames[0][base] as f32)
            + 0.7152 * (frames[0][base + 1] as f32)
            + 0.0722 * (frames[0][base + 2] as f32);
        let luma_1: f32 = 0.2126 * (frames[1][base] as f32)
            + 0.7152 * (frames[1][base + 1] as f32)
            + 0.0722 * (frames[1][base + 2] as f32);
        let luma_2: f32 = 0.2126 * (frames[2][base] as f32)
            + 0.7152 * (frames[2][base + 1] as f32)
            + 0.0722 * (frames[2][base + 2] as f32);
        let delta_01: f32 = luma_1 - luma_0;
        let delta_12: f32 = luma_2 - luma_1;
        if delta_01 * delta_12 < 0.0 && delta_01.abs().min(delta_12.abs()) > 42.0 {
            severe_osc_pixels += 1;
        }
    }
    let severe_ratio: f32 = (severe_osc_pixels as f32) / (pixel_count as f32);
    assert!(
        severe_ratio < 0.002,
        "CPU Renderer3D micro-yaw on chamfered/cylindrical facades had too many severe shimmer pixels: {severe_osc_pixels}/{pixel_count} ({:.4}%)",
        severe_ratio * 100.0
    );
}
