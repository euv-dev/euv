use super::*;

#[test]
fn ocean_analytical_normals_match_finite_difference_across_all_presets() {
    let presets: [OceanPreset; 4] = [
        OceanPreset::CalmLagoon,
        OceanPreset::CoastalSwell,
        OceanPreset::OpenOcean,
        OceanPreset::StormyGale,
    ];
    let eps: f32 = 1e-3;
    for preset in presets {
        let mut ocean: OceanSurface3D = OceanSurface3D::from_preset(preset);
        ocean.step(3.75);
        for ix in -2..=2 {
            for iz in -2..=2 {
                let x: f32 = ix as f32 * 4.3;
                let z: f32 = iz as f32 * 5.1;
                let center: OceanSurfaceSample = ocean.sample_parametric(x, z);
                let px_p: Vec3 = ocean.sample_parametric(x + eps, z).get_displaced_position();
                let px_m: Vec3 = ocean.sample_parametric(x - eps, z).get_displaced_position();
                let pz_p: Vec3 = ocean.sample_parametric(x, z + eps).get_displaced_position();
                let pz_m: Vec3 = ocean.sample_parametric(x, z - eps).get_displaced_position();
                let fd_tx: Vec3 = px_p.sub(px_m).scale(0.5 / eps);
                let fd_tz: Vec3 = pz_p.sub(pz_m).scale(0.5 / eps);
                let fd_normal: Vec3 = fd_tz.cross(fd_tx).normalize();
                let ana_normal: Vec3 = center.get_normal();
                let alignment: f32 = ana_normal.dot(fd_normal);
                assert!(
                    ana_normal.get_x().is_finite()
                        && ana_normal.get_y().is_finite()
                        && ana_normal.get_z().is_finite()
                        && (ana_normal.length() - 1.0).abs() < 1e-3,
                    "analytical normal must be unit finite for preset {:?}",
                    preset
                );
                assert!(
                    alignment > 0.999,
                    "analytical vs finite-difference normal alignment {} too low for preset {:?}",
                    alignment,
                    preset
                );
                assert!(center.get_jacobian().is_finite());
                assert!(
                    (0.0..=1.0).contains(&center.get_foam_mask()),
                    "foam mask out of [0,1]: {}",
                    center.get_foam_mask()
                );
            }
        }
    }
}

#[test]
fn ocean_optics_beer_lambert_fresnel_sss_caustics_and_patch_mesh() {
    let mut ocean: OceanSurface3D = OceanSurface3D::from_preset(OceanPreset::StormyGale);
    ocean.step(2.1);
    let sample: OceanSurfaceSample = ocean.sample_world_xz(3.5, -2.2);
    let sun_dir: Vec3 = Vec3::new(0.4, 0.5, 0.76).normalize();
    let normal_view: Vec3 = sample.get_normal();
    let grazing_view: Vec3 = Vec3::new(-0.4, 0.08, -0.91).normalize();
    let sky: Vec3 = Vec3::new(0.42, 0.62, 0.92);
    let shallow_opt: OceanOpticalSample =
        ocean.evaluate_optics(&sample, normal_view, sun_dir, 1.0, sky);
    let deep_opt: OceanOpticalSample =
        ocean.evaluate_optics(&sample, normal_view, sun_dir, 12.0, sky);
    let grazing_opt: OceanOpticalSample =
        ocean.evaluate_optics(&sample, grazing_view, sun_dir, 4.0, sky);
    let t_shallow: Vec3 = shallow_opt.get_transmittance();
    let t_deep: Vec3 = deep_opt.get_transmittance();
    assert!(t_shallow.get_x() > t_deep.get_x());
    assert!(t_shallow.get_y() > t_deep.get_y());
    assert!(t_shallow.get_z() > t_deep.get_z());
    assert!(t_deep.get_x() < t_deep.get_y() && t_deep.get_y() < t_deep.get_z());
    assert!(
        shallow_opt.get_fresnel() >= OCEAN_FRESNEL_F0 - 1e-5 && shallow_opt.get_fresnel() <= 1.0
    );
    assert!(grazing_opt.get_fresnel() > shallow_opt.get_fresnel());
    let sss: Vec3 = grazing_opt.get_subsurface_scatter();
    assert!(sss.get_x() >= 0.0 && sss.get_y() >= 0.0 && sss.get_z() >= 0.0);
    assert!(sss.get_y() >= sss.get_x());
    let caustics: f32 = ocean.sample_seabed_caustics(Vec3::new(2.0, -3.5, 1.0), sun_dir);
    assert!(caustics.is_finite() && caustics >= 0.0);
    let patch_desc: OceanPatchDesc = OceanPatchDesc {
        subdivisions_x: 16,
        subdivisions_z: 16,
        ..OceanPatchDesc::default()
    };
    let mesh: Mesh3D = ocean.build_patch_mesh(&patch_desc, "test_ocean", PbrMaterial::default());
    assert_eq!(mesh.get_vertices().len(), 17 * 17);
    assert_eq!(mesh.get_indices().len(), 16 * 16 * 2);
    for vert in mesh.get_vertices().iter() {
        let p: Vec3 = vert.get_position();
        let n: Vec3 = vert.get_normal();
        assert!(p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite());
        assert!(n.get_x().is_finite() && n.get_y().is_finite() && n.get_z().is_finite());
    }
}

