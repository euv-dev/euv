use super::*;

fn quantize_pos(p: Vec3) -> (i64, i64, i64) {
    let scale: f32 = 10_000.0;
    (
        (p.get_x() * scale).round() as i64,
        (p.get_y() * scale).round() as i64,
        (p.get_z() * scale).round() as i64,
    )
}

fn mesh_radius_spread(mesh: &Mesh3D) -> f32 {
    let mut rmin: f32 = f32::INFINITY;
    let mut rmax: f32 = 0.0;
    for v in mesh.get_vertices().iter() {
        let d: f32 = v.get_position().length();
        rmin = rmin.min(d);
        rmax = rmax.max(d);
    }
    rmax - rmin
}

fn signed_mesh_volume(mesh: &Mesh3D) -> f32 {
    let verts: &[Vertex3D] = mesh.get_vertices();
    let mut vol6: f32 = 0.0;
    for tri in mesh.get_indices().iter() {
        let p0: Vec3 = verts[tri[0] as usize].get_position();
        let p1: Vec3 = verts[tri[1] as usize].get_position();
        let p2: Vec3 = verts[tri[2] as usize].get_position();
        vol6 += p0.dot(p1.cross(p2));
    }
    vol6 / 6.0
}

fn assert_mesh_geometry_valid(mesh: &Mesh3D, label: &str, expect_watertight_closed: bool) {
    let verts: &[Vertex3D] = mesh.get_vertices();
    let tris: &[[u32; 3]] = mesh.get_indices();
    assert!(!verts.is_empty(), "{label}: vertices empty");
    assert!(!tris.is_empty(), "{label}: indices empty");
    assert!(!mesh.get_meshlets().is_empty(), "{label}: meshlets empty");
    for (idx, v) in verts.iter().enumerate() {
        let p: Vec3 = v.get_position();
        let n: Vec3 = v.get_normal();
        let t: [f32; 4] = v.get_tangent();
        let uv0: [f32; 2] = v.get_uv0();
        let uv1: [f32; 2] = v.get_uv1();
        assert!(
            p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite(),
            "{label}: non-finite position at vertex {idx}"
        );
        assert!(
            n.get_x().is_finite() && n.get_y().is_finite() && n.get_z().is_finite(),
            "{label}: non-finite normal at vertex {idx}"
        );
        let nlen: f32 = n.length();
        assert!(
            (nlen - 1.0).abs() < 2e-2,
            "{label}: non-unit normal len={nlen} at vertex {idx}"
        );
        assert!(
            uv0[0].is_finite() && uv0[1].is_finite() && uv1[0].is_finite() && uv1[1].is_finite(),
            "{label}: non-finite UVs at vertex {idx}"
        );
        let tvec: Vec3 = Vec3::new(t[0], t[1], t[2]);
        assert!(
            tvec.length().is_finite() && (tvec.length() - 1.0).abs() < 2e-2,
            "{label}: non-unit tangent at vertex {idx}"
        );
        assert!(
            t[3] == 1.0 || t[3] == -1.0,
            "{label}: invalid tangent handedness {} at vertex {idx}",
            t[3]
        );
    }
    let mut pos_half_edges: HashMap<[i64; 6], u32> = HashMap::with_capacity(tris.len() * 3);
    for (ti, tri) in tris.iter().enumerate() {
        let (i0, i1, i2): (usize, usize, usize) =
            (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        assert!(
            i0 < verts.len() && i1 < verts.len() && i2 < verts.len(),
            "{label}: out-of-bounds triangle {ti}"
        );
        assert!(
            i0 != i1 && i1 != i2 && i2 != i0,
            "{label}: degenerate index triangle {ti}"
        );
        let q0: (i64, i64, i64) = quantize_pos(verts[i0].get_position());
        let q1: (i64, i64, i64) = quantize_pos(verts[i1].get_position());
        let q2: (i64, i64, i64) = quantize_pos(verts[i2].get_position());
        if q0 == q1 || q1 == q2 || q2 == q0 {
            continue;
        }
        for &(a, b) in &[(q0, q1), (q1, q2), (q2, q0)] {
            let key: [i64; 6] = [a.0, a.1, a.2, b.0, b.1, b.2];
            let entry: &mut u32 = pos_half_edges.entry(key).or_insert(0);
            *entry += 1;
        }
    }
    if expect_watertight_closed {
        assert!(mesh.get_is_closed(), "{label}: expected is_closed == true");
        let mut unmatched: usize = 0;
        for (&k, &cnt) in pos_half_edges.iter() {
            let rev: [i64; 6] = [k[3], k[4], k[5], k[0], k[1], k[2]];
            let opp: u32 = pos_half_edges.get(&rev).copied().unwrap_or(0);
            if opp != cnt {
                unmatched += 1;
            }
        }
        assert_eq!(
            unmatched, 0,
            "{label}: expected watertight closed manifold with 0 unmatched half-edges"
        );
        let vol: f32 = signed_mesh_volume(mesh);
        assert!(
            vol > 0.0,
            "{label}: expected positive outward-wound signed volume, got {vol}"
        );
    }
}

#[test]
fn test_all_primitives_watertight_normals_and_uvs() {
    let sp: Mesh3D = MeshPrimitives3D::uv_sphere(1.5, 16, 24);
    assert_mesh_geometry_valid(&sp, "uv_sphere", true);
    let ico: Mesh3D = MeshPrimitives3D::icosphere(1.2, 2);
    assert_mesh_geometry_valid(&ico, "icosphere", true);
    assert_eq!(ico.get_indices().len(), 320);
    let cap: Mesh3D = capsule(0.6, 1.4, 16);
    assert_mesh_geometry_valid(&cap, "capsule", true);
    let cyl_capped: Mesh3D = cylinder(0.8, 0.5, 2.0, 16, true);
    assert_mesh_geometry_valid(&cyl_capped, "cylinder_capped", true);
    let cyl_open: Mesh3D = cylinder(0.8, 0.8, 2.0, 16, false);
    assert_mesh_geometry_valid(&cyl_open, "cylinder_open", false);
    assert!(!cyl_open.get_is_closed());
    let cn: Mesh3D = cone(0.9, 1.8, 18);
    assert_mesh_geometry_valid(&cn, "cone", true);
    let tor: Mesh3D = torus(1.4, 0.4, 24, 14);
    assert_mesh_geometry_valid(&tor, "torus", true);
    let rbox: Mesh3D = rounded_box(Vec3::new(2.0, 1.4, 1.0), 0.25, 3);
    assert_mesh_geometry_valid(&rbox, "rounded_box", true);
    let dome: Mesh3D = MeshPrimitives3D::geodesic_dome(2.0, 2);
    assert_mesh_geometry_valid(&dome, "geodesic_dome", true);
    let hex_prism: Mesh3D = MeshPrimitives3D::prism(6, 1.0, 2.0);
    assert_mesh_geometry_valid(&hex_prism, "prism", true);
    let grid: Mesh3D = MeshPrimitives3D::plane_grid(10.0, 8.0, 6, 4);
    assert_mesh_geometry_valid(&grid, "plane_grid", false);
    assert_eq!(grid.get_indices().len(), 48);
    let expected_sphere_vol: f32 = (4.0 / 3.0) * PI * 1.5_f32.powi(3);
    let actual_sphere_vol: f32 = signed_mesh_volume(&sp);
    assert!(
        (actual_sphere_vol - expected_sphere_vol).abs() / expected_sphere_vol < 0.06,
        "uv_sphere volume mismatch: {actual_sphere_vol} vs {expected_sphere_vol}"
    );
}

#[test]
fn test_splines_bishop_frames_and_operations() {
    let open_cr: Spline3D = Spline3D::catmull_rom(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.5, 1.0, 2.0),
            Vec3::new(3.0, 0.5, 4.0),
            Vec3::new(4.5, 2.0, 5.5),
        ],
        false,
    );
    assert!(open_cr.get_total_length() > 5.0);
    let mid_p: Vec3 = open_cr.sample_by_arc_length(open_cr.get_total_length() * 0.5);
    assert!(mid_p.get_x().is_finite() && mid_p.get_y().is_finite() && mid_p.get_z().is_finite());
    let frames: Vec<SplineFrame3D> = open_cr.sample_bishop_frames(20);
    assert_eq!(frames.len(), 20);
    for frame in frames.iter() {
        let t: Vec3 = frame.get_tangent();
        let n: Vec3 = frame.get_normal();
        let b: Vec3 = frame.get_binormal();
        assert!((t.length() - 1.0).abs() < 1e-3);
        assert!((n.length() - 1.0).abs() < 1e-3);
        assert!((b.length() - 1.0).abs() < 1e-3);
        assert!(t.dot(n).abs() < 1e-3);
        assert!(t.dot(b).abs() < 1e-3);
        assert!(n.dot(b).abs() < 1e-3);
        assert!(t.cross(n).dot(b) > 0.99);
    }
    let bez: Spline3D = Spline3D::cubic_bezier(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 1.0),
            Vec3::new(2.0, 2.0, 3.0),
            Vec3::new(2.0, 0.0, 4.0),
        ],
        false,
    );
    assert!(bez.sample_point(0.0).sub(Vec3::zero()).length() < 1e-4);
    assert!(bez.sample_point(1.0).sub(Vec3::new(2.0, 0.0, 4.0)).length() < 1e-4);
    let closed_loop: Spline3D = Spline3D::catmull_rom(
        vec![
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 0.5, 2.0),
            Vec3::new(-2.0, 0.0, 0.0),
            Vec3::new(0.0, -0.5, -2.0),
        ],
        true,
    );
    let l_shape: Vec<Vec2> = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(2.0, 0.0),
        Vec2::new(2.0, 0.7),
        Vec2::new(0.7, 0.7),
        Vec2::new(0.7, 2.0),
        Vec2::new(0.0, 2.0),
    ];
    let ear_tris: Vec<[usize; 3]> = triangulate_polygon_2d(&l_shape);
    assert_eq!(ear_tris.len(), 4);
    let extruded_sharp: Mesh3D = extrude_profile(&l_shape, 1.2, 0.0, 0);
    assert_mesh_geometry_valid(&extruded_sharp, "extrude_sharp_l", true);
    let extruded_bevel: Mesh3D = extrude_profile(&l_shape, 1.5, 0.12, 2);
    assert_mesh_geometry_valid(&extruded_bevel, "extrude_bevel_l", true);
    let vase_profile: Vec<Vec2> = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(0.6, 0.0),
        Vec2::new(0.9, 0.6),
        Vec2::new(0.45, 1.3),
        Vec2::new(0.7, 1.8),
        Vec2::new(0.0, 1.8),
    ];
    let lathed: Mesh3D = lathe_revolve(&vase_profile, 20, TAU);
    assert_mesh_geometry_valid(&lathed, "lathe_closed_vase", true);
    let partial_lathe: Mesh3D = lathe_revolve(&vase_profile, 12, PI);
    assert_mesh_geometry_valid(&partial_lathe, "lathe_partial", false);
    let circle_prof: Vec<Vec2> = vec![
        Vec2::new(0.3, 0.0),
        Vec2::new(0.21, 0.21),
        Vec2::new(0.0, 0.3),
        Vec2::new(-0.21, 0.21),
        Vec2::new(-0.3, 0.0),
        Vec2::new(-0.21, -0.21),
        Vec2::new(0.0, -0.3),
        Vec2::new(0.21, -0.21),
    ];
    let swept_open: Mesh3D = sweep_along_spline(&circle_prof, &open_cr, 18, &[1.0, 0.7, 0.4]);
    assert_mesh_geometry_valid(&swept_open, "sweep_open", true);
    let swept_closed: Mesh3D = sweep_along_spline(&circle_prof, &closed_loop, 24, &[1.0]);
    assert_mesh_geometry_valid(&swept_closed, "sweep_closed", true);
    let ring0: Vec<Vec3> = vec![
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
    ];
    let ring1: Vec<Vec3> = (0..8)
        .map(|i: usize| {
            let a: f32 = ((i as f32) / 8.0) * TAU;
            Vec3::new(1.4 * a.cos(), 1.5, 1.4 * a.sin())
        })
        .collect();
    let ring2: Vec<Vec3> = (0..6)
        .map(|i: usize| {
            let a: f32 = ((i as f32) / 6.0) * TAU;
            Vec3::new(0.7 * a.cos(), 3.0, 0.7 * a.sin())
        })
        .collect();
    let lofted: Mesh3D = Spline3D::loft_profiles(&[ring0, ring1, ring2], false);
    assert_mesh_geometry_valid(&lofted, "loft_open", true);
}

