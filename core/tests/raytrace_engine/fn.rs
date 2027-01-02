use super::*;

#[test]
fn blas_and_tlas_match_brute_force_across_transforms_and_dynamic_refit() {
    let box_mesh: Mesh3D = Mesh3D::box_mesh(
        "rt_parity_box",
        1.4,
        2.2,
        1.0,
        false,
        PbrMaterial::default(),
    );
    let ground_mesh: Mesh3D =
        Mesh3D::ground_plane("rt_parity_ground", 8.0, 8.0, 4, PbrMaterial::default());
    let blas_box: Blas3D = Blas3D::from_mesh(&box_mesh);
    let blas_ground: Blas3D = Blas3D::from_mesh(&ground_mesh);
    assert!(!blas_box.is_empty());
    assert!(blas_box.node_count() >= 1);
    let mut blas_rng: RtRng = RtRng::from_seed(42);
    for _ in 0..160 {
        let ox: f32 = blas_rng.next_f32() * 6.0 - 3.0;
        let oy: f32 = blas_rng.next_f32() * 6.0 - 3.0;
        let oz: f32 = blas_rng.next_f32() * 6.0 - 3.0;
        let tx: f32 = blas_rng.next_f32() * 2.0 - 1.0;
        let ty: f32 = blas_rng.next_f32() * 2.0 - 1.0;
        let tz: f32 = blas_rng.next_f32() * 2.0 - 1.0;
        let origin: Vec3 = Vec3::new(ox, oy, oz);
        let dir: Vec3 = Vec3::new(tx - ox, ty - oy, tz - oz);
        let ray: Ray3D = Ray3D::new(origin, dir);
        let bvh_hit: Option<RtLocalHit> = blas_box.trace_closest(&ray, RT_RAY_T_MIN, RT_RAY_T_MAX);
        let brute_hit: Option<RtLocalHit> =
            blas_box.trace_closest_brute_force(&ray, RT_RAY_T_MIN, RT_RAY_T_MAX);
        assert_eq!(bvh_hit.is_some(), brute_hit.is_some());
        assert_eq!(
            blas_box.trace_any_hit(&ray, RT_RAY_T_MIN, RT_RAY_T_MAX),
            brute_hit.is_some()
        );
        if let (Some(a), Some(b)) = (bvh_hit, brute_hit) {
            assert!((a.get_distance() - b.get_distance()).abs() < 1e-4);
            assert!(a.get_position().sub(b.get_position()).length() < 1e-3);
            assert!(a.get_shading_normal().dot(b.get_shading_normal()) > 0.999);
        }
    }
    let blas_list: Vec<Blas3D> = vec![blas_box.clone(), blas_ground.clone()];
    let mut tlas: Tlas3D = Tlas3D::default();
    let xf_a: Mat4 = Mat4::from_trs_euler(
        Vec3::new(-1.8, 0.9, -0.5),
        0.65,
        0.35,
        -0.25,
        Vec3::new(1.3, 0.75, 1.8),
    );
    let xf_b: Mat4 = Mat4::from_trs_euler(
        Vec3::new(1.7, 1.1, 0.8),
        -0.9,
        0.4,
        0.5,
        Vec3::new(0.8, 1.5, 0.9),
    );
    let xf_c: Mat4 = Mat4::from_trs(Vec3::new(0.0, -0.8, 0.0), 0.15, Vec3::splat(1.0));
    let inst_a: usize = tlas.add_instance(RtInstance::new(0, xf_a, 1, blas_box.get_bounds()));
    let _: usize = tlas.add_instance(RtInstance::new(0, xf_b, 2, blas_box.get_bounds()));
    let _: usize = tlas.add_instance(RtInstance::new(1, xf_c, 3, blas_ground.get_bounds()));
    tlas.rebuild();
    assert_eq!(tlas.get_rebuild_count(), 1);
    let mut tlas_rng: RtRng = RtRng::from_seed(1337);
    for _ in 0..200 {
        let ox: f32 = tlas_rng.next_f32() * 10.0 - 5.0;
        let oy: f32 = tlas_rng.next_f32() * 6.0 - 1.0;
        let oz: f32 = tlas_rng.next_f32() * 10.0 - 5.0;
        let tx: f32 = tlas_rng.next_f32() * 4.0 - 2.0;
        let ty: f32 = tlas_rng.next_f32() * 2.5 - 0.8;
        let tz: f32 = tlas_rng.next_f32() * 4.0 - 2.0;
        let ray: Ray3D = Ray3D::new(Vec3::new(ox, oy, oz), Vec3::new(tx - ox, ty - oy, tz - oz));
        let fast_hit: Option<RtHit> =
            tlas.trace_closest(blas_list.as_slice(), &ray, RT_RAY_T_MIN, RT_RAY_T_MAX);
        let brute_hit: Option<RtHit> =
            tlas.trace_closest_brute_force(blas_list.as_slice(), &ray, RT_RAY_T_MIN, RT_RAY_T_MAX);
        assert_eq!(fast_hit.is_some(), brute_hit.is_some());
        assert_eq!(
            tlas.trace_any_hit(blas_list.as_slice(), &ray, RT_RAY_T_MIN, RT_RAY_T_MAX),
            brute_hit.is_some()
        );
        if let (Some(a), Some(b)) = (fast_hit, brute_hit) {
            assert!((a.get_distance() - b.get_distance()).abs() < 1e-4);
            assert_eq!(a.get_instance_id(), b.get_instance_id());
            assert_eq!(a.get_material_id(), b.get_material_id());
            assert!(a.get_shading_normal().dot(b.get_shading_normal()) > 0.995);
        }
    }
    let xf_a_moved: Mat4 = Mat4::from_trs_euler(
        Vec3::new(0.2, 2.6, -2.4),
        1.25,
        -0.2,
        0.3,
        Vec3::new(1.1, 1.1, 1.1),
    );
    assert!(tlas.update_instance_transform(inst_a, xf_a_moved, blas_box.get_bounds()));
    tlas.refit();
    assert_eq!(tlas.get_refit_count(), 1);
    assert_eq!(tlas.get_rebuild_count(), 1);
    let ray_old: Ray3D = Ray3D::new(Vec3::new(-1.8, 0.9, 4.0), Vec3::new(0.0, 0.0, -1.0));
    let hit_old: Option<RtHit> =
        tlas.trace_closest(blas_list.as_slice(), &ray_old, RT_RAY_T_MIN, RT_RAY_T_MAX);
    assert!(hit_old.is_none());
    let ray_new: Ray3D = Ray3D::new(Vec3::new(0.2, 2.6, 2.0), Vec3::new(0.0, 0.0, -1.0));
    let hit_new: Option<RtHit> =
        tlas.trace_closest(blas_list.as_slice(), &ray_new, RT_RAY_T_MIN, RT_RAY_T_MAX);
    let brute_new: Option<RtHit> =
        tlas.trace_closest_brute_force(blas_list.as_slice(), &ray_new, RT_RAY_T_MIN, RT_RAY_T_MAX);
    assert!(hit_new.is_some());
    assert!(brute_new.is_some());
    if let (Some(a), Some(b)) = (hit_new, brute_new) {
        assert_eq!(a.get_instance_id(), inst_a as u32);
        assert!((a.get_distance() - b.get_distance()).abs() < 1e-4);
    }
}