#[test]
fn buoyant_hull_reaches_stable_floatation_equilibrium_on_plane_and_ocean() {
    let mut hull: BuoyantHull3D = BuoyantHull3D::box_hull(
        Vec3::new(0.0, 0.85, 0.0),
        Vec3::new(1.8, 0.7, 3.8),
        BuoyantHullConfig::default(),
    );
    for _step in 0..240 {
        hull.step_on_plane(0.0, 1.0 / 60.0);
    }
    let eq_pos: Vec3 = hull.get_position();
    let eq_vel: Vec3 = hull.get_velocity();
    assert!(eq_pos.get_y().is_finite() && eq_pos.get_y().abs() < 0.6);
    assert!(
        eq_vel.length() < 0.15,
        "vertical velocity did not damp: {}",
        eq_vel.length()
    );
    assert!(
        hull.get_submerged_fraction() > 0.05 && hull.get_submerged_fraction() < 0.95,
        "unexpected equilibrium submersion: {}",
        hull.get_submerged_fraction()
    );
    let mut ocean: OceanSurface3D = OceanSurface3D::from_preset(OceanPreset::CoastalSwell);
    let mut ocean_hull: BuoyantHull3D = BuoyantHull3D::default();
    for _step in 0..180 {
        ocean.step(1.0 / 60.0);
        ocean_hull.step_on_ocean(&ocean, 1.0 / 60.0);
    }
    let p: Vec3 = ocean_hull.get_position();
    let v: Vec3 = ocean_hull.get_velocity();
    let q: Quat = ocean_hull.get_orientation();
    assert!(p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite());
    assert!(p.get_y().abs() < 6.0);
    assert!(v.length() < 15.0);
    assert!((q.dot(q) - 1.0).abs() < 1e-3);
}