#[test]
fn test_catmull_clark_and_loop_subdivision() {
    let cube: Mesh3D =
        Mesh3D::box_mesh("subdiv_cube", 2.0, 2.0, 2.0, false, PbrMaterial::default());
    let cc1: Mesh3D = MeshPrimitives3D::subdivide_catmull_clark(&cube, 1);
    let cc2: Mesh3D = MeshPrimitives3D::subdivide_catmull_clark(&cube, 2);
    assert_mesh_geometry_valid(&cc1, "catmull_clark_l1", true);
    assert_mesh_geometry_valid(&cc2, "catmull_clark_l2", true);
    assert_eq!(cc1.get_indices().len(), 48);
    assert_eq!(cc2.get_indices().len(), 192);
    let spread1: f32 = mesh_radius_spread(&cc1);
    let spread2: f32 = mesh_radius_spread(&cc2);
    assert!(
        spread2 < spread1,
        "Catmull-Clark should converge smoothly toward spherical limit: {spread2} vs {spread1}"
    );
    let ico0: Mesh3D = MeshPrimitives3D::icosphere(1.0, 0);
    assert_eq!(ico0.get_indices().len(), 20);
    let loop1: Mesh3D = MeshPrimitives3D::subdivide_loop(&ico0, 1);
    let loop2: Mesh3D = MeshPrimitives3D::subdivide_loop(&ico0, 2);
    assert_mesh_geometry_valid(&loop1, "loop_l1", true);
    assert_mesh_geometry_valid(&loop2, "loop_l2", true);
    assert_eq!(loop1.get_indices().len(), 80);
    assert_eq!(loop2.get_indices().len(), 320);
    let open_grid: Mesh3D = MeshPrimitives3D::plane_grid(4.0, 4.0, 2, 2);
    let loop_open: Mesh3D = MeshPrimitives3D::subdivide_loop(&open_grid, 1);
    assert_mesh_geometry_valid(&loop_open, "loop_open_grid", false);
    assert_eq!(
        loop_open.get_indices().len(),
        open_grid.get_indices().len() * 4
    );
    assert!((loop_open.get_bounds().get_min().get_x() - (-2.0)).abs() < 1e-4);
    assert!((loop_open.get_bounds().get_max().get_x() - 2.0).abs() < 1e-4);
}

