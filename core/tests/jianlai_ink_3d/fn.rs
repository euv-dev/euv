use super::*;

fn assert_mesh_has_zero_degenerate_triangles(mesh: &Mesh3D, min_tris: usize) {
    let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
    let tris: &[[u32; 3]] = mesh.get_indices().as_slice();
    assert!(
        tris.len() >= min_tris,
        "mesh `{}` expected >= {min_tris} tris, got {}",
        mesh.get_name(),
        tris.len()
    );
    for (vi, v) in verts.iter().enumerate() {
        let p: Vec3 = v.get_position();
        let n: Vec3 = v.get_normal();
        assert!(
            p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite(),
            "mesh `{}` vertex {vi} non-finite position",
            mesh.get_name()
        );
        assert!(
            n.get_x().is_finite() && n.get_y().is_finite() && n.get_z().is_finite(),
            "mesh `{}` vertex {vi} non-finite normal",
            mesh.get_name()
        );
    }
    for (ti, &[i0, i1, i2]) in tris.iter().enumerate() {
        let p0: Vec3 = verts[i0 as usize].get_position();
        let p1: Vec3 = verts[i1 as usize].get_position();
        let p2: Vec3 = verts[i2 as usize].get_position();
        let area2: f32 = p1.sub(p0).cross(p2.sub(p0)).length();
        assert!(
            area2.is_finite() && area2 > 1.0e-7,
            "mesh `{}` triangle {ti} is degenerate (area2={area2})",
            mesh.get_name()
        );
    }
}

#[test]
fn jianlai_sculpted_hero_and_stage_have_zero_degenerate_triangles_and_rich_mesh_complexity() {
    let hero: Mesh3D = build_jianlai_hero_mesh();
    let sword: Mesh3D = build_jianlai_spirit_sword_mesh();
    let scabbard: Mesh3D = build_jianlai_scabbard_mesh();
    let terrace: Mesh3D = build_jianlai_bagua_terrace_mesh();
    let roof: Mesh3D = build_jianlai_pavilion_roof_mesh();
    let pillars: Mesh3D = build_jianlai_pavilion_pillars_mesh();
    let lantern: Mesh3D = build_jianlai_lantern_mesh();
    let cliff: Mesh3D = build_jianlai_cliff_terrain_mesh();
    let spire: Mesh3D = build_jianlai_karst_spire_mesh(3.0, 15.0, 0.5);
    let (pine_trunk, pine_canopy): (Mesh3D, Mesh3D) = build_jianlai_cliff_pine_meshes();
    let cloud: Mesh3D = build_jianlai_cloud_ribbon_mesh();
    let crescent: Mesh3D = build_jianlai_crescent_qi_mesh();
    let shockwave: Mesh3D = build_jianlai_shockwave_ring_mesh();
    let trail: Mesh3D = build_jianlai_sword_trail_mesh();
    let bone_prism: Mesh3D = build_octahedral_bone_mesh();
    let talisman: Mesh3D = build_jianlai_jade_talisman_mesh();
    let monolith: Mesh3D = build_jianlai_monolith_spire_mesh();
    let pedestal: Mesh3D = build_jianlai_lotus_pedestal_mesh();
    assert_mesh_has_zero_degenerate_triangles(&hero, 1_200);
    assert_mesh_has_zero_degenerate_triangles(&sword, 120);
    assert_mesh_has_zero_degenerate_triangles(&scabbard, 50);
    assert_mesh_has_zero_degenerate_triangles(&terrace, 200);
    assert_mesh_has_zero_degenerate_triangles(&roof, 240);
    assert_mesh_has_zero_degenerate_triangles(&pillars, 400);
    assert_mesh_has_zero_degenerate_triangles(&lantern, 80);
    assert_mesh_has_zero_degenerate_triangles(&cliff, 1_500);
    assert_mesh_has_zero_degenerate_triangles(&spire, 120);
    assert_mesh_has_zero_degenerate_triangles(&pine_trunk, 200);
    assert_mesh_has_zero_degenerate_triangles(&pine_canopy, 400);
    assert_mesh_has_zero_degenerate_triangles(&cloud, 100);
    assert_mesh_has_zero_degenerate_triangles(&crescent, 80);
    assert_mesh_has_zero_degenerate_triangles(&shockwave, 200);
    assert_mesh_has_zero_degenerate_triangles(&trail, 60);
    assert_mesh_has_zero_degenerate_triangles(&bone_prism, 12);
    assert_mesh_has_zero_degenerate_triangles(&talisman, 50);
    assert_mesh_has_zero_degenerate_triangles(&monolith, 60);
    assert_mesh_has_zero_degenerate_triangles(&pedestal, 140);
    let outline: Mesh3D = build_freestyle_outline_mesh(&hero, 0.015, "HeroOutlineTest");
    assert_eq!(outline.get_vertices().len(), hero.get_vertices().len());
    assert_eq!(outline.get_indices().len(), hero.get_indices().len());
    assert_eq!(
        outline.get_skin_influences().len(),
        hero.get_skin_influences().len()
    );
    assert_eq!(
        outline.get_morph_targets().len(),
        hero.get_morph_targets().len()
    );
}