#[test]
fn wave_heightfield_energy_dissipation_obstacle_reflection_and_sponge_stability() {
    let cfg: WaveHeightfieldConfig = WaveHeightfieldConfig::with_grid(48, 48, 0.25);
    let mut field: WaveHeightfield2D = WaveHeightfield2D::from_config(cfg);
    field.set_obstacle_rect(1.0, -1.5, 2.0, 1.5, true);
    field.inject_splash(0.0, 0.0, 0.85, -0.45);
    field.inject_boat_wake(-1.2, 0.3, Vec2::new(3.5, 0.5), 0.7, 1.0);
    field.inject_raindrop(0.4, -0.6, 0.9);
    let initial_peak: f32 = field.max_abs_height();
    assert!(initial_peak > 0.1);
    field.step(1.0 / 60.0);
    let early_energy: f32 = field.total_wave_energy();
    let mut max_seen: f32 = initial_peak;
    for _step in 0..200 {
        field.step(1.0 / 60.0);
        let peak: f32 = field.max_abs_height();
        assert!(peak.is_finite(), "heightfield produced non-finite value");
        if peak > max_seen {
            max_seen = peak;
        }
    }
    let late_energy: f32 = field.total_wave_energy();
    assert!(max_seen < 3.0, "wave amplitude blew up: {}", max_seen);
    assert!(
        late_energy < early_energy * 0.5,
        "wave energy failed to dissipate: early={}, late={}",
        early_energy,
        late_energy
    );
    for row in 0..field.get_config().get_height() {
        for col in 0..field.get_config().get_width() {
            if field.is_obstacle_cell(col, row) {
                let idx: usize = row * field.get_config().get_width() + col;
                assert_eq!(field.get_heights_curr()[idx], 0.0);
            }
        }
    }
    let (h_val, normal): (f32, Vec3) = field.sample_height_and_normal(0.0, 0.0);
    assert!(h_val.is_finite());
    assert!(normal.get_y() > 0.5 && (normal.length() - 1.0).abs() < 1e-3);
    let mut hull: BuoyantHull3D = BuoyantHull3D::default();
    for _step in 0..30 {
        hull.step_on_heightfield(&field, 1.0 / 60.0);
    }
    assert!(hull.get_position().get_y().is_finite());
    let mesh: Mesh3D = field.build_mesh("wake_test", PbrMaterial::default());
    assert_eq!(mesh.get_vertices().len(), 48 * 48);
    assert_eq!(mesh.get_indices().len(), 47 * 47 * 2);
}

#[test]
fn sph_2d_rest_density_containment_mass_preservation_and_stability() {
    let mut cfg: SphSolverConfig = SphSolverConfig::default_2d();
    cfg.set_domain_min(Vec3::new(-0.8, 0.0, 0.0));
    cfg.set_domain_max(Vec3::new(0.8, 1.2, 0.0));
    cfg.set_max_particles(512);
    let mut solver: SphLiquidSolver3D = SphLiquidSolver3D::from_config(cfg);
    solver.add_collider(SphSolidCollider::new(
        SphColliderShape::Box {
            center: Vec3::new(0.0, 0.5, 0.0),
            half_extents: Vec3::new(0.55, 0.48, 0.1),
            inward: true,
        },
        0.08,
        0.1,
        true,
    ));
    let spawned: usize = solver.spawn_box_block(
        Vec3::new(-0.35, 0.06, 0.0),
        Vec3::new(0.35, 0.42, 0.0),
        0.05,
    );
    assert!(spawned >= 60);
    let initial_mass: f32 = solver.stats().get_total_mass();
    for _step in 0..120 {
        solver.step(1.0 / 60.0);
    }
    let stats: SphSolverStats = solver.stats();
    assert_eq!(stats.get_particle_count(), spawned);
    assert!((stats.get_total_mass() - initial_mass).abs() < 1e-3);
    assert!(stats.get_mean_density().is_finite() && stats.get_mean_density() > 250.0);
    assert!(
        stats.get_mean_compression_error() < 0.25,
        "2D PBF over-compression error too large: {}",
        stats.get_mean_compression_error()
    );
    for particle in solver.get_particles().iter() {
        let p: Vec3 = particle.get_position();
        let v: Vec3 = particle.get_velocity();
        assert!(p.get_x().is_finite() && p.get_y().is_finite() && p.get_z() == 0.0);
        assert!(v.get_x().is_finite() && v.get_y().is_finite() && v.get_z() == 0.0);
        assert!(p.get_x() >= -0.551 && p.get_x() <= 0.551);
        assert!(p.get_y() >= 0.019 && p.get_y() <= 0.981);
    }
}