#[test]
fn test_terrain_erosion_stability_and_height_parity() {
    let mut cfg: TerrainConfig = TerrainConfig::alpine(777);
    cfg.set_grid_x(33);
    cfg.set_grid_z(33);
    cfg.set_hydraulic_droplets(600);
    cfg.set_thermal_iterations(6);
    let terrain_a: HeightfieldTerrain = HeightfieldTerrain::generate(&cfg);
    let terrain_b: HeightfieldTerrain = HeightfieldTerrain::generate(&cfg);
    assert_eq!(terrain_a.get_heights(), terrain_b.get_heights());
    assert!(terrain_a.get_min_height().is_finite());
    assert!(terrain_a.get_max_height().is_finite());
    assert!(terrain_a.get_max_height() >= terrain_a.get_min_height());
    for &h in terrain_a.get_heights().iter() {
        assert!(h.is_finite());
    }
    for &sw in terrain_a.get_splat_weights().iter() {
        let sum: f32 = sw[0] + sw[1] + sw[2] + sw[3];
        assert!((sum - 1.0).abs() < 1e-3);
    }
    let mesh: Mesh3D = terrain_a.to_mesh3d("alpine_test", PbrMaterial::default());
    assert_mesh_geometry_valid(&mesh, "terrain_alpine", false);
    for v in mesh.get_vertices().iter() {
        let p: Vec3 = v.get_position();
        let sampled_h: f32 = terrain_a.sample_height(p.get_x(), p.get_z());
        assert!(
            (sampled_h - p.get_y()).abs() < 1e-3,
            "sample_height mismatch: {sampled_h} vs {}",
            p.get_y()
        );
        let sampled_n: Vec3 = terrain_a.sample_normal(p.get_x(), p.get_z());
        assert!((sampled_n.length() - 1.0).abs() < 1e-3);
        assert!(sampled_n.get_y() > 0.0);
    }
    for preset in [
        TerrainConfig::canyon(11),
        TerrainConfig::archipelago(22),
        TerrainConfig::terraced(33),
    ] {
        let mut small: TerrainConfig = preset;
        small.set_grid_x(17);
        small.set_grid_z(17);
        small.set_hydraulic_droplets(120);
        small.set_thermal_iterations(3);
        let t: HeightfieldTerrain = HeightfieldTerrain::generate(&small);
        let m: Mesh3D = t.to_mesh3d("preset_terrain", PbrMaterial::default());
        assert_mesh_geometry_valid(&m, "terrain_preset", false);
    }
}