#[test]
fn jianlai_rig_has_27_bones_and_deforms_under_both_lbs_and_dqs() {
    assert_eq!(JIANLAI_BONE_NAMES.len(), JIANLAI_BONE_COUNT);
    assert_eq!(JIANLAI_BONE_PARENTS.len(), JIANLAI_BONE_COUNT);
    assert!(JianlaiSceneController::bone_parent(0).is_none());
    for idx in 1..JIANLAI_BONE_COUNT {
        let parent: usize =
            JianlaiSceneController::bone_parent(idx).expect("non-root bone has parent");
        assert!(parent < idx);
    }
    let (mut world, mut ctrl): (World3D, JianlaiSceneController) =
        JianlaiSceneController::build_hero_scene();
    assert_eq!(world.get_skins().len(), 1);
    assert!(world.get_skins()[0].get_joints().len() >= 20);
    assert_eq!(world.get_skins()[0].get_joints().len(), JIANLAI_BONE_COUNT);
    let hero_idx: usize = ctrl.get_handles().get_hero_object_idx();
    let hero_mesh_id: usize = world.get_objects()[hero_idx].get_mesh_id();
    let base_mesh: Mesh3D = world.get_mesh_library()[hero_mesh_id].get_levels()[0].clone();
    assert_eq!(
        base_mesh.get_skin_influences().len(),
        base_mesh.get_vertices().len()
    );
    for inf in base_mesh.get_skin_influences().iter() {
        let w: [f32; 4] = inf.get_weights_0();
        let sum: f32 = w[0] + w[1] + w[2] + w[3];
        assert!((sum - 1.0).abs() < 1.0e-3);
    }
    ctrl.select_action(&mut world, JianlaiAction::FlowingSwordDance);
    ctrl.set_skinning(&mut world, SkinningMode::LinearBlend);
    for _ in 0..18usize {
        ctrl.step(&mut world, 1.0 / 30.0);
    }
    let lbs_verts: Vec<Vec3> = world
        .deformed_mesh_for_object(hero_idx)
        .expect("LBS deformed hero mesh")
        .get_vertices()
        .iter()
        .map(Vertex3D::get_position)
        .collect();
    ctrl.set_skinning(&mut world, SkinningMode::DualQuaternion);
    let dqs_verts: Vec<Vec3> = world
        .deformed_mesh_for_object(hero_idx)
        .expect("DQS deformed hero mesh")
        .get_vertices()
        .iter()
        .map(Vertex3D::get_position)
        .collect();
    let mut moved_from_bind: f32 = 0.0;
    let mut lbs_vs_dqs_diff: f32 = 0.0;
    for i in 0..base_mesh.get_vertices().len() {
        let bind_p: Vec3 = base_mesh.get_vertices()[i].get_position();
        moved_from_bind = moved_from_bind.max(lbs_verts[i].sub(bind_p).length());
        lbs_vs_dqs_diff = lbs_vs_dqs_diff.max(lbs_verts[i].sub(dqs_verts[i]).length());
    }
    assert!(
        moved_from_bind > 0.15,
        "LBS skinning should deform hero noticeably (moved={moved_from_bind})"
    );
    assert!(
        lbs_vs_dqs_diff > 1.0e-4,
        "DQS and LBS skinning should produce distinct joint volumes (diff={lbs_vs_dqs_diff})"
    );
}