#[test]
fn sph_3d_containment_sphere_box_mass_preservation_and_stability() {
    let mut cfg: SphSolverConfig = SphSolverConfig::default_3d();
    cfg.set_domain_min(Vec3::new(-0.9, -0.9, -0.9));
    cfg.set_domain_max(Vec3::new(0.9, 0.9, 0.9));
    cfg.set_max_particles(512);
    let mut solver: SphLiquidSolver3D = SphLiquidSolver3D::from_config(cfg);
    solver.add_collider(SphSolidCollider::new(
        SphColliderShape::Sphere {
            center: Vec3::zero(),
            radius: 0.65,
            inward: true,
        },
        0.05,
        0.1,
        true,
    ));
    let spawned: usize = solver.spawn_sphere_cluster(Vec3::new(0.0, 0.05, 0.0), 0.26, 0.08);
    assert!(spawned >= 80);
    let initial_mass: f32 = solver.stats().get_total_mass();
    for _step in 0..120 {
        solver.step(1.0 / 60.0);
    }
    let stats: SphSolverStats = solver.stats();
    assert_eq!(stats.get_particle_count(), spawned);
    assert!((stats.get_total_mass() - initial_mass).abs() < 1e-3);
    assert!(stats.get_mean_density().is_finite() && stats.get_mean_density() > 200.0);
    assert!(
        stats.get_mean_compression_error() < 0.25,
        "3D PBF over-compression error too large: {}",
        stats.get_mean_compression_error()
    );
    for particle in solver.get_particles().iter() {
        let p: Vec3 = particle.get_position();
        let v: Vec3 = particle.get_velocity();
        assert!(p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite());
        assert!(v.get_x().is_finite() && v.get_y().is_finite() && v.get_z().is_finite());
        assert!(
            p.length() <= 0.655,
            "particle escaped inward sphere collider: dist={}",
            p.length()
        );
    }
}

#[test]
fn sph_3d_emitter_drain_and_moving_container() {
    let mut cfg: SphSolverConfig = SphSolverConfig::default_3d();
    cfg.set_max_particles(128);
    let mut solver: SphLiquidSolver3D = SphLiquidSolver3D::from_config(cfg);
    solver.add_collider(SphSolidCollider::new(
        SphColliderShape::MovingContainer {
            center: Vec3::new(0.0, 0.5, 0.0),
            half_extents: Vec3::new(0.5, 0.5, 0.5),
            linear_velocity: Vec3::new(0.4, 0.0, 0.0),
        },
        0.2,
        0.1,
        true,
    ));
    solver.add_emitter(SphFluidEmitter::new(
        Vec3::new(0.0, 0.7, 0.0),
        Vec3::new(0.0, -0.8, 0.0),
        0.06,
        120.0,
        0.0,
        true,
    ));
    for _step in 0..20 {
        solver.step(1.0 / 60.0);
    }
    let spawned_count: usize = solver.get_particles().len();
    assert!(spawned_count >= 25);
    solver.add_drain(SphFluidDrain::new(Vec3::new(0.0, 0.5, 0.0), 1.5, true));
    solver.get_mut_emitters()[0].set_enabled(false);
    solver.step(1.0 / 60.0);
    assert_eq!(solver.get_particles().len(), 0);
}

#[test]
fn mac_fluid_grid_2d_projection_reduces_divergence_and_enforces_obstacles() {
    let modes: [PressureSolverMode; 2] = [
        PressureSolverMode::ConjugateGradient,
        PressureSolverMode::RedBlackGaussSeidel,
    ];
    for solver_mode in modes {
        let mut cfg: MacFluidConfig = MacFluidConfig::default();
        cfg.set_pressure_solver(solver_mode);
        cfg.set_pressure_iterations(80);
        let mut grid: MacFluidGrid2D = MacFluidGrid2D::from_config(24, 24, cfg);
        grid.set_solid_rect(10, 8, 13, 12, true);
        grid.inject_source(Vec2::new(6.0, 10.0), 3.0, Vec2::new(5.5, 2.0), 1.0, 4.0);
        let pre_div: f32 = grid.max_divergence();
        assert!(
            pre_div > 1.0,
            "expected large initial divergence before projection"
        );
        grid.project_incompressible();
        let post_div: f32 = grid.max_divergence();
        assert!(
            post_div < pre_div * 1e-2,
            "2D projection failed for {:?}: pre={}, post={}",
            solver_mode,
            pre_div,
            post_div
        );
        for _step in 0..15 {
            grid.step(1.0 / 60.0);
        }
        assert!(grid.max_divergence().is_finite() && grid.max_divergence() < 0.25);
        let nx: usize = grid.get_nx();
        let u_stride: usize = nx + 1;
        for j in 8..=12 {
            for i in 10..=13 {
                assert_eq!(grid.get_u()[j * u_stride + i], 0.0);
                assert_eq!(grid.get_u()[j * u_stride + i + 1], 0.0);
                assert_eq!(grid.get_v()[j * nx + i], 0.0);
                assert_eq!(grid.get_v()[(j + 1) * nx + i], 0.0);
            }
        }
        let mut rgba: Vec<u8> = vec![0; 24 * 24 * 4];
        grid.render_dye_rgba8(&mut rgba);
        assert!(rgba.iter().any(|b: &u8| *b > 0));
    }
}