#[test]
fn analytic_primitives_and_sdf_csg_sphere_tracer_intersect_accurately() {
    let sphere: RtPrimitive = RtPrimitive::new(
        RtPrimitiveShape::Sphere {
            center: Vec3::new(0.0, 0.0, -3.0),
            radius: 1.0,
        },
        1,
    );
    let ray_z: Ray3D = Ray3D::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
    let hit_sphere: RtHit = sphere
        .intersect(&ray_z, RT_RAY_T_MIN, RT_RAY_T_MAX, 0)
        .unwrap();
    assert!((hit_sphere.get_distance() - 2.0).abs() < 1e-4);
    assert!(hit_sphere.get_front_face());
    assert!(
        hit_sphere
            .get_shading_normal()
            .dot(Vec3::new(0.0, 0.0, 1.0))
            > 0.999
    );
    let plane: RtPrimitive = RtPrimitive::new(
        RtPrimitiveShape::Plane {
            point: Vec3::new(0.0, -1.0, 0.0),
            normal: Vec3::new(0.0, 1.0, 0.0),
        },
        2,
    );
    let ray_down: Ray3D = Ray3D::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit_plane: RtHit = plane
        .intersect(&ray_down, RT_RAY_T_MIN, RT_RAY_T_MAX, 1)
        .unwrap();
    assert!((hit_plane.get_distance() - 3.0).abs() < 1e-4);
    let box_prim: RtPrimitive = RtPrimitive::new(
        RtPrimitiveShape::Box {
            min: Vec3::new(-1.0, -1.0, -4.0),
            max: Vec3::new(1.0, 1.0, -2.0),
        },
        3,
    );
    let hit_box: RtHit = box_prim
        .intersect(&ray_z, RT_RAY_T_MIN, RT_RAY_T_MAX, 2)
        .unwrap();
    assert!((hit_box.get_distance() - 2.0).abs() < 1e-4);
    let disk: RtPrimitive = RtPrimitive::new(
        RtPrimitiveShape::Disk {
            center: Vec3::new(0.0, 0.0, -2.5),
            normal: Vec3::new(0.0, 0.0, 1.0),
            radius: 0.8,
        },
        4,
    );
    assert!(
        disk.intersect(&ray_z, RT_RAY_T_MIN, RT_RAY_T_MAX, 3)
            .is_some()
    );
    let quad: RtPrimitive = RtPrimitive::new(
        RtPrimitiveShape::Quad {
            corner: Vec3::new(-1.0, -1.0, -2.5),
            edge_u: Vec3::new(2.0, 0.0, 0.0),
            edge_v: Vec3::new(0.0, 2.0, 0.0),
        },
        5,
    );
    let hit_quad: RtHit = quad
        .intersect(&ray_z, RT_RAY_T_MIN, RT_RAY_T_MAX, 4)
        .unwrap();
    assert!((hit_quad.get_distance() - 2.5).abs() < 1e-4);
    assert!((hit_quad.get_uv().get_x() - 0.5).abs() < 1e-4);
    let cyl: RtPrimitive = RtPrimitive::new(
        RtPrimitiveShape::Cylinder {
            center: Vec3::new(0.0, 0.0, -3.0),
            radius: 0.75,
            half_height: 1.0,
            capped: true,
        },
        6,
    );
    let hit_cyl: RtHit = cyl
        .intersect(&ray_z, RT_RAY_T_MIN, RT_RAY_T_MAX, 5)
        .unwrap();
    assert!((hit_cyl.get_distance() - 2.25).abs() < 1e-4);
    let mut sdf: SdfSphereTracer = SdfSphereTracer::new(
        7,
        AxisAlignedBox3D::new(Vec3::new(-2.0, -2.0, -5.0), Vec3::new(2.0, 2.0, -1.0)),
    );
    let base_box: u32 = sdf.push_op(RtSdfOp::Box {
        center: Vec3::new(0.0, 0.0, -3.0),
        half_extents: Vec3::splat(1.0),
        rounding: 0.05,
    });
    let cutout: u32 = sdf.push_op(RtSdfOp::Sphere {
        center: Vec3::new(0.0, 0.0, -3.0),
        radius: 1.15,
    });
    let _: u32 = sdf.push_op(RtSdfOp::Subtract {
        base: base_box,
        cutout,
    });
    assert!(sdf.trace(&ray_z, RT_RAY_T_MIN, RT_RAY_T_MAX, 0).is_none());
    let ray_corner: Ray3D = Ray3D::new(Vec3::new(0.8, 0.8, 0.0), Vec3::new(0.0, 0.0, -1.0));
    let hit_sdf: RtHit = sdf
        .trace(&ray_corner, RT_RAY_T_MIN, RT_RAY_T_MAX, 0)
        .unwrap();
    assert!((hit_sdf.get_shading_normal().length() - 1.0).abs() < 1e-3);
    assert!(hit_sdf.get_distance() > 1.8 && hit_sdf.get_distance() < 2.2);
}