#[test]
fn test_foliage_lsystem_determinism_and_species() {
    let oak_cfg: ProceduralTreeConfig = ProceduralTreeConfig::oak();
    let oak_a: ProceduralTreeResult =
        ProceduralTreeConfig::generate_procedural_tree(&oak_cfg, 12345);
    let oak_b: ProceduralTreeResult =
        ProceduralTreeConfig::generate_procedural_tree(&oak_cfg, 12345);
    let oak_c: ProceduralTreeResult =
        ProceduralTreeConfig::generate_procedural_tree(&oak_cfg, 99999);
    assert_eq!(
        oak_a.get_branch_segment_count(),
        oak_b.get_branch_segment_count()
    );
    assert_eq!(
        oak_a.get_leaf_cluster_count(),
        oak_b.get_leaf_cluster_count()
    );
    assert_eq!(
        oak_a.get_combined_mesh().get_vertices(),
        oak_b.get_combined_mesh().get_vertices()
    );
    assert_ne!(
        oak_a.get_combined_mesh().get_vertices(),
        oak_c.get_combined_mesh().get_vertices()
    );
    for (label, cfg) in [
        ("pine", ProceduralTreeConfig::pine()),
        ("oak", ProceduralTreeConfig::oak()),
        ("palm", ProceduralTreeConfig::palm()),
        ("willow", ProceduralTreeConfig::weeping_willow()),
    ] {
        let res: ProceduralTreeResult = ProceduralTreeConfig::generate_procedural_tree(&cfg, 2026);
        assert!(res.get_branch_segment_count() > 0, "{label}: no branches");
        assert!(res.get_leaf_cluster_count() > 0, "{label}: no leaves");
        assert_mesh_geometry_valid(res.get_branch_mesh(), label, false);
        assert_mesh_geometry_valid(res.get_foliage_mesh(), label, false);
        assert_mesh_geometry_valid(res.get_combined_mesh(), label, false);
    }
}