#[test]
fn mac_fluid_grid_3d_projection_reduces_divergence_and_enforces_obstacles() {
    let modes: [PressureSolverMode; 2] = [
        PressureSolverMode::ConjugateGradient,
        PressureSolverMode::RedBlackGaussSeidel,
    ];
    for solver_mode in modes {
        let mut cfg: MacFluidConfig = MacFluidConfig::default();
        cfg.set_pressure_solver(solver_mode);
        cfg.set_pressure_iterations(64);
        let mut grid: MacFluidGrid3D = MacFluidGrid3D::from_config(10, 10, 10, cfg);
        grid.set_solid_box([4, 4, 4], [5, 5, 5], true);
        grid.inject_source(
            Vec3::new(3.0, 3.0, 5.0),
            2.2,
            Vec3::new(4.0, 3.5, -1.5),
            1.0,
            5.0,
        );
        let pre_div: f32 = grid.max_divergence();
        assert!(pre_div > 1.0);
        grid.project_incompressible();
        let post_div: f32 = grid.max_divergence();
        assert!(
            post_div < pre_div * 1e-2,
            "3D projection failed for {:?}: pre={}, post={}",
            solver_mode,
            pre_div,
            post_div
        );
        for _step in 0..8 {
            grid.step(1.0 / 60.0);
        }
        let after_div: f32 = grid.max_divergence();
        assert!(after_div.is_finite() && after_div < 0.25);
        let vel: Vec3 = grid.sample_velocity(Vec3::new(3.0, 5.0, 5.0));
        assert!(vel.get_x().is_finite() && vel.get_y().is_finite() && vel.get_z().is_finite());
        let nx: usize = grid.get_nx();
        let ny: usize = grid.get_ny();
        let u_sx: usize = nx + 1;
        let u_plane: usize = u_sx * ny;
        let v_plane: usize = nx * (ny + 1);
        let c_plane: usize = nx * ny;
        for k in 4..=5 {
            for j in 4..=5 {
                for i in 4..=5 {
                    assert_eq!(grid.get_u()[k * u_plane + j * u_sx + i], 0.0);
                    assert_eq!(grid.get_u()[k * u_plane + j * u_sx + i + 1], 0.0);
                    assert_eq!(grid.get_v()[k * v_plane + j * nx + i], 0.0);
                    assert_eq!(grid.get_v()[k * v_plane + (j + 1) * nx + i], 0.0);
                    assert_eq!(grid.get_w()[k * c_plane + j * nx + i], 0.0);
                    assert_eq!(grid.get_w()[(k + 1) * c_plane + j * nx + i], 0.0);
                }
            }
        }
    }
}