#[test]
fn whitted_fresnel_snell_beer_lambert_energy_conservation_and_tir() {
    let f0_glass: f32 = fresnel_dielectric(1.0, 1.0, 1.5);
    assert!((f0_glass - 0.04).abs() < 1e-4);
    let f_grazing: f32 = fresnel_dielectric(0.01, 1.0, 1.5);
    assert!(f_grazing > 0.90 && f_grazing <= 1.0);
    let f_tir: f32 = fresnel_dielectric(0.5, 1.5, 1.0);
    assert!((f_tir - 1.0).abs() < 1e-6);
    let normal: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let incident: Vec3 = Vec3::new(0.6, -0.8, 0.0).normalize();
    let refr: Vec3 = refract_snell(incident, normal, 1.0 / 1.5).unwrap();
    let sin_i: f32 = incident.get_x().abs();
    let sin_t: f32 = refr.get_x().abs();
    assert!((sin_i - 1.5 * sin_t).abs() < 1e-5);
    let steep_internal: Vec3 = Vec3::new(0.866_025_4, -0.5, 0.0).normalize();
    assert!(refract_snell(steep_internal, normal, 1.5).is_none());
    let tinted: RtMaterial =
        RtMaterial::dielectric(Vec3::splat(1.0), 1.5, 0.0, Vec3::new(0.9, 0.2, 0.5));
    let t_d1: Vec3 = tinted.beer_lambert_transmittance(0.7);
    let t_d2: Vec3 = tinted.beer_lambert_transmittance(1.3);
    let t_sum: Vec3 = tinted.beer_lambert_transmittance(2.0);
    assert!((t_d1.get_x() * t_d2.get_x() - t_sum.get_x()).abs() < 1e-5);
    assert!(t_sum.get_y() > t_sum.get_x());
    let mut clear_scene: RaytraceScene = RaytraceScene::default();
    let clear_id: u32 = clear_scene.add_material(RtMaterial::glass(1.5));
    let _: usize = clear_scene.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Sphere {
            center: Vec3::new(0.0, 0.0, -3.0),
            radius: 1.0,
        },
        clear_id,
    ));
    clear_scene.set_environment(RtEnvironment::Solid(Vec3::splat(1.0)));
    let mut tinted_scene: RaytraceScene = RaytraceScene::default();
    let tinted_id: u32 = tinted_scene.add_material(tinted);
    let _: usize = tinted_scene.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Sphere {
            center: Vec3::new(0.0, 0.0, -3.0),
            radius: 1.0,
        },
        tinted_id,
    ));
    tinted_scene.set_environment(RtEnvironment::Solid(Vec3::splat(1.0)));
    let whitted: WhittedIntegrator = WhittedIntegrator::default();
    let ray: Ray3D = Ray3D::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
    let mut rng_a: RtRng = RtRng::from_seed(7);
    let mut rng_b: RtRng = RtRng::from_seed(7);
    let mut counter_a: RtRayCounter = RtRayCounter::default();
    let mut counter_b: RtRayCounter = RtRayCounter::default();
    let out_clear: RtSampleOutput =
        whitted.trace_ray(&clear_scene, &ray, &mut rng_a, &mut counter_a);
    let out_tinted: RtSampleOutput =
        whitted.trace_ray(&tinted_scene, &ray, &mut rng_b, &mut counter_b);
    let clear_luma: f32 = rgb_luminance(out_clear.get_radiance());
    let tinted_luma: f32 = rgb_luminance(out_tinted.get_radiance());
    assert!(clear_luma > 0.90 && clear_luma <= 1.01);
    assert!(tinted_luma > 0.05 && tinted_luma < clear_luma);
    assert!(out_tinted.get_radiance().get_y() > out_tinted.get_radiance().get_x());
    assert!(counter_a.get_bounce_rays() >= 2);
}