#[test]
fn test_sdf_csg_marching_cubes_subtract_and_smooth_union() {
    let carved: SdfNode = SdfNode::box_shape(Vec3::splat(1.0)).subtract(SdfNode::sphere(0.85));
    assert!(carved.evaluate(Vec3::zero()) > 0.5);
    assert!(carved.evaluate(Vec3::splat(0.82)) < 0.0);
    let bounds: AxisAlignedBox3D = AxisAlignedBox3D::new(Vec3::splat(-1.5), Vec3::splat(1.5));
    let carved_mesh: Mesh3D = SdfNode::marching_cubes_to_mesh(&carved, bounds, [22, 22, 22]);
    assert_mesh_geometry_valid(&carved_mesh, "sdf_subtract_box_sphere", true);
    for v in carved_mesh.get_vertices().iter() {
        let d: f32 = carved.evaluate(v.get_position());
        assert!(
            d.abs() < 0.06,
            "Marching cubes vertex too far from isosurface: d={d}"
        );
    }
    let metaballs: SdfNode = SdfNode::sphere(0.7)
        .translate(Vec3::new(-0.55, 0.0, 0.0))
        .smooth_union(
            SdfNode::sphere(0.7).translate(Vec3::new(0.55, 0.0, 0.0)),
            0.4,
        );
    assert!(metaballs.evaluate(Vec3::zero()) < 0.0);
    let meta_mesh: Mesh3D = SdfNode::marching_cubes_to_mesh(&metaballs, bounds, [20, 20, 20]);
    assert_mesh_geometry_valid(&meta_mesh, "sdf_smooth_union", true);
    let complex: SdfNode = SdfNode::rounded_box(Vec3::new(0.8, 0.6, 0.8), 0.12)
        .intersect(SdfNode::cylinder(0.95, 0.7))
        .smooth_subtract(SdfNode::torus(0.5, 0.18).rotate(Quat::identity()), 0.08)
        .smooth_intersect(
            SdfNode::capsule(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 1.2),
            0.05,
        )
        .union(SdfNode::cone(0.4, 0.8).translate(Vec3::new(0.0, 0.9, 0.0)))
        .mirror([true, false, false])
        .repeat_finite(Vec3::splat(4.0), [1, 0, 0])
        .twist(0.2)
        .bend(0.1)
        .scale(1.05)
        .shell(0.08)
        .displace(0.02, 4.0)
        .intersect(SdfNode::plane(Vec3::new(0.0, -1.0, 0.0), 2.0));
    let sample_d: f32 = complex.evaluate(Vec3::new(0.1, 0.2, 0.3));
    assert!(sample_d.is_finite());
    let grad: Vec3 = complex.gradient(Vec3::new(0.1, 0.2, 0.3), 1e-3);
    assert!((grad.length() - 1.0).abs() < 1e-3);
}