#[test]
fn jianlai_shape_keys_morph_hero_outward_for_battle_aura() {
    let hero: Mesh3D = build_jianlai_hero_mesh();
    assert_eq!(hero.get_morph_targets().len(), 2);
    let mut morphed: Vec<Vertex3D> = Vec::new();
    let changed: bool = apply_morph_targets_into(
        hero.get_vertices().as_slice(),
        hero.get_morph_targets().as_slice(),
        &[1.0, 0.75],
        &mut morphed,
    );
    assert!(changed);
    assert_eq!(morphed.len(), hero.get_vertices().len());
    let mut max_delta: f32 = 0.0;
    for (i, mv) in morphed.iter().enumerate() {
        let d: f32 = mv
            .get_position()
            .sub(hero.get_vertices()[i].get_position())
            .length();
        max_delta = max_delta.max(d);
    }
    assert!(
        max_delta > 0.05,
        "Battle Aura shape key should noticeably billow robes (max_delta={max_delta})"
    );
    let (mut world, mut ctrl): (World3D, JianlaiSceneController) =
        JianlaiSceneController::build_hero_scene();
    ctrl.set_morph_aura(&mut world, 0.95);
    assert!((ctrl.metrics(&world).get_morph_aura_weight() - 0.95).abs() < 1.0e-4);
}

#[test]
fn jianlai_sword_tip_ik_and_verlet_cloth_converge_and_simulate() {
    let (mut world, mut ctrl): (World3D, JianlaiSceneController) =
        JianlaiSceneController::build_hero_scene();
    ctrl.select_action(&mut world, JianlaiAction::SkyCleavingSwordQi);
    for _ in 0..32usize {
        ctrl.step(&mut world, 1.0 / 60.0);
    }
    let m: JianlaiRigMetrics = ctrl.metrics(&world);
    assert!(m.get_ik_enabled());
    assert!(m.get_ik_iterations() >= 1);
    assert!(m.get_ik_error_m().is_finite() && m.get_ik_error_m() < 0.35);
    assert!(m.get_cloth_enabled());
    assert!(
        m.get_cloth_displacement_m() > 0.002,
        "Verlet cloth should respond dynamically to qi wind (disp={})",
        m.get_cloth_displacement_m()
    );
}

#[test]
fn jianlai_all_five_nla_actions_and_ultimates_animate_swords_qi_wave_and_niagara() {
    let (mut world, mut ctrl): (World3D, JianlaiSceneController) =
        JianlaiSceneController::build_hero_scene();
    let actions: [JianlaiAction; JIANLAI_ACTION_COUNT] = [
        JianlaiAction::InkStance,
        JianlaiAction::FlowingSwordDance,
        JianlaiAction::MyriadSwordsReturn,
        JianlaiAction::SkyCleavingSwordQi,
        JianlaiAction::CloudStepGlide,
    ];
    let mut saw_myriad_halo: bool = false;
    let mut saw_cleave_wave: bool = false;
    let mut saw_sword_trail: bool = false;
    let mut peak_particles: usize = 0;
    for action in actions {
        ctrl.select_action(&mut world, action);
        for _ in 0..75usize {
            ctrl.step(&mut world, 1.0 / 30.0);
            let m: JianlaiRigMetrics = ctrl.metrics(&world);
            peak_particles = peak_particles.max(m.get_niagara_particles());
            if action == JianlaiAction::MyriadSwordsReturn
                && m.get_flying_swords_active() == JIANLAI_MYRIAD_SWORD_COUNT
            {
                let first_idx: usize = ctrl.get_handles().get_myriad_sword_obj_indices()[0];
                let scale_x: f32 = world.get_objects()[first_idx]
                    .get_transform()
                    .get_scale()
                    .get_x();
                if scale_x > 0.3 {
                    saw_myriad_halo = true;
                }
            }
            if action == JianlaiAction::SkyCleavingSwordQi {
                let wave_idx: usize = ctrl.get_handles().get_crescent_qi_obj_idx();
                let wave_tr: Transform3D = world.get_objects()[wave_idx].get_transform();
                if wave_tr.get_scale().get_x() > 0.5 && wave_tr.get_position().get_z() > 2.0 {
                    saw_cleave_wave = true;
                }
            }
            if action == JianlaiAction::FlowingSwordDance {
                let trail_idx: usize = ctrl.get_handles().get_sword_trail_obj_idx();
                if world.get_objects()[trail_idx]
                    .get_transform()
                    .get_scale()
                    .get_x()
                    > 0.5
                {
                    saw_sword_trail = true;
                }
            }
        }
    }
    assert!(saw_myriad_halo);
    assert!(saw_cleave_wave);
    assert!(saw_sword_trail);
    assert!(peak_particles > 0);
}