#[test]
fn path_tracer_white_furnace_and_cornell_box_converge_without_nan_or_energy_gain() {
    let mut furnace_diffuse: RaytraceScene = RaytraceScene::default();
    let white_diff: u32 = furnace_diffuse.add_material(RtMaterial::lambert(Vec3::splat(1.0)));
    let _: usize = furnace_diffuse.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Sphere {
            center: Vec3::new(0.0, 0.0, -3.0),
            radius: 1.0,
        },
        white_diff,
    ));
    furnace_diffuse.set_environment(RtEnvironment::Solid(Vec3::splat(1.0)));
    let mut furnace_metal: RaytraceScene = RaytraceScene::default();
    let white_metal: u32 = furnace_metal.add_material(RtMaterial::metal(Vec3::splat(1.0), 0.35));
    let _: usize = furnace_metal.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Sphere {
            center: Vec3::new(0.0, 0.0, -3.0),
            radius: 1.0,
        },
        white_metal,
    ));
    furnace_metal.set_environment(RtEnvironment::Solid(Vec3::splat(1.0)));
    let mut pt: PathTraceIntegrator = PathTraceIntegrator::default();
    pt.set_max_bounces(10);
    let ray: Ray3D = Ray3D::new(Vec3::zero(), Vec3::new(0.0, 0.0, -1.0));
    let mut sum_diff: Vec3 = Vec3::zero();
    let mut sum_metal: Vec3 = Vec3::zero();
    let mut counter: RtRayCounter = RtRayCounter::default();
    let samples: u32 = 256;
    for s in 0..samples {
        let mut rng_d: RtRng = RtRng::from_pixel_sample(1, s, 99);
        let mut rng_m: RtRng = RtRng::from_pixel_sample(2, s, 99);
        let out_d: RtSampleOutput = pt.trace_ray(&furnace_diffuse, &ray, &mut rng_d, &mut counter);
        let out_m: RtSampleOutput = pt.trace_ray(&furnace_metal, &ray, &mut rng_m, &mut counter);
        let rd: Vec3 = out_d.get_radiance();
        let rm: Vec3 = out_m.get_radiance();
        assert!(rd.get_x().is_finite() && rd.get_x() >= 0.0);
        assert!(rm.get_x().is_finite() && rm.get_x() >= 0.0);
        sum_diff = sum_diff.add(rd);
        sum_metal = sum_metal.add(rm);
    }
    let avg_diff: f32 = rgb_luminance(sum_diff.scale(1.0 / (samples as f32)));
    let avg_metal: f32 = rgb_luminance(sum_metal.scale(1.0 / (samples as f32)));
    assert!(avg_diff > 0.90 && avg_diff <= 1.05);
    assert!(avg_metal > 0.65 && avg_metal <= 1.05);
    let cornell: RaytraceScene = RaytraceSceneBuilder::cornell_box(1.0);
    let mut cfg: RaytraceConfig = RaytraceConfig::new(24, 24);
    let _: &mut RaytraceConfig = cfg
        .set_integrator(RtIntegratorMode::PathTrace)
        .set_enable_denoiser(false);
    let mut session: RaytraceSession = RaytraceSession::new(cfg);
    let stats: RaytraceStats = session.render_samples(&cornell, 4);
    assert_eq!(stats.get_completed_passes(), 4);
    assert!(stats.get_primary_rays() >= 24 * 24 * 4);
    assert!(stats.get_shadow_rays() > 0);
    assert!(stats.get_bounce_rays() > 0);
    let mut non_zero_pixels: usize = 0;
    for &hdr in session.hdr_slice() {
        assert!(hdr.get_x().is_finite() && hdr.get_x() >= 0.0);
        assert!(hdr.get_y().is_finite() && hdr.get_y() >= 0.0);
        assert!(hdr.get_z().is_finite() && hdr.get_z() >= 0.0);
        if rgb_luminance(hdr) > 0.02 {
            non_zero_pixels += 1;
        }
    }
    assert!(non_zero_pixels > 200);
}

