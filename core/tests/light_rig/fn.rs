use super::*;

#[test]
fn ltc_area_light_energy_conservation_and_horizon_clipping() {
    let evaluator: LtcAreaLightEvaluator = LtcAreaLightEvaluator::default();
    let normal: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let view_dir: Vec3 = Vec3::new(0.3, 0.95, 0.0).normalize();
    let world_pos: Vec3 = Vec3::zero();
    let white_furnace: RigAreaLight3D = RigAreaLight3D::new_rect(
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::splat(1.0),
        1.0,
        (2_000.0, 2_000.0),
        5_000.0,
    );
    let roughness_samples: [f32; 4] = [0.08, 0.25, 0.55, 0.90];
    let metallic_samples: [f32; 3] = [0.0, 0.5, 1.0];
    for rough in roughness_samples.iter() {
        for metal in metallic_samples.iter() {
            let mut mat: PbrMaterial = PbrMaterial::default();
            mat.set_base_color(Vec3::splat(1.0))
                .set_roughness(*rough)
                .set_metallic(*metal);
            let out: Vec3 =
                evaluator.evaluate_rect(&white_furnace, world_pos, normal, view_dir, &mat);
            assert!(out.get_x().is_finite() && out.get_y().is_finite() && out.get_z().is_finite());
            assert!(out.get_x() >= 0.0 && out.get_y() >= 0.0 && out.get_z() >= 0.0);
            assert!(
                out.get_x() <= 1.001 && out.get_y() <= 1.001 && out.get_z() <= 1.001,
                "energy conservation exceeded 1.0 for rough={} metal={}: {:?}",
                rough,
                metal,
                out
            );
        }
    }
    let below_quad: [Vec3; 4] = [
        Vec3::new(-1.0, -1.0, -2.0),
        Vec3::new(1.0, -1.0, -2.0),
        Vec3::new(1.0, 1.0, -0.5),
        Vec3::new(-1.0, 1.0, -0.5),
    ];
    let (_, below_count): ([Vec3; 5], usize) =
        LtcAreaLightEvaluator::clip_quad_to_horizon(below_quad);
    assert_eq!(below_count, 0);
    let straddle_quad: [Vec3; 4] = [
        Vec3::new(-1.0, -1.0, -1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(-1.0, 1.0, 1.0),
    ];
    let (clipped, clipped_count): ([Vec3; 5], usize) =
        LtcAreaLightEvaluator::clip_quad_to_horizon(straddle_quad);
    assert_eq!(clipped_count, 4);
    for vertex in clipped.iter().take(clipped_count) {
        assert!(vertex.get_z() >= -1.0e-5);
    }
    let mut below_light: RigAreaLight3D = RigAreaLight3D::new_rect(
        Vec3::new(0.0, -3.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::splat(1.0),
        10.0,
        (2.0, 2.0),
        20.0,
    );
    let _: &mut RigAreaLight3D = below_light.set_two_sided(true);
    let mat_default: PbrMaterial = PbrMaterial::default();
    let below_rad: Vec3 =
        evaluator.evaluate_rect(&below_light, world_pos, normal, view_dir, &mat_default);
    assert_eq!(below_rad, Vec3::zero());
}

#[test]
fn ltc_area_light_monotonic_roughness_broadening_and_shapes() {
    let evaluator: LtcAreaLightEvaluator = LtcAreaLightEvaluator::default();
    let world_pos: Vec3 = Vec3::zero();
    let normal: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let view_dir: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let rect_light: RigAreaLight3D = RigAreaLight3D::new_rect(
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.95, 0.9),
        8.0,
        (0.5, 0.5),
        20.0,
    );
    let roughness_levels: [f32; 5] = [0.08, 0.22, 0.42, 0.68, 0.94];
    let mut prev_peak: f32 = f32::INFINITY;
    for rough in roughness_levels.iter() {
        let mut metal_mat: PbrMaterial = PbrMaterial::default();
        metal_mat
            .set_base_color(Vec3::splat(1.0))
            .set_metallic(1.0)
            .set_roughness(*rough);
        let rad: Vec3 =
            evaluator.evaluate_rect(&rect_light, world_pos, normal, view_dir, &metal_mat);
        assert!(rad.get_x().is_finite() && rad.get_x() > 0.0);
        assert!(
            rad.get_x() < prev_peak,
            "expected monotonic specular peak broadening at rough={}: {} >= {}",
            rough,
            rad.get_x(),
            prev_peak
        );
        prev_peak = rad.get_x();
    }
    let disk_light: RigAreaLight3D = RigAreaLight3D::new_disk(
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(0.9, 0.95, 1.0),
        6.0,
        (1.6, 1.6),
        18.0,
    );
    let tube_light: RigAreaLight3D = RigAreaLight3D::new_tube(
        Vec3::new(-1.5, 2.5, 0.0),
        Vec3::new(1.5, 2.5, 0.0),
        0.12,
        Vec3::new(0.2, 0.9, 1.0),
        6.0,
        18.0,
    );
    let mat: PbrMaterial = PbrMaterial::default();
    let rect_out: Vec3 =
        evaluator.evaluate_area_light(&rect_light, world_pos, normal, view_dir, &mat);
    let disk_out: Vec3 =
        evaluator.evaluate_area_light(&disk_light, world_pos, normal, view_dir, &mat);
    let tube_out: Vec3 =
        evaluator.evaluate_area_light(&tube_light, world_pos, normal, view_dir, &mat);
    let tube_rep: Vec3 = tube_light.evaluate_tube_representative(world_pos, normal, view_dir, &mat);
    for sample in [rect_out, disk_out, tube_out, tube_rep].iter() {
        assert!(
            sample.get_x().is_finite() && sample.get_y().is_finite() && sample.get_z().is_finite()
        );
        assert!(sample.get_x() > 0.0 && sample.get_y() > 0.0 && sample.get_z() > 0.0);
    }
    let below_tube: RigAreaLight3D = RigAreaLight3D::new_tube(
        Vec3::new(-1.0, -2.0, 0.0),
        Vec3::new(1.0, -2.0, 0.0),
        0.1,
        Vec3::splat(1.0),
        5.0,
        15.0,
    );
    assert_eq!(
        evaluator.evaluate_tube(&below_tube, world_pos, normal, view_dir, &mat),
        Vec3::zero()
    );
}

#[test]
fn forward_plus_light_grid_exact_cluster_parity_and_zero_steady_allocs() {
    let mut rig: LightRig3D = LightRig3D::default();
    rig.add_point(RigPointLight3D::from_kelvin(
        Vec3::new(0.0, 2.0, -6.0),
        3_200.0,
        15.0,
        4.5,
    ));
    rig.add_point(RigPointLight3D::from_kelvin(
        Vec3::new(-4.5, 1.0, -14.0),
        6_500.0,
        12.0,
        6.0,
    ));
    rig.add_point(RigPointLight3D::from_kelvin(
        Vec3::new(0.0, 1.0, 25.0),
        5_000.0,
        10.0,
        3.0,
    ));
    rig.add_spot({
        let mut item_val: RigSpotLight3D = RigSpotLight3D::from_kelvin(
            Vec3::new(3.0, 4.0, -10.0),
            Vec3::new(-0.2, -0.8, -0.5),
            4_800.0,
            24.0,
            9.0,
            (0.25, 0.55),
        );
        let _: &mut RigSpotLight3D = item_val.set_cookie(SpotCookieMask::VenetianBlinds {
            slat_count: 6,
            open_ratio: 0.5,
            tilt_rad: 0.1,
        });
        item_val
    });
    rig.add_area(RigAreaLight3D::new_tube(
        Vec3::new(-2.0, 3.0, -8.0),
        Vec3::new(2.0, 3.0, -8.0),
        0.1,
        Vec3::new(0.1, 0.85, 1.0),
        8.0,
        5.0,
    ));
    let mut camera: Camera3D = Camera3D::default();
    camera
        .set_position(Vec3::new(0.0, 1.8, 0.0))
        .set_yaw(-FRAC_PI_2)
        .set_pitch(0.0)
        .set_fov_deg(60.0)
        .set_near(0.5)
        .set_far(64.0);
    let aspect: f32 = 16.0 / 9.0;
    let mut grid: ForwardPlusLightGrid = ForwardPlusLightGrid::new(8, 6, 12, 16);
    grid.rebuild(&camera, aspect, &rig);
    let init_caps: (usize, usize, usize, usize) = grid.buffer_capacities();
    let init_addrs: (usize, usize) = grid.buffer_addresses();
    for _ in 0..20usize {
        grid.rebuild(&camera, aspect, &rig);
    }
    assert_eq!(grid.buffer_capacities(), init_caps);
    assert_eq!(grid.buffer_addresses(), init_addrs);
    assert_eq!(grid.active_light_count(), 5);
    assert!(grid.get_total_assignments() > 0);
    let light_count: usize = grid.active_light_count();
    let mut expected_count: usize = 0;
    for iz in 0..grid.get_nz() {
        for iy in 0..grid.get_ny() {
            for ix in 0..grid.get_nx() {
                let aabb: AxisAlignedBox3D = grid.cluster_aabb_view(ix, iy, iz);
                let assigned: &[u32] = grid.cluster_lights(ix, iy, iz);
                for slot in 0..light_count {
                    let lref: ClusteredLightRef = grid.light_ref(slot as u32).unwrap();
                    let view_center: Vec3 =
                        ForwardPlusLightGrid::world_to_view(&camera, lref.get_bounding_center());
                    let exact_hit: bool =
                        sphere_intersects_aabb(view_center, lref.get_bounding_radius(), aabb);
                    let in_cluster: bool = assigned.contains(&(slot as u32));
                    assert_eq!(
                        in_cluster, exact_hit,
                        "cluster ({},{},{}) mismatch for light slot {}",
                        ix, iy, iz, slot
                    );
                    if exact_hit {
                        expected_count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(grid.get_total_assignments(), expected_count);
}

#[test]
fn light_rig_csm_kelvin_cookies_emissive_mesh_and_presets() {
    let warm: Vec3 = kelvin_to_linear_rgb(2_000.0);
    let daylight: Vec3 = kelvin_to_linear_rgb(6_500.0);
    let cool: Vec3 = kelvin_to_linear_rgb(12_000.0);
    assert!(warm.get_x() > warm.get_z());
    assert!(cool.get_z() > cool.get_x());
    assert!((daylight.get_x() - daylight.get_z()).abs() < 0.15);
    let atten_near: f32 = lagarde_attenuation(1.0, 0.1, 10.0);
    let atten_mid: f32 = lagarde_attenuation(16.0, 0.1, 10.0);
    let atten_out: f32 = lagarde_attenuation(100.0, 0.1, 10.0);
    assert!(atten_near > atten_mid && atten_mid > 0.0);
    assert_eq!(atten_out, 0.0);
    let pt: RigPointLight3D = RigPointLight3D::from_kelvin(Vec3::zero(), 4_000.0, 10.0, 12.0);
    let faces: [CubeShadowFace3D; 6] = pt.cube_shadow_frustums();
    let plus_x_box: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(3.0, -0.5, -0.5), Vec3::new(4.0, 0.5, 0.5));
    assert!(faces[0].get_frustum().intersects_bounds(&plus_x_box));
    assert!(!faces[1].get_frustum().intersects_bounds(&plus_x_box));
    let sun_dir_light: RigDirectionalLight3D =
        RigDirectionalLight3D::from_kelvin(Vec3::new(0.4, 0.8, 0.3), 5_800.0, 4.0);
    let mut cam: Camera3D = Camera3D::default();
    cam.set_position(Vec3::new(0.0, 3.0, 10.0))
        .set_near(0.3)
        .set_far(200.0);
    let csm_a: CsmCascadeSplits = sun_dir_light.compute_csm_splits(&cam, 16.0 / 9.0, 1024);
    assert_eq!(csm_a.get_cascade_count(), 4);
    let slices: [CsmCascadeSlice3D; CSM_MAX_CASCADES] = csm_a.get_slices();
    for idx in 0..3usize {
        assert!(slices[idx].get_near_depth() < slices[idx].get_far_depth());
        assert!((slices[idx].get_far_depth() - slices[idx + 1].get_near_depth()).abs() < 1.0e-4);
    }
    assert_eq!(csm_a.select_cascade(1.0), 0);
    assert_eq!(csm_a.select_cascade(175.0), 3);
    let tiny_shift: f32 = slices[3].get_texel_size() * 0.02;
    let mut cam_nudged: Camera3D = cam;
    cam_nudged.set_position(cam.get_position().add(Vec3::new(tiny_shift, 0.0, 0.0)));
    let csm_b: CsmCascadeSplits = sun_dir_light.compute_csm_splits(&cam_nudged, 16.0 / 9.0, 1024);
    let snap_delta: f32 = csm_b.get_slices()[3]
        .get_snapped_center()
        .sub(slices[3].get_snapped_center())
        .length();
    assert!(snap_delta <= slices[3].get_texel_size() * 1.5);
    let custom_cookie: SpotCookieMask = SpotCookieMask::CustomGrid {
        width: 2,
        height: 2,
        values: vec![1.0, 0.0, 0.0, 1.0],
    };
    let radial_cookie: SpotCookieMask = SpotCookieMask::RadialWindow {
        panes_x: 2,
        panes_y: 2,
        mullion_width: 0.08,
    };
    let canopy_cookie: SpotCookieMask = SpotCookieMask::FoliageCanopy {
        frequency: 4.0,
        density: 0.4,
        seed: 7,
    };
    for mask in [custom_cookie, radial_cookie, canopy_cookie].iter() {
        let v: f32 = mask.sample(Vec2::new(0.25, 0.25));
        assert!(v.is_finite() && (0.0..=1.0).contains(&v));
    }
    let mesh: Mesh3D =
        Mesh3D::box_mesh("emitter_box", 1.0, 0.2, 1.0, false, PbrMaterial::default());
    let emissive: EmissiveMeshLight3D = EmissiveMeshLight3D::from_mesh_with_radiance(
        &mesh,
        &Transform3D::new(Vec3::new(0.0, 3.0, 0.0), 0.0, Vec3::splat(1.0)),
        Vec3::new(4.0, 3.0, 2.0),
        16.0,
    );
    assert!(!emissive.get_triangles().is_empty());
    assert!((emissive.get_cdf().last().copied().unwrap_or(0.0) - 1.0).abs() < 1.0e-5);
    let sampled: EmissiveMeshSample3D = emissive.sample_point(0.37, 0.25, 0.65).unwrap();
    assert!(sampled.get_pdf_area() > 0.0 && sampled.get_pdf_area().is_finite());
    let em_rad: Vec3 = emissive.evaluate_direct_qmc(
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        &PbrMaterial::default(),
        16,
    );
    assert!(em_rad.get_x() > 0.0 && em_rad.get_x().is_finite());
    let ltc: LtcAreaLightEvaluator = LtcAreaLightEvaluator::default();
    let presets: [LightRig3D; 4] = [
        LightRig3D::studio_three_point(),
        LightRig3D::golden_hour_outdoor(),
        LightRig3D::cyberpunk_neon_street(),
        LightRig3D::dramatic_museum_spot(),
    ];
    for rig in presets.iter() {
        let shaded: Vec3 = rig.evaluate_direct_lighting(
            Vec3::zero(),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.6, 0.8).normalize(),
            &PbrMaterial::default(),
            &ltc,
        );
        assert!(
            shaded.get_x().is_finite() && shaded.get_y().is_finite() && shaded.get_z().is_finite()
        );
        assert!(shaded.get_x() > 0.0 || shaded.get_y() > 0.0 || shaded.get_z() > 0.0);
    }
}

#[test]
fn physical_sky_day_night_cycle_and_probe_grid_baking() {
    let mut cycle: DayNightCycle3D = DayNightCycle3D::new(12.0, 35.0, 81.0);
    let sky: PhysicalSky3D = cycle.get_sky();
    let noon_sun: Vec3 = cycle.sun_direction();
    assert!(noon_sun.get_y() > 0.6);
    let noon_zenith: Vec3 = sky.evaluate_sky_radiance(Vec3::new(0.0, 1.0, 0.0), noon_sun);
    let noon_lum: f32 = postfx_rgb_luminance(noon_zenith.to_array());
    assert!(noon_zenith.get_z() > noon_zenith.get_x());
    cycle.set_time_hours(17.85);
    let sunset_sun: Vec3 = cycle.sun_direction();
    let sunset_zenith: Vec3 = sky.evaluate_sky_radiance(Vec3::new(0.0, 1.0, 0.0), sunset_sun);
    let sunset_horizon: Vec3 = sky.evaluate_sky_radiance(
        Vec3::new(sunset_sun.get_x(), 0.04, sunset_sun.get_z()).normalize(),
        sunset_sun,
    );
    let sunset_lum: f32 = postfx_rgb_luminance(sunset_zenith.to_array());
    assert!(sunset_horizon.get_x() > sunset_horizon.get_z());
    cycle.set_time_hours(0.0);
    let midnight_sun: Vec3 = cycle.sun_direction();
    assert!(midnight_sun.get_y() < -0.5);
    let midnight_zenith: Vec3 = sky.evaluate_sky_radiance(Vec3::new(0.0, 1.0, 0.0), midnight_sun);
    let midnight_lum: f32 = postfx_rgb_luminance(midnight_zenith.to_array());
    assert!(
        noon_lum > sunset_lum && sunset_lum > midnight_lum && midnight_lum > 0.0,
        "expected noon ({}) > sunset ({}) > midnight ({}) > 0",
        noon_lum,
        sunset_lum,
        midnight_lum
    );
    let mut cached_ibl: Option<EnvironmentIbl3D> = None;
    cycle.set_time_hours(12.0);
    assert!(cycle.rebuild_ibl_if_needed(&mut cached_ibl, 8, 8));
    assert!(cached_ibl.is_some());
    assert_eq!(cycle.get_ibl_generation(), 1);
    assert!(!cycle.rebuild_ibl_if_needed(&mut cached_ibl, 8, 8));
    cycle.set_time_scale_hours_per_sec(1.0);
    cycle.advance(2.0);
    assert!(cycle.get_ibl_dirty());
    assert!(cycle.rebuild_ibl_if_needed(&mut cached_ibl, 8, 8));
    assert_eq!(cycle.get_ibl_generation(), 2);
    let bounds: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(-4.0, 0.0, -4.0), Vec3::new(4.0, 4.0, 4.0));
    let mut probe_grid: LightProbeGrid3D = LightProbeGrid3D::new(bounds, [3, 2, 3], 0.05);
    let mut rig: LightRig3D = LightRig3D::golden_hour_outdoor();
    rig.add_point(RigPointLight3D::new(
        Vec3::new(3.5, 2.0, 0.0),
        Vec3::new(1.0, 0.4, 0.2),
        24.0,
        10.0,
    ));
    probe_grid.bake_from_rig_and_sky(&rig, &sky, noon_sun, 64);
    let irr_left: Vec3 =
        probe_grid.sample_irradiance(Vec3::new(-3.5, 2.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let irr_mid: Vec3 =
        probe_grid.sample_irradiance(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let irr_right: Vec3 =
        probe_grid.sample_irradiance(Vec3::new(3.5, 2.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    for irr in [irr_left, irr_mid, irr_right].iter() {
        assert!(irr.get_x().is_finite() && irr.get_y().is_finite() && irr.get_z().is_finite());
        assert!(irr.get_x() > 0.0 && irr.get_y() > 0.0 && irr.get_z() > 0.0);
    }
    assert!(irr_right.get_x() > irr_left.get_x());
    let refl_probe: ReflectionProbe3D = ReflectionProbe3D::bake_from_sky_and_rig(
        Vec3::new(0.0, 2.0, 0.0),
        bounds,
        1.0,
        (8, 3),
        &sky,
        noon_sun,
        &rig,
    );
    assert_eq!(refl_probe.blend_weight(Vec3::new(0.0, 2.0, 0.0)), 1.0);
    let edge_w: f32 = refl_probe.blend_weight(Vec3::new(3.5, 2.0, 0.0));
    assert!(edge_w > 0.0 && edge_w < 1.0);
    assert_eq!(refl_probe.blend_weight(Vec3::new(5.0, 2.0, 0.0)), 0.0);
    let (spec_rad, spec_w): (Vec3, f32) = refl_probe.sample_specular(
        Vec3::new(1.5, 1.0, 0.0),
        Vec3::new(0.2, 0.9, 0.1).normalize(),
        0.35,
    );
    assert_eq!(spec_w, 1.0);
    assert!(
        spec_rad.get_x().is_finite()
            && spec_rad.get_y().is_finite()
            && spec_rad.get_z().is_finite()
    );
    assert!(postfx_rgb_luminance(spec_rad.to_array()) > 0.0);
    for face in 0..6usize {
        let d: Vec3 = cubemap_face_uv_to_dir(face, 0.35, 0.65);
        let (f2, u2, v2): (usize, f32, f32) = dir_to_cubemap_face_uv(d);
        assert_eq!(f2, face);
        assert!((u2 - 0.35).abs() < 1.0e-4 && (v2 - 0.65).abs() < 1.0e-4);
    }
}

#[test]
fn volumetric_fog_beer_lambert_bounds_and_mie_forward_peak() {
    for step in 0..=20u32 {
        let tau: f32 = (step as f32) * 0.5;
        let t_beer: f32 = beer_lambert_transmittance(tau);
        let t_powder: f32 = beer_powder_transmittance(tau, 0.6);
        assert!((0.0..=1.0).contains(&t_beer));
        assert!((0.0..=1.0).contains(&t_powder));
    }
    let phase_fwd: f32 = henyey_greenstein_phase(0.98, 0.78);
    let phase_side: f32 = henyey_greenstein_phase(0.0, 0.78);
    let phase_back: f32 = henyey_greenstein_phase(-0.98, 0.78);
    assert!(phase_fwd > phase_side && phase_side > phase_back && phase_back > 0.0);
    let mut vol: VolumetricFogVolume3D = VolumetricFogVolume3D::new(8, 6, 12);
    vol.set_anisotropy_g(0.76);
    vol.set_base_density(0.03);
    let sun_dir: Vec3 = Vec3::new(0.0, 0.25, -0.968).normalize();
    let sun_rad: Vec3 = Vec3::new(10.0, 8.5, 6.5);
    let origin: Vec3 = Vec3::new(0.0, 2.0, 0.0);
    let toward_sun: VolumetricScatterResult3D =
        vol.raymarch_with_shadow(origin, sun_dir, 60.0, sun_dir, sun_rad, |_: Vec3| -> f32 {
            1.0
        });
    let away_sun: VolumetricScatterResult3D = vol.raymarch_with_shadow(
        origin,
        sun_dir.scale(-1.0),
        60.0,
        sun_dir,
        sun_rad,
        |_: Vec3| -> f32 { 1.0 },
    );
    let occluded: VolumetricScatterResult3D =
        vol.raymarch_with_shadow(origin, sun_dir, 60.0, sun_dir, sun_rad, |_: Vec3| -> f32 {
            0.0
        });
    assert!((0.0..=1.0).contains(&toward_sun.get_transmittance()));
    assert!((0.0..=1.0).contains(&away_sun.get_transmittance()));
    assert!(
        postfx_rgb_luminance(toward_sun.get_in_scattered_radiance().to_array())
            > postfx_rgb_luminance(away_sun.get_in_scattered_radiance().to_array())
    );
    assert!(
        postfx_rgb_luminance(toward_sun.get_in_scattered_radiance().to_array())
            > postfx_rgb_luminance(occluded.get_in_scattered_radiance().to_array())
    );
    let cam: Camera3D = Camera3D::default();
    let init_metrics: (usize, usize) = vol.froxel_buffer_metrics();
    vol.rebuild_froxels(&cam, 16.0 / 9.0, sun_dir, sun_rad, |_: Vec3| -> f32 { 1.0 });
    vol.rebuild_froxels(&cam, 16.0 / 9.0, sun_dir, sun_rad, |_: Vec3| -> f32 { 0.5 });
    assert_eq!(vol.froxel_buffer_metrics(), init_metrics);
    let froxel_sample: VolumetricScatterResult3D = vol.sample_froxel(0.5, 0.5, 30.0);
    assert!((0.0..=1.0).contains(&froxel_sample.get_transmittance()));
    assert!(
        froxel_sample
            .get_in_scattered_radiance()
            .get_x()
            .is_finite()
    );
}

#[test]
fn postfx_bloom_energy_auto_exposure_and_extreme_hdr_safety() {
    let width: usize = 32;
    let height: usize = 24;
    let pixel_count: usize = width * height;
    let mut cfg: PostFxConfig3D = PostFxConfig3D::default();
    let mut pipe: PostFxPipeline3D = PostFxPipeline3D::new(width, height, cfg);
    let mut bright_hdr: Vec<[f32; 3]> = vec![[3.5, 3.0, 2.5]; pixel_count];
    bright_hdr[height / 2 * width + width / 2] = [1.0e4, 1.0e4, 1.0e4];
    bright_hdr[0] = [f32::NAN, f32::INFINITY, -50.0];
    bright_hdr[1] = [1.0e20, f32::NEG_INFINITY, 1.0e4];
    let init_caps: (usize, usize, usize, usize) = pipe.scratch_capacities();
    let init_addrs: (usize, usize, usize) = pipe.buffer_addresses();
    for _ in 0..8usize {
        let rgba: &[u8] = pipe.process(&bright_hdr, 0.25);
        assert_eq!(rgba.len(), pixel_count * 4);
        for chunk in rgba.as_chunks::<4>().0 {
            assert_eq!(chunk[3], 255);
        }
    }
    assert_eq!(pipe.scratch_capacities(), init_caps);
    assert_eq!(pipe.buffer_addresses(), init_addrs);
    assert!(pipe.get_adapted_exposure().is_finite() && pipe.get_adapted_exposure() > 0.0);
    assert!(pipe.get_adapted_avg_luminance().is_finite());
    assert!(
        pipe.get_last_bloom_output_energy() <= pipe.get_last_bloom_input_energy() + 1.0e-3,
        "bloom violated energy conservation: out {} > in {}",
        pipe.get_last_bloom_output_energy(),
        pipe.get_last_bloom_input_energy()
    );
    let bright_exposure: f32 = pipe.get_adapted_exposure();
    assert!(bright_exposure < 0.25);
    let dark_hdr: Vec<[f32; 3]> = vec![[0.03, 0.03, 0.03]; pixel_count];
    let mut prev_exp: f32 = bright_exposure;
    for _ in 0..25usize {
        let _: &[u8] = pipe.process(&dark_hdr, 0.2);
        let cur_exp: f32 = pipe.get_adapted_exposure();
        assert!(cur_exp >= prev_exp - 1.0e-5);
        prev_exp = cur_exp;
    }
    assert!(pipe.get_adapted_exposure() > bright_exposure * 5.0);
    let target_dark_exp: f32 = 0.18 / 0.03;
    assert!((pipe.get_adapted_exposure() - target_dark_exp).abs() < 0.6);
    for op in [
        ToneMapOperator3D::AgX,
        ToneMapOperator3D::AcesFilmic,
        ToneMapOperator3D::Reinhard,
    ]
    .iter()
    {
        cfg.set_tone_mapper(*op);
        pipe.set_config(cfg);
        let rgba: &[u8] = pipe.process(&bright_hdr, 0.016);
        assert_eq!(rgba.len(), pixel_count * 4);
        let mut non_zero_rgb: usize = 0;
        for chunk in rgba.as_chunks::<4>().0 {
            assert_eq!(chunk[3], 255);
            let has_rgb: bool = chunk[0] > 0 || chunk[1] > 0;
            if has_rgb || chunk[2] > 0 {
                non_zero_rgb += 1;
            }
        }
        assert!(non_zero_rgb > pixel_count / 2);
    }
}

#[test]
fn light_probe_trilinear_reflection_parallax_aerial_and_spot_penumbra() {
    let bounds: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(4.0, 4.0, 4.0));
    let mut grid: LightProbeGrid3D = LightProbeGrid3D::new(bounds, [2, 2, 2], 0.0);
    let mut low_sh: [[f32; 3]; SH9_BAND_COUNT] = [[0.0; 3]; SH9_BAND_COUNT];
    let mut high_sh: [[f32; 3]; SH9_BAND_COUNT] = [[0.0; 3]; SH9_BAND_COUNT];
    low_sh[0] = [1.0, 1.0, 1.0];
    high_sh[0] = [5.0, 5.0, 5.0];
    for iz in 0..2usize {
        for iy in 0..2usize {
            grid.set_probe_at(0, iy, iz, Sh9Probe3D::new(low_sh));
            grid.set_probe_at(1, iy, iz, Sh9Probe3D::new(high_sh));
        }
    }
    let normal: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let irr_0: Vec3 = grid.sample_irradiance(Vec3::new(0.0, 2.0, 2.0), normal);
    let irr_mid: Vec3 = grid.sample_irradiance(Vec3::new(2.0, 2.0, 2.0), normal);
    let irr_1: Vec3 = grid.sample_irradiance(Vec3::new(4.0, 2.0, 2.0), normal);
    assert!((irr_mid.get_x() - 0.5 * (irr_0.get_x() + irr_1.get_x())).abs() < 1.0e-4);
    let probe: ReflectionProbe3D = ReflectionProbe3D::bake_from_sampler(
        Vec3::new(2.0, 2.0, 2.0),
        bounds,
        0.5,
        8,
        3,
        |dir: Vec3| -> Vec3 {
            let sun_peak: f32 = dir.dot(Vec3::new(0.0, 1.0, 0.0)).max(0.0).powi(24);
            Vec3::new(
                0.1 + 8.0 * sun_peak,
                0.1 + 8.0 * sun_peak,
                0.15 + 8.0 * sun_peak,
            )
        },
    );
    let off_pos: Vec3 = Vec3::new(0.5, 2.0, 2.0);
    let refl: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let corrected: Vec3 = probe.parallax_correct_direction(off_pos, refl);
    assert!(corrected.get_x() < -0.3 && corrected.get_y() > 0.5);
    let (sharp_rad, _): (Vec3, f32) =
        probe.sample_specular(Vec3::new(2.0, 2.0, 2.0), Vec3::new(0.0, 1.0, 0.0), 0.0);
    let (rough_rad, _): (Vec3, f32) =
        probe.sample_specular(Vec3::new(2.0, 2.0, 2.0), Vec3::new(0.0, 1.0, 0.0), 1.0);
    assert!(sharp_rad.get_x() > rough_rad.get_x());
    let sky: PhysicalSky3D = PhysicalSky3D::default();
    let sun_dir: Vec3 = Vec3::new(0.0, 0.5, -0.866).normalize();
    let disc_rad: Vec3 = sky.evaluate_sky_radiance(sun_dir, sun_dir);
    let off_rad: Vec3 = sky.evaluate_sky_radiance(Vec3::new(0.0, 1.0, 0.0), sun_dir);
    assert!(postfx_rgb_luminance(disc_rad.to_array()) > postfx_rgb_luminance(off_rad.to_array()));
    let scene_col: Vec3 = Vec3::new(0.2, 0.4, 0.1);
    let near_ap: Vec3 =
        sky.evaluate_aerial_perspective(scene_col, 0.0, Vec3::new(0.0, 0.05, -1.0), sun_dir);
    let far_ap: Vec3 =
        sky.evaluate_aerial_perspective(scene_col, 40_000.0, Vec3::new(0.0, 0.05, -1.0), sun_dir);
    assert!((near_ap.get_x() - scene_col.get_x()).abs() < 1.0e-4);
    assert!(far_ap.get_z() > near_ap.get_z());
    let spot: RigSpotLight3D = RigSpotLight3D::new(
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::splat(1.0),
        10.0,
        20.0,
        (0.2, 0.5),
    );
    let m_center: f32 = spot.evaluate_cone_and_cookie(Vec3::new(0.0, 0.0, 0.0));
    let m_penumbra: f32 = spot.evaluate_cone_and_cookie(Vec3::new(1.5, 0.0, 0.0));
    let m_outside: f32 = spot.evaluate_cone_and_cookie(Vec3::new(5.0, 0.0, 0.0));
    assert!((m_center - 1.0).abs() < 1.0e-4);
    assert!(m_penumbra > 0.0 && m_penumbra < 1.0);
    assert_eq!(m_outside, 0.0);
    let width: usize = 16;
    let height: usize = 16;
    let mut pipe: PostFxPipeline3D =
        PostFxPipeline3D::new(width, height, PostFxConfig3D::default());
    let sub_thresh: Vec<[f32; 3]> = vec![[0.2, 0.2, 0.2]; width * height];
    let _: &[u8] = pipe.process(&sub_thresh, 0.016);
    assert!(pipe.get_last_bloom_input_energy() <= 1.0e-5);
    assert!(pipe.get_last_bloom_output_energy() <= 1.0e-5);
    let mut impulse: Vec<[f32; 3]> = vec![[0.0, 0.0, 0.0]; width * height];
    impulse[8 * width + 8] = [40.0, 40.0, 40.0];
    let mut bloom_cfg: PostFxConfig3D = PostFxConfig3D::default();
    let mut ae: AutoExposureConfig3D = bloom_cfg.get_auto_exposure();
    ae.set_enabled(false);
    bloom_cfg.set_auto_exposure(ae);
    bloom_cfg.set_fxaa_enabled(false);
    bloom_cfg.set_chromatic_aberration(0.0);
    pipe.set_config(bloom_cfg);
    let rgba_imp: &[u8] = pipe.process(&impulse, 0.016);
    let neighbor_idx: usize = (8 * width + 10) * 4;
    assert!(rgba_imp[neighbor_idx] > 0);
    let before_caps: (usize, usize, usize, usize) = pipe.scratch_capacities();
    pipe.resize(width, height);
    assert_eq!(pipe.scratch_capacities(), before_caps);
}