#[test]
fn test_mesh_ops_qem_decimation_lod_and_transforms() {
    let ico: Mesh3D = MeshPrimitives3D::icosphere(1.0, 3);
    let orig_tris: usize = ico.get_indices().len();
    assert_eq!(orig_tris, 1280);
    let dec50: Mesh3D = MeshPrimitives3D::decimate_mesh(&ico, 0.5);
    assert_mesh_geometry_valid(&dec50, "qem_decimate_50", true);
    let tris50: usize = dec50.get_indices().len();
    assert!(
        (tris50 as i64 - 640).abs() <= 40,
        "QEM 50% target expected near 640 tris, got {tris50}"
    );
    let dec25: Mesh3D = MeshPrimitives3D::decimate_mesh(&ico, 0.25);
    assert_mesh_geometry_valid(&dec25, "qem_decimate_25", true);
    assert!(dec25.get_indices().len() < tris50);
    let chain: MeshLodChain = MeshPrimitives3D::build_lod_chain(&ico, &[1.0, 0.5, 0.25]);
    assert_eq!(chain.get_levels().len(), 3);
    assert!(chain.get_levels()[0].get_indices().len() > chain.get_levels()[1].get_indices().len());
    assert!(chain.get_levels()[1].get_indices().len() > chain.get_levels()[2].get_indices().len());
    let raw_cube: Mesh3D =
        Mesh3D::box_mesh("weld_box", 2.0, 2.0, 2.0, false, PbrMaterial::default());
    assert_eq!(raw_cube.get_vertices().len(), 24);
    let welded: Mesh3D = MeshPrimitives3D::weld_vertices(&raw_cube, 1e-4);
    assert_eq!(welded.get_vertices().len(), 8);
    assert_eq!(welded.get_indices().len(), 12);
    let mirror_x: Mat4 = Mat4::from_trs(Vec3::new(2.0, 0.0, 0.0), 0.0, Vec3::new(-1.0, 1.0, 1.0));
    let mirrored: Mesh3D = transform_mesh(&ico, &mirror_x);
    assert_mesh_geometry_valid(&mirrored, "mirrored_icosphere", true);
    let flat: Mesh3D = MeshPrimitives3D::recompute_flat_normals(&ico);
    assert_mesh_geometry_valid(&flat, "flat_normals", true);
    let boxed_uv: Mesh3D = MeshPrimitives3D::generate_box_projected_uvs(&ico, 0.5);
    let tangented: Mesh3D = compute_tangents(&boxed_uv);
    assert_mesh_geometry_valid(&tangented, "box_uv_tangents", true);
}