#[test]
fn rtao_corner_occlusion_is_strictly_darker_than_open_sky_floor() {
    let mut scene: RaytraceScene = RaytraceScene::default();
    let matte: u32 = scene.add_material(RtMaterial::lambert(Vec3::splat(0.8)));
    let _: usize = scene.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Plane {
            point: Vec3::zero(),
            normal: Vec3::new(0.0, 1.0, 0.0),
        },
        matte,
    ));
    let _: usize = scene.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Box {
            min: Vec3::new(-2.0, 0.0, -2.0),
            max: Vec3::new(2.0, 3.0, -1.6),
        },
        matte,
    ));
    let _: usize = scene.add_primitive(RtPrimitive::new(
        RtPrimitiveShape::Box {
            min: Vec3::new(-2.0, 0.0, -2.0),
            max: Vec3::new(-1.6, 3.0, 2.0),
        },
        matte,
    ));
    let mut rtao: RtaoIntegrator = RtaoIntegrator::default();
    rtao.set_sample_count(32);
    rtao.set_radius(2.5);
    let ray_corner: Ray3D = Ray3D::new(Vec3::new(-1.4, 2.0, -1.4), Vec3::new(0.0, -1.0, 0.0));
    let ray_open: Ray3D = Ray3D::new(Vec3::new(8.0, 2.0, 8.0), Vec3::new(0.0, -1.0, 0.0));
    let mut rng_c: RtRng = RtRng::from_seed(101);
    let mut rng_o: RtRng = RtRng::from_seed(101);
    let mut counter: RtRayCounter = RtRayCounter::default();
    let out_corner: RtSampleOutput = rtao.trace_ray(&scene, &ray_corner, &mut rng_c, &mut counter);
    let out_open: RtSampleOutput = rtao.trace_ray(&scene, &ray_open, &mut rng_o, &mut counter);
    let corner_ao: f32 = out_corner.get_radiance().get_x();
    let open_ao: f32 = out_open.get_radiance().get_x();
    assert!(open_ao > 0.90);
    assert!(corner_ao < 0.65);
    assert!(corner_ao + 0.25 < open_ao);
}