#[test]
fn liquid_surface_mesher_extracts_valid_3d_mesh_and_2d_metaball_raster() {
    let mut cfg: SphSolverConfig = SphSolverConfig::default_3d();
    cfg.set_max_particles(256);
    let mut solver3d: SphLiquidSolver3D = SphLiquidSolver3D::from_config(cfg);
    let center: Vec3 = Vec3::new(0.0, 0.5, 0.0);
    let count: usize = solver3d.spawn_sphere_cluster(center, 0.22, 0.08);
    assert!(count >= 40);
    let mut mesher: LiquidSurfaceMesher = LiquidSurfaceMesher::from_config(LiquidMesherConfig {
        voxel_size: 0.06,
        influence_radius: 0.19,
        iso_level: 0.35,
        anisotropic: true,
        ..LiquidMesherConfig::default()
    });
    let mesh: Mesh3D =
        mesher.extract_mesh_from_solver(&solver3d, "sph_cluster_mesh", PbrMaterial::default());
    assert!(!mesh.get_vertices().is_empty());
    assert!(!mesh.get_indices().is_empty());
    let mut outward_aligned: usize = 0;
    for vert in mesh.get_vertices().iter() {
        let p: Vec3 = vert.get_position();
        let n: Vec3 = vert.get_normal();
        assert!(p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite());
        assert!(n.get_x().is_finite() && n.get_y().is_finite() && n.get_z().is_finite());
        assert!((n.length() - 1.0).abs() < 1e-2);
        if n.dot(p.sub(center).normalize()) > 0.0 {
            outward_aligned += 1;
        }
    }
    assert!(
        outward_aligned * 100 >= mesh.get_vertices().len() * 90,
        "expected outward-pointing gradient normals, got {}/{}",
        outward_aligned,
        mesh.get_vertices().len()
    );
    let mut cfg2d: SphSolverConfig = SphSolverConfig::default_2d();
    cfg2d.set_max_particles(128);
    let mut solver2d: SphLiquidSolver3D = SphLiquidSolver3D::from_config(cfg2d);
    let spawned2d: usize = solver2d.spawn_sphere_cluster(Vec3::new(0.0, 0.6, 0.0), 0.25, 0.05);
    assert!(spawned2d >= 30);
    let raster_desc: LiquidRaster2DDesc = LiquidRaster2DDesc {
        width: 64,
        height: 64,
        ..LiquidRaster2DDesc::default()
    };
    let mut rgba: Vec<u8> = vec![0; 64 * 64 * 4];
    mesher.rasterize_2d_from_solver(&solver2d, &raster_desc, &mut rgba);
    let bg: [u8; 4] = raster_desc.get_background_rgba();
    let mut liquid_pixels: usize = 0;
    for chunk in rgba.as_chunks::<4>().0 {
        if chunk[0] != bg[0] || chunk[1] != bg[1] || chunk[2] != bg[2] {
            liquid_pixels += 1;
        }
    }
    assert!(
        liquid_pixels > 40,
        "2D metaball rasterizer drew too few liquid pixels: {}",
        liquid_pixels
    );
}

#[test]
fn fluid_kit_nan_clamp_and_zero_dim_safety_regressions() {
    assert_eq!(
        mac_sample_2d_with_bounds(&[], 0, 0, 0.0, 0.0),
        (0.0, 0.0, 0.0)
    );
    let mut sph_cfg: SphSolverConfig = SphSolverConfig::default();
    sph_cfg.set_domain_min(Vec3::new(5.0, 5.0, 5.0));
    sph_cfg.set_domain_max(Vec3::new(-5.0, -5.0, -5.0));
    let clamped: Vec3 = clamp_sph_position(Vec3::new(f32::NAN, 0.0, 1.0), sph_cfg, &[]);
    assert!(clamped.get_x().is_finite() && clamped.get_y().is_finite());
    let mut ocean: OceanSurface3D = OceanSurface3D::from_preset(OceanPreset::CalmLagoon);
    let mut ocfg: OceanConfig = ocean.get_config();
    let mut optics: OceanOpticalConfig = ocfg.get_optics();
    optics.set_fresnel_f0(f32::NAN);
    ocfg.set_optics(optics);
    ocean.set_config(ocfg);
    let sample: OceanSurfaceSample = ocean.sample_world_xz(0.0, 0.0);
    let opt: OceanOpticalSample = ocean.evaluate_optics(
        &sample,
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        2.0,
        Vec3::splat(0.5),
    );
    assert!(opt.get_fresnel().is_finite());
}