#[test]
fn test_arch_kit_and_vehicle_kit_assets() {
    let tower: Mesh3D = ArchKit::skyscraper(&SkyscraperConfig::default());
    assert_mesh_geometry_valid(&tower, "arch_skyscraper", false);
    assert!(!tower.get_sub_materials().is_empty());
    let court: Mesh3D = ArchKit::courtyard(&CourtyardConfig::default());
    assert_mesh_geometry_valid(&court, "arch_courtyard", false);
    let bridge: Mesh3D = ArchKit::bridge(&BridgeConfig::default());
    assert_mesh_geometry_valid(&bridge, "arch_bridge", false);
    let roman: Mesh3D = ArchKit::archway(&ArchwayConfig::default());
    assert_mesh_geometry_valid(&roman, "arch_roman_archway", false);
    let mut gothic_cfg: ArchwayConfig = ArchwayConfig::default();
    gothic_cfg.set_style(ArchStyle::Gothic);
    let gothic: Mesh3D = ArchKit::archway(&gothic_cfg);
    assert_mesh_geometry_valid(&gothic, "arch_gothic_archway", false);
    let straight_stairs: Mesh3D = ArchKit::staircase(&StaircaseConfig::default());
    assert_mesh_geometry_valid(&straight_stairs, "arch_straight_stairs", false);
    let mut spiral_cfg: StaircaseConfig = StaircaseConfig::default();
    spiral_cfg.set_is_spiral(true);
    let spiral_stairs: Mesh3D = ArchKit::staircase(&spiral_cfg);
    assert_mesh_geometry_valid(&spiral_stairs, "arch_spiral_stairs", false);
    let col: Mesh3D = ArchKit::column(&ColumnConfig::default());
    assert_mesh_geometry_valid(&col, "arch_column", false);
    let balc: Mesh3D = ArchKit::balcony(&BalconyConfig::default());
    assert_mesh_geometry_valid(&balc, "arch_balcony", false);
    let paint: PbrMaterial = PbrMaterial::metallic(Color::rgb(32, 118, 224), 0.18);
    let sports: Mesh3D = VehicleKit::sports_car(paint);
    assert_mesh_geometry_valid(&sports, "vehicle_sports", false);
    assert!(!sports.get_sub_materials().is_empty());
    let sedan: Mesh3D = VehicleKit::sedan(paint);
    assert_mesh_geometry_valid(&sedan, "vehicle_sedan", false);
    let suv: Mesh3D = VehicleKit::suv(paint);
    assert_mesh_geometry_valid(&suv, "vehicle_suv", false);
    let truck: Mesh3D = VehicleKit::truck(paint);
    assert_mesh_geometry_valid(&truck, "vehicle_truck", false);
}