#[test]
fn temporal_accumulator_and_svgf_denoiser_reduce_variance_and_preserve_sharp_edges() {
    let w: u32 = 32;
    let h: u32 = 32;
    let len: usize = (w * h) as usize;
    let mut accum: TemporalAccumulator = TemporalAccumulator::new(w, h);
    let cam_a: RtCamera = RtCamera::look_at(
        Vec3::new(0.0, 1.0, 4.0),
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        1.0,
    );
    let cam_b: RtCamera = RtCamera::look_at(
        Vec3::new(0.5, 1.0, 4.0),
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        1.0,
    );
    assert!(accum.sync_motion(cam_a.motion_fingerprint(), 1));
    assert!(!accum.sync_motion(cam_a.motion_fingerprint(), 1));
    let mut gbuffer: RtGBuffer = RtGBuffer::new(w, h);
    let mut rng: RtRng = RtRng::from_seed(2026);
    for py in 0..h {
        for px in 0..w {
            let idx: usize = (py * w + px) as usize;
            let is_right: bool = px >= (w / 2);
            let normal: Vec3 = if is_right {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            };
            let depth: f32 = if is_right { 6.0 } else { 2.0 };
            let base: f32 = if is_right { 0.85 } else { 0.25 };
            gbuffer.set_pixel(idx, Vec3::splat(1.0), normal, depth, true);
            for _ in 0..4 {
                let jitter: f32 = (rng.next_f32() - 0.5) * 0.45;
                let sample: Vec3 = Vec3::splat((base + jitter).max(0.0));
                accum.accumulate_pixel(idx, sample);
            }
        }
    }
    assert!((accum.average_samples_per_pixel() - 4.0).abs() < 1e-4);
    let mut variance_buf: Vec<f32> = vec![0.0; len];
    accum.write_variance_into(&gbuffer, variance_buf.as_mut_slice());
    let mut svgf_cfg: SvgfConfig = SvgfConfig::default();
    svgf_cfg.set_iterations(4);
    let mut denoiser: SvgfDenoiser = SvgfDenoiser::new(w, h, svgf_cfg);
    let mut denoised: Vec<Vec3> = vec![Vec3::zero(); len];
    denoiser.denoise(
        accum.get_radiance().as_slice(),
        variance_buf.as_slice(),
        &gbuffer,
        denoised.as_mut_slice(),
    );
    let mut raw_left: Vec<Vec3> = Vec::new();
    let mut den_left: Vec<Vec3> = Vec::new();
    let mut raw_right: Vec<Vec3> = Vec::new();
    let mut den_right: Vec<Vec3> = Vec::new();
    for py in 4..(h - 4) {
        for px in 4..((w / 2) - 1) {
            let idx: usize = (py * w + px) as usize;
            raw_left.push(accum.get_radiance()[idx]);
            den_left.push(denoised[idx]);
        }
        for px in ((w / 2) + 1)..(w - 4) {
            let idx: usize = (py * w + px) as usize;
            raw_right.push(accum.get_radiance()[idx]);
            den_right.push(denoised[idx]);
        }
    }
    let raw_var_l: f32 = SvgfDenoiser::compute_image_luminance_variance(raw_left.as_slice());
    let den_var_l: f32 = SvgfDenoiser::compute_image_luminance_variance(den_left.as_slice());
    let raw_var_r: f32 = SvgfDenoiser::compute_image_luminance_variance(raw_right.as_slice());
    let den_var_r: f32 = SvgfDenoiser::compute_image_luminance_variance(den_right.as_slice());
    assert!(den_var_l < raw_var_l * 0.30);
    assert!(den_var_r < raw_var_r * 0.30);
    let mut edge_left_sum: f32 = 0.0;
    let mut edge_right_sum: f32 = 0.0;
    let edge_rows: u32 = h - 8;
    for py in 4..(h - 4) {
        let idx_l: usize = (py * w + (w / 2 - 1)) as usize;
        let idx_r: usize = (py * w + (w / 2)) as usize;
        edge_left_sum += rgb_luminance(denoised[idx_l]);
        edge_right_sum += rgb_luminance(denoised[idx_r]);
    }
    let edge_left_avg: f32 = edge_left_sum / (edge_rows as f32);
    let edge_right_avg: f32 = edge_right_sum / (edge_rows as f32);
    assert!((edge_right_avg - edge_left_avg) > 0.50);
    assert!(accum.sync_motion(cam_b.motion_fingerprint(), 1));
    assert!((accum.average_samples_per_pixel() - 0.0).abs() < 1e-6);
}