#[test]
fn jianlai_all_six_blender_render_modes_and_debug_channels_render_non_zero_pixels() {
    let (mut world, mut ctrl): (World3D, JianlaiSceneController) =
        JianlaiSceneController::build_hero_scene();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let modes: [JianlaiRenderMode; JIANLAI_RENDER_MODE_COUNT] = [
        JianlaiRenderMode::InkWashDonghua,
        JianlaiRenderMode::CyclesPbr,
        JianlaiRenderMode::EeveeVolumetric,
        JianlaiRenderMode::SolidMatcap,
        JianlaiRenderMode::WireframeArmature,
        JianlaiRenderMode::ShaderDebugPass,
    ];
    for mode in modes {
        ctrl.apply_render_mode(&mut world, mode);
        assert_eq!(ctrl.metrics(&world).get_render_mode(), mode);
        let img: ImageBuffer = renderer.render_world(&mut world, 96, 64, &quality);
        assert_eq!(img.get_width(), 96);
        assert_eq!(img.get_height(), 64);
        assert!(img.get_pixels().iter().any(|px: &u8| *px > 0));
    }
    let channels: [JianlaiDebugChannel; JIANLAI_DEBUG_CHANNEL_COUNT] = [
        JianlaiDebugChannel::Normals,
        JianlaiDebugChannel::RoughnessMetallic,
        JianlaiDebugChannel::Depth,
        JianlaiDebugChannel::FreestyleInkContour,
    ];
    for ch in channels {
        ctrl.apply_debug_channel(&mut world, ch);
        assert_eq!(ctrl.metrics(&world).get_debug_channel(), ch);
    }
}

#[test]
fn jianlai_stress_vortex_has_256_sculpted_non_box_entities_and_blend_report_summary() {
    let world: World3D = JianlaiSceneController::build_stress_vortex_world();
    assert_eq!(world.get_objects().len(), JIANLAI_STRESS_VORTEX_COUNT);
    assert!(world.get_mesh_library().len() >= 3);
    for chain in world.get_mesh_library().iter() {
        let lod0: &Mesh3D = &chain.get_levels()[0];
        assert!(
            lod0.get_indices().len() > 24,
            "stress mesh `{}` must be sculpted, not a 12-tri cube",
            lod0.get_name()
        );
        assert_mesh_has_zero_degenerate_triangles(lod0, 40);
    }
    let gallery: World3D = JianlaiSceneController::build_sword_gallery_world();
    assert!(gallery.get_objects().len() >= 11);
    let report: BlendInspectionReport = BlendInspectionReport::default();
    assert!(report.capability_summary().contains("Freestyle"));
    assert!(report.capability_summary().contains("shape keys"));
}

#[test]
fn jianlai_step_and_cloth_physics_support_uncapped_sub_millisecond_dt() {
    let (mut world, mut ctrl): (World3D, JianlaiSceneController) =
        JianlaiSceneController::build_hero_scene();
    let start_t: f32 = ctrl.get_total_time_secs();
    for _ in 0..10usize {
        ctrl.step(&mut world, 0.0005);
    }
    let elapsed: f32 = ctrl.get_total_time_secs() - start_t;
    assert!(
        (elapsed - 0.005).abs() < 1.0e-4,
        "2000Hz stepping must not clamp dt up to 0.001 (elapsed={elapsed})"
    );
    let mut cloth: JianlaiClothSim = JianlaiClothSim::create();
    let (pitch, roll, hair_l, hair_r): (f32, f32, f32, f32) = cloth.step_physics(
        0.0005,
        Vec3::new(0.8, 0.0, 1.2),
        Vec3::new(0.0, 0.96, 0.0),
        Vec3::new(0.0, 1.62, 0.0),
    );
    assert!(pitch.is_finite() && roll.is_finite() && hair_l.is_finite() && hair_r.is_finite());
}