#[test]
fn test_raw_index_watertight_closed_loft_and_bishop_closure() {
    let ico: Mesh3D = MeshPrimitives3D::icosphere(1.0, 2);
    let mut ico_edges: HashMap<(u32, u32), u32> = HashMap::new();
    for tri in ico.get_indices().iter() {
        for &(a, b) in &[(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let entry: &mut u32 = ico_edges.entry((a, b)).or_insert(0);
            *entry += 1;
        }
    }
    for (&(a, b), &cnt) in ico_edges.iter() {
        assert_eq!(ico_edges.get(&(b, a)).copied().unwrap_or(0), cnt);
    }
    let carved: SdfNode = SdfNode::box_shape(Vec3::splat(1.0)).subtract(SdfNode::sphere(0.8));
    let bounds: AxisAlignedBox3D = AxisAlignedBox3D::new(Vec3::splat(-1.5), Vec3::splat(1.5));
    let mc: Mesh3D = SdfNode::marching_cubes_to_mesh(&carved, bounds, [18, 18, 18]);
    let mut mc_edges: HashMap<(u32, u32), u32> = HashMap::new();
    for tri in mc.get_indices().iter() {
        for &(a, b) in &[(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let entry: &mut u32 = mc_edges.entry((a, b)).or_insert(0);
            *entry += 1;
        }
    }
    for (&(a, b), &cnt) in mc_edges.iter() {
        assert_eq!(
            mc_edges.get(&(b, a)).copied().unwrap_or(0),
            cnt,
            "Marching cubes raw index half-edge ({a}, {b}) unmatched"
        );
    }
    let mut closed_rings: Vec<Vec<Vec3>> = Vec::with_capacity(12);
    for i in 0..12 {
        let u: f32 = ((i as f32) / 12.0) * TAU;
        let center: Vec3 = Vec3::new(2.0 * u.cos(), 0.0, 2.0 * u.sin());
        let radial: Vec3 = Vec3::new(u.cos(), 0.0, u.sin());
        let up: Vec3 = Vec3::new(0.0, 1.0, 0.0);
        let mut ring: Vec<Vec3> = Vec::with_capacity(8);
        for j in 0..8 {
            let v: f32 = ((j as f32) / 8.0) * TAU;
            ring.push(
                center
                    .add(radial.scale(0.45 * v.cos()))
                    .add(up.scale(0.45 * v.sin())),
            );
        }
        closed_rings.push(ring);
    }
    let closed_loft: Mesh3D = Spline3D::loft_profiles(&closed_rings, true);
    assert_mesh_geometry_valid(&closed_loft, "closed_torus_loft", true);
}

#[test]
fn test_nan_inf_and_degenerate_input_guards() {
    let sp: Mesh3D = MeshPrimitives3D::uv_sphere(f32::NAN, 1, 1);
    assert_mesh_geometry_valid(&sp, "nan_uv_sphere", true);
    let rb: Mesh3D = rounded_box(Vec3::new(f32::INFINITY, -2.0, 0.0), f32::NAN, 0);
    assert_mesh_geometry_valid(&rb, "nan_rounded_box", true);
    let tor: Mesh3D = torus(f32::NAN, f32::INFINITY, 2, 2);
    assert_mesh_geometry_valid(&tor, "nan_torus", true);
    let sp_curve: Spline3D = Spline3D::catmull_rom(
        vec![
            Vec3::new(f32::NAN, 0.0, 0.0),
            Vec3::new(1.0, f32::INFINITY, 0.0),
        ],
        false,
    );
    let p: Vec3 = sp_curve.sample_by_arc_length(f32::NAN);
    assert!(p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite());
    let sdf_val: f32 = SdfNode::sphere(f32::NAN).evaluate(Vec3::new(f32::INFINITY, 0.0, f32::NAN));
    assert!(sdf_val.is_finite());
    let mut tcfg: TerrainConfig = TerrainConfig::alpine(5);
    tcfg.set_grid_x(5);
    tcfg.set_grid_z(5);
    tcfg.set_height_scale(f32::NAN);
    tcfg.set_hydraulic_droplets(10);
    let terr: HeightfieldTerrain = HeightfieldTerrain::generate(&tcfg);
    assert!(terr.sample_height(f32::NAN, f32::INFINITY).is_finite());
    let tn: Vec3 = terr.sample_normal(f32::NAN, f32::NEG_INFINITY);
    assert!((tn.length() - 1.0).abs() < 1e-3);
    let dec: Mesh3D = MeshPrimitives3D::decimate_mesh(&sp, f32::NAN);
    assert_mesh_geometry_valid(&dec, "nan_decimate", true);
}