#[test]
fn raytrace_session_zero_alloc_progressive_stepping_thin_lens_and_world3d_bridge() {
    let dof_cam: RtCamera = RtCamera::look_at(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        45.0,
        1.0,
    )
    .with_thin_lens(0.25, 5.0);
    let ray_a: Ray3D = dof_cam.generate_ray([16, 16], [32, 32], [0.5, 0.5], [0.1, 0.2]);
    let ray_b: Ray3D = dof_cam.generate_ray([16, 16], [32, 32], [0.5, 0.5], [0.8, 0.9]);
    assert!(ray_a.get_origin().sub(ray_b.get_origin()).length() > 0.05);
    let t_a: f32 = (0.0 - ray_a.get_origin().get_z()) / ray_a.get_direction().get_z();
    let t_b: f32 = (0.0 - ray_b.get_origin().get_z()) / ray_b.get_direction().get_z();
    let focus_a: Vec3 = ray_a.get_origin().add(ray_a.get_direction().scale(t_a));
    let focus_b: Vec3 = ray_b.get_origin().add(ray_b.get_direction().scale(t_b));
    assert!(focus_a.sub(focus_b).length() < 1e-3);
    let scene: RaytraceScene = RaytraceSceneBuilder::lit_outdoor(1.0);
    let mut cfg: RaytraceConfig = RaytraceConfig::new(24, 24);
    let _: &mut RaytraceConfig = cfg
        .set_tile_size(8)
        .set_integrator(RtIntegratorMode::HybridPreview)
        .set_tonemap(RtTonemapMode::Agx)
        .set_enable_denoiser(true);
    let mut session: RaytraceSession = RaytraceSession::new(cfg);
    let hdr_ptr_before: usize = session.hdr_slice().as_ptr() as usize;
    let rgba_ptr_before: usize = session.rgba8_slice().as_ptr() as usize;
    let rad_ptr_before: usize = session.get_accumulator().get_radiance().as_ptr() as usize;
    let norm_ptr_before: usize = session.get_gbuffer().get_normal().as_ptr() as usize;
    let step1: RaytraceStats = session.render_progressive_step(&scene, 128);
    assert!(step1.get_last_step_rays() >= 64);
    assert!(step1.get_completed_passes() == 0);
    let mut guard: u32 = 0;
    while session.get_stats().get_completed_passes() < 2 && guard < 64 {
        let _: RaytraceStats = session.render_progressive_step(&scene, 256);
        guard += 1;
    }
    assert!(session.get_stats().get_completed_passes() >= 2);
    assert_eq!(session.hdr_slice().as_ptr() as usize, hdr_ptr_before);
    assert_eq!(session.rgba8_slice().as_ptr() as usize, rgba_ptr_before);
    assert_eq!(
        session.get_accumulator().get_radiance().as_ptr() as usize,
        rad_ptr_before
    );
    assert_eq!(
        session.get_gbuffer().get_normal().as_ptr() as usize,
        norm_ptr_before
    );
    let rgba: &[u8] = session.rgba8_slice();
    assert_eq!(rgba.len(), 24 * 24 * 4);
    for px in rgba.as_chunks::<4>().0 {
        assert_eq!(px[3], 255);
    }
    let mut world: World3D = World3D::default();
    let mesh_id: usize = world.register_mesh(MeshLodChain::single_level(Mesh3D::box_mesh(
        "bridge_cube",
        2.0,
        2.0,
        2.0,
        true,
        PbrMaterial::metallic(Color::hex(0xD4AF37), 0.2),
    )));
    let _: usize = world.spawn_object(
        "bridge_hero",
        mesh_id,
        Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.3, Vec3::splat(1.0)),
        PbrMaterial::metallic(Color::hex(0xD4AF37), 0.2),
        true,
    );
    let _: usize = world.add_point_light(PointLight3D::new(
        Vec3::new(2.0, 3.0, 2.0),
        Color::rgb(255, 255, 255),
        12.0,
        15.0,
    ));
    let mut cam3d: Camera3D = Camera3D::default();
    cam3d.set_position(Vec3::new(0.0, 2.0, 6.0));
    cam3d.look_at(Vec3::new(0.0, 1.0, 0.0));
    world.set_camera(cam3d);
    let bridged: RaytraceScene = RaytraceScene::from_world3d(&world, 1.0);
    assert!(bridged.get_tlas().instance_count() >= 1);
    assert!(bridged.get_lights().len() >= 2);
    let mut bridge_session: RaytraceSession = RaytraceSession::new(
        *RaytraceConfig::new(16, 16)
            .set_integrator(RtIntegratorMode::Whitted)
            .set_tonemap(RtTonemapMode::Aces),
    );
    let bridge_stats: RaytraceStats = bridge_session.render_full_pass(&bridged);
    assert_eq!(bridge_stats.get_completed_passes(), 1);
    assert!(bridge_stats.get_primary_rays() == 256);
    assert!(
        bridge_session
            .rgba8_slice()
            .iter()
            .any(|&b: &u8| b > 0 && b < 255)
    );
}

#[test]
fn glass_gallery_preset_balance_mis_and_albedo_demod_svgf_render_cleanly() {
    let gallery: RaytraceScene = RaytraceSceneBuilder::glass_gallery(4.0 / 3.0);
    assert!(!gallery.get_sdf_tracers().is_empty());
    assert!(gallery.get_lights().len() >= 2);
    let mut pt: PathTraceIntegrator = PathTraceIntegrator::default();
    pt.set_use_power_heuristic(false);
    pt.set_max_bounces(6);
    let mut svgf: SvgfConfig = SvgfConfig::default();
    svgf.set_demodulate_albedo(true);
    svgf.set_iterations(3);
    let mut cfg: RaytraceConfig = RaytraceConfig::new(20, 15);
    let _: &mut RaytraceConfig = cfg
        .set_integrator(RtIntegratorMode::PathTrace)
        .set_tonemap(RtTonemapMode::Linear)
        .set_svgf(svgf)
        .set_enable_denoiser(true);
    cfg.set_path_trace(pt);
    let mut session: RaytraceSession = RaytraceSession::new(cfg);
    let stats: RaytraceStats = session.render_samples(&gallery, 2);
    assert_eq!(stats.get_completed_passes(), 2);
    assert!(stats.get_total_rays() > 600);
    let mut lit_count: usize = 0;
    for &px in session.hdr_slice() {
        assert!(px.get_x().is_finite() && px.get_x() >= 0.0);
        assert!(px.get_y().is_finite() && px.get_y() >= 0.0);
        assert!(px.get_z().is_finite() && px.get_z() >= 0.0);
        if rgb_luminance(px) > 0.01 {
            lit_count += 1;
        }
    }
    assert!(lit_count > 100);
    session.resize(12, 12);
    assert_eq!(session.rgba8_slice().len(), 12 * 12 * 4);
    session.set_integrator(RtIntegratorMode::Rtao);
    let ao_stats: RaytraceStats = session.render_full_pass(&gallery);
    assert_eq!(ao_stats.get_completed_passes(), 1);
    assert!(ao_stats.get_shadow_rays() > 0);
}
