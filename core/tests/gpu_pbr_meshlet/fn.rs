use super::*;

fn build_closed_patch_sphere_mesh(name: &str, radius: f32) -> Mesh3D {
    let mut vertices: Vec<Vertex3D> = Vec::new();
    let mut indices: Vec<[u32; 3]> = Vec::new();
    let face_axes: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ];
    let patch_grid: usize = 4;
    let cells_x: usize = 8;
    let cells_y: usize = 4;
    let total_x: f32 = (patch_grid * cells_x) as f32;
    let total_y: f32 = (patch_grid * cells_y) as f32;
    for &(normal_a, right_a, up_a) in face_axes.iter() {
        let fn_vec: Vec3 = Vec3::new(normal_a[0], normal_a[1], normal_a[2]);
        let fr_vec: Vec3 = Vec3::new(right_a[0], right_a[1], right_a[2]);
        let fu_vec: Vec3 = Vec3::new(up_a[0], up_a[1], up_a[2]);
        for py in 0..patch_grid {
            for px in 0..patch_grid {
                let base_v: u32 = vertices.len() as u32;
                let stride: u32 = (cells_x + 1) as u32;
                for iy in 0..=cells_y {
                    for ix in 0..=cells_x {
                        let gx: f32 = ((px * cells_x + ix) as f32) / total_x;
                        let gy: f32 = ((py * cells_y + iy) as f32) / total_y;
                        let sx: f32 = gx * 2.0 - 1.0;
                        let sy: f32 = gy * 2.0 - 1.0;
                        let dir: Vec3 = fn_vec
                            .add(fr_vec.scale(sx))
                            .add(fu_vec.scale(sy))
                            .normalize();
                        let pos: Vec3 = dir.scale(radius);
                        let mut vert: Vertex3D = Vertex3D::new(pos, dir);
                        vert.set_uv0([gx, gy]);
                        vert.set_tangent([right_a[0], right_a[1], right_a[2], 1.0]);
                        vertices.push(vert);
                    }
                }
                for iy in 0..cells_y {
                    for ix in 0..cells_x {
                        let row0: u32 = base_v + (iy as u32) * stride + (ix as u32);
                        let row1: u32 = row0 + stride;
                        indices.push([row0, row0 + 1, row1 + 1]);
                        indices.push([row0, row1 + 1, row1]);
                    }
                }
            }
        }
    }
    let mut mesh: Mesh3D =
        Mesh3D::from_parts(name.to_string(), vertices, indices, PbrMaterial::default());
    mesh.set_is_closed(true);
    mesh
}

fn build_diamond_pyramid_mesh(name: &str) -> Mesh3D {
    let top: Vec3 = Vec3::new(0.0, 2.0, 0.0);
    let bot: Vec3 = Vec3::new(0.0, -2.0, 0.0);
    let px: Vec3 = Vec3::new(2.0, 0.0, 0.0);
    let nx: Vec3 = Vec3::new(-2.0, 0.0, 0.0);
    let pz: Vec3 = Vec3::new(0.0, 0.0, 2.0);
    let nz: Vec3 = Vec3::new(0.0, 0.0, -2.0);
    let raw_tris: [(Vec3, Vec3, Vec3); 8] = [
        (pz, px, top),
        (px, nz, top),
        (nz, nx, top),
        (nx, pz, top),
        (px, pz, bot),
        (nz, px, bot),
        (nx, nz, bot),
        (pz, nx, bot),
    ];
    let mut vertices: Vec<Vertex3D> = Vec::with_capacity(24);
    let mut indices: Vec<[u32; 3]> = Vec::with_capacity(8);
    for (ti, &(v0, v1, v2)) in raw_tris.iter().enumerate() {
        let normal: Vec3 = v1.sub(v0).cross(v2.sub(v0)).normalize();
        let base: u32 = (ti * 3) as u32;
        vertices.push(Vertex3D::new(v0, normal));
        vertices.push(Vertex3D::new(v1, normal));
        vertices.push(Vertex3D::new(v2, normal));
        indices.push([base, base + 1, base + 2]);
    }
    let mut mesh: Mesh3D =
        Mesh3D::from_parts(name.to_string(), vertices, indices, PbrMaterial::default());
    mesh.set_is_closed(true);
    mesh
}

fn build_steering_test_world() -> (World3D, usize) {
    let mut world: World3D = World3D::default();
    let ground_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::ground_plane(
        "steer_ground",
        240.0,
        240.0,
        4,
        PbrMaterial::default(),
    )));
    let _: usize = world.spawn_object(
        "steer_ground_obj",
        ground_mesh,
        Transform3D::new(Vec3::zero(), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let car_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "steer_car_mesh",
        1.8,
        1.2,
        3.6,
        true,
        PbrMaterial::default(),
    )));
    let car_idx: usize = world.spawn_object(
        "steer_car",
        car_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    let _: bool = world.set_object_dynamic(car_idx, true);
    world.set_player_vehicle_index(Some(car_idx));
    (world, car_idx)
}

fn make_key_input(keys: &[char]) -> InputState {
    let mut input: InputState = InputState::new();
    for &ch in keys.iter() {
        input.ingest(&WindowEvent::KeyDown(
            WindowId::new(1),
            KeyEvent::new(KeyCode::Character(ch), Modifiers::default(), false),
        ));
    }
    input
}

#[test]
fn gpu_pbr_quantized_vertex_and_skin_abi_roundtrip_accuracy() {
    assert_eq!(size_of::<QuantizedVertex3D>(), 24);
    assert_eq!(size_of::<QuantizedSkinVertex3D>(), 16);
    assert_eq!(size_of::<PbrSceneUniformBlock>(), 320);
    let bmin: Vec3 = Vec3::new(-12.5, -3.2, -45.0);
    let bmax: Vec3 = Vec3::new(18.7, 9.4, 31.2);
    let bext: Vec3 = bmax.sub(bmin);
    let max_ext: f32 = bext.get_x().max(bext.get_y()).max(bext.get_z());
    let mut max_pos_err: f32 = 0.0;
    let mut max_normal_deg: f32 = 0.0;
    let mut max_uv_err: f32 = 0.0;
    for sample_idx in 0..128usize {
        let t: f32 = (sample_idx as f32) / 127.0;
        let phi: f32 = t * 6.283_185_5 * 3.0;
        let theta: f32 = (t * 2.0 - 1.0) * 1.45;
        let pos: Vec3 = Vec3::new(
            bmin.get_x() + bext.get_x() * ((sample_idx * 17 % 128) as f32 / 127.0),
            bmin.get_y() + bext.get_y() * ((sample_idx * 31 % 128) as f32 / 127.0),
            bmin.get_z() + bext.get_z() * t,
        );
        let normal: Vec3 = Vec3::new(
            theta.cos() * phi.cos(),
            theta.sin(),
            theta.cos() * phi.sin(),
        )
        .normalize();
        let ref_up: Vec3 = if normal.get_y().abs() > 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let tan_v: Vec3 = ref_up.cross(normal).normalize();
        let tan_sign: f32 = if sample_idx % 2 == 0 { 1.0 } else { -1.0 };
        let uv: [f32; 2] = [t * 2.5 - 0.5, 1.0 - t * 1.5];
        let mut src: Vertex3D = Vertex3D::new(pos, normal);
        src.set_uv0(uv);
        src.set_tangent([tan_v.get_x(), tan_v.get_y(), tan_v.get_z(), tan_sign]);
        src.set_color0([
            (sample_idx & 0xFF) as u8,
            ((sample_idx * 3) & 0xFF) as u8,
            ((sample_idx * 7) & 0xFF) as u8,
            255,
        ]);
        let tag: u8 = ((sample_idx % 250) + 1) as u8;
        let qv: QuantizedVertex3D = quantize_vertex_3d(&src, bmin, bext, tag);
        assert_eq!((qv.get_pad_flags() >> 8) as u8, tag);
        let decoded: Vertex3D = RenderGraph3D::dequantize_vertex_3d(&qv, bmin, bext);
        let pos_err: f32 = decoded.get_position().sub(pos).length();
        if pos_err > max_pos_err {
            max_pos_err = pos_err;
        }
        let chord_half: f64 = f64::from(decoded.get_normal().sub(normal).length()) * 0.5;
        let ang_deg: f32 = (2.0 * chord_half.clamp(0.0, 1.0).asin()).to_degrees() as f32;
        if ang_deg > max_normal_deg {
            max_normal_deg = ang_deg;
        }
        assert_eq!(decoded.get_tangent()[3].signum(), tan_sign.signum());
        let uv_err: f32 = (decoded.get_uv0()[0] - uv[0])
            .abs()
            .max((decoded.get_uv0()[1] - uv[1]).abs());
        if uv_err > max_uv_err {
            max_uv_err = uv_err;
        }
        assert_eq!(decoded.get_color0(), src.get_color0());
    }
    assert!(max_pos_err < 1e-4 * max_ext);
    assert!(max_normal_deg < 0.01);
    assert!(max_uv_err < 2e-3);
    let inf: MeshSkinInfluence3D =
        MeshSkinInfluence3D::new([3, 12, 47, 199], [0.7, 0.2, 0.08, 0.02], [0; 4], [0.0; 4]);
    let qskin: QuantizedSkinVertex3D = quantize_skin_vertex_3d(&inf);
    assert_eq!(qskin.get_joints(), [3, 12, 47, 199]);
    let weight_sum: u32 = qskin
        .get_weights_u8()
        .iter()
        .map(|w: &u8| u32::from(*w))
        .sum();
    assert_eq!(weight_sum, 255);
}

#[test]
fn simd_frustum_and_meshlet_normal_cone_cull_achieves_high_rejection() {
    let cam_pos: Vec3 = Vec3::new(0.0, 0.0, 12.0);
    let view: Mat4 = Mat4::look_at(cam_pos, Vec3::zero(), Vec3::new(0.0, 1.0, 0.0));
    let proj: Mat4 = Mat4::perspective(60.0_f32.to_radians(), 16.0 / 9.0, 0.2, 200.0);
    let vp: Mat4 = proj.mul(view);
    let frustum: Frustum3D = Frustum3D::from_view_proj(&vp);
    let planes: [[f32; 4]; 6] = frustum.get_planes();
    let aabb_batch: SimdAabbBatch4 = SimdAabbBatch4::new(
        [-1.0, -50.0, -1.0, -1.0],
        [-1.0, -1.0, -1.0, -1.0],
        [-1.0, -1.0, 20.0, -2.0],
        [1.0, -48.0, 1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0],
        [1.0, 1.0, 22.0, 2.0],
    );
    let f_mask: u8 = cull_aabb_batch4_simd(&planes, &aabb_batch);
    assert_eq!(f_mask, 0b1001);
    let cone_batch: SimdMeshletConeBatch4 = SimdMeshletConeBatch4 {
        center_x: [0.0, 0.0, 0.0, 1.5],
        center_y: [0.0, 0.0, 0.0, 0.0],
        center_z: [1.0, -1.0, -1.0, 0.0],
        axis_x: [0.0, 0.0, 0.0, 1.0],
        axis_y: [0.0, 0.0, 0.0, 0.0],
        axis_z: [1.0, -1.0, -1.0, 0.0],
        sin_alpha_sq: [0.04, 0.04, 4.0, 0.15],
        extent_margin: [0.1, 0.1, 0.0, 0.2],
    };
    let c_mask: u8 = cull_meshlet_cones_batch4_simd([0.0, 0.0, 12.0], &cone_batch);
    assert_eq!(c_mask, 0b1101);
    let sphere: Mesh3D = build_closed_patch_sphere_mesh("cull_sphere", 2.0);
    assert!(sphere.get_meshlets().len() >= 16);
    let grid_positions: [Vec3; 16] = [
        Vec3::new(-4.0, -2.0, 0.0),
        Vec3::new(0.0, -2.0, 0.0),
        Vec3::new(4.0, -2.0, 0.0),
        Vec3::new(26.0, -2.0, 0.0),
        Vec3::new(-4.0, 2.0, -4.0),
        Vec3::new(0.0, 2.0, -4.0),
        Vec3::new(4.0, 2.0, -4.0),
        Vec3::new(-28.0, 2.0, -4.0),
        Vec3::new(-6.0, 0.0, -10.0),
        Vec3::new(0.0, 0.0, -10.0),
        Vec3::new(6.0, 0.0, -10.0),
        Vec3::new(0.0, 0.0, 24.0),
        Vec3::new(-3.0, 1.0, -18.0),
        Vec3::new(3.0, 1.0, -18.0),
        Vec3::new(0.0, -1.0, -22.0),
        Vec3::new(32.0, 10.0, -8.0),
    ];
    let mut total_tested: u32 = 0;
    let mut total_culled: u32 = 0;
    for &pos in grid_positions.iter() {
        let model: Mat4 = Transform3D::new(pos, 0.0, Vec3::splat(1.0)).to_mat4();
        let (tested, culled): (u32, u32) = cull_meshlets_simd(
            sphere.get_meshlets().as_slice(),
            &model,
            &frustum,
            cam_pos,
            true,
        );
        total_tested = total_tested.saturating_add(tested);
        total_culled = total_culled.saturating_add(culled);
    }
    let cull_ratio: f32 = (total_culled as f32) / (total_tested.max(1) as f32);
    assert!(total_tested >= 256);
    assert!(cull_ratio >= 0.45);
    let single_model: Mat4 = Transform3D::new(Vec3::zero(), 0.0, Vec3::splat(1.0)).to_mat4();
    let bench_start: Instant = Instant::now();
    let mut checksum: u32 = 0;
    for _ in 0..50usize {
        let (_, c): (u32, u32) = cull_meshlets_simd(
            sphere.get_meshlets().as_slice(),
            &single_model,
            &frustum,
            cam_pos,
            true,
        );
        checksum = checksum.wrapping_add(c);
    }
    let avg_us: f64 = (bench_start.elapsed().as_micros() as f64) / 50.0;
    assert!(checksum > 0);
    let avg_budget_us: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        2_000.0
    } else {
        250.0
    };
    assert!(
        avg_us < avg_budget_us,
        "SIMD meshlet culling took {avg_us:.2}us (budget={avg_budget_us:.1}us)"
    );
}

#[test]
fn pbr_sort_key_64bit_and_automatic_hardware_instancing_coalescing() {
    let mut scratch: GpuPbrBatcherScratch3D = GpuPbrBatcherScratch3D::default();
    let mut instances: Vec<GpuPbrInstance3D> = Vec::new();
    let mut batches: Vec<GpuPbrDrawBatch> = Vec::new();
    for idx in 0..256usize {
        let alpha_pass: u8 = if idx % 8 == 0 { 1 } else { 0 };
        let pso_variant: u8 = if alpha_pass != 0 {
            PBR_PSO_VARIANT_ALPHA_BLEND
        } else if idx % 4 == 1 {
            PBR_PSO_VARIANT_SKINNED
        } else {
            PBR_PSO_VARIANT_OPAQUE
        };
        let mesh_id: u32 = (idx % 4) as u32;
        let mat_id: u32 = (idx % 3) as u32;
        let lod: u8 = (idx % 2) as u8;
        let depth_q16: u16 = (((idx * 257) % 65_535) as u16).max(1);
        let key: u64 = pack_pbr_sort_key(alpha_pass, pso_variant, mat_id, mesh_id, lod, depth_q16);
        let inst: GpuPbrInstance3D = GpuPbrInstance3D::new(
            Mat4::identity().get_elements(),
            [0.0, 0.0, 0.0, f32::from_bits(idx as u32)],
            [1.0, 1.0, 1.0, f32::from(lod)],
            [mat_id, 0, 0, u32::from(pso_variant)],
        );
        scratch.get_mut_entries().push(PbrSortEntry3D {
            sort_key: key,
            index_start: mesh_id * 360 + u32::from(lod) * 180,
            index_count: 180,
            base_vertex: 0,
            material_index: mat_id,
            pso_variant,
            lod_level: lod,
            instance: inst,
        });
    }
    let batch_count: u32 = coalesce_pbr_batches_into(&mut scratch, &mut instances, &mut batches);
    assert_eq!(instances.len(), 256);
    assert!(batch_count <= 25);
    assert_eq!(batches.len(), batch_count as usize);
    let total_insts: u32 = batches
        .iter()
        .map(|b: &GpuPbrDrawBatch| b.get_instance_count())
        .sum();
    assert_eq!(total_insts, 256);
    let mut seen_alpha: bool = false;
    for b in batches.iter() {
        let is_alpha: bool = b.get_pso_variant() == PBR_PSO_VARIANT_ALPHA_BLEND;
        if is_alpha {
            seen_alpha = true;
        } else {
            assert!(!seen_alpha);
        }
    }
    let inst_cap: usize = instances.capacity();
    let batch_cap: usize = batches.capacity();
    let batch_count_second: u32 =
        coalesce_pbr_batches_into(&mut scratch, &mut instances, &mut batches);
    assert_eq!(batch_count_second, batch_count);
    assert_eq!(instances.capacity(), inst_cap);
    assert_eq!(batches.capacity(), batch_cap);
}

#[test]
fn gpu_upload_belt_strict_4mib_and_1500us_caps_and_triple_ring_recycling() {
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    assert_eq!(belt.get_max_bytes_per_frame(), 4 * 1024 * 1024);
    assert_eq!(belt.get_max_time_us_per_frame(), 1_500);
    for slot in 0u32..32u32 {
        let tail: GpuTextureMipUpload = GpuTextureMipUpload {
            texture_slot: slot,
            mip_level: 6,
            total_mip_levels: 7,
            is_srgb: true,
            min_lod_clamp: 6,
            width: 8,
            height: 8,
            rgba8: vec![200u8; 8 * 8 * 4],
        };
        let _: GpuUploadTicket = belt.enqueue_mip_upload(StreamPriority::Critical, tail);
        let mid: GpuTextureMipUpload = GpuTextureMipUpload {
            texture_slot: slot,
            mip_level: 2,
            total_mip_levels: 7,
            is_srgb: true,
            min_lod_clamp: 2,
            width: 128,
            height: 128,
            rgba8: vec![128u8; 128 * 128 * 4],
        };
        let _: GpuUploadTicket = belt.enqueue_mip_upload(StreamPriority::VisibleHigh, mid);
        let full: GpuTextureMipUpload = GpuTextureMipUpload {
            texture_slot: slot,
            mip_level: 0,
            total_mip_levels: 7,
            is_srgb: true,
            min_lod_clamp: 0,
            width: 512,
            height: 512,
            rgba8: vec![64u8; 512 * 512 * 4],
        };
        let _: GpuUploadTicket = belt.enqueue_mip_upload(StreamPriority::PrefetchMedium, full);
    }
    let mut out_mips: Vec<GpuTextureMipUpload> = Vec::new();
    let mut first_frame_mips: Vec<u8> = Vec::new();
    let mut seen_ring_slots: [bool; 3] = [false; 3];
    let mut frames: u64 = 0;
    while belt.get_deferred_count() > 0 && frames < 64 {
        belt.begin_frame();
        frames += 1;
        let ring: usize = belt.active_ring_slot() as usize;
        assert!(ring < 3);
        seen_ring_slots[ring] = true;
        out_mips.clear();
        let drained: usize = belt.drain_mip_uploads_into(&mut out_mips);
        assert!(drained <= GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME);
        assert!(belt.get_frame_bytes_used() <= GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME);
        assert!(belt.get_frame_time_us_used() <= GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME);
        if frames == 1 {
            for u in out_mips.iter() {
                first_frame_mips.push(u.get_mip_level());
            }
        }
        belt.signal_gpu_fence(frames);
    }
    assert_eq!(belt.get_deferred_count(), 0);
    assert!(frames >= 6);
    assert!(seen_ring_slots[0] && seen_ring_slots[1] && seen_ring_slots[2]);
    assert!(first_frame_mips.len() >= 32);
    for &lvl in &first_frame_mips[..32] {
        assert_eq!(lvl, 6);
    }
    let snap: GpuUploadBeltTelemetry = belt.telemetry_snapshot();
    assert!(snap.get_frame_cap_hits() > 0);
    assert!(snap.get_total_bytes_uploaded() > 20 * 1024 * 1024);
    let mut timed_belt: GpuUploadBelt = GpuUploadBelt::default();
    timed_belt.begin_frame();
    for i in 0u32..10u32 {
        let _: GpuUploadTicket = timed_belt.enqueue(
            i,
            GpuUploadKind::MaterialTable,
            StreamPriority::Critical,
            1024,
            0,
        );
    }
    let mut drained_tickets: Vec<GpuUploadTicket> = Vec::new();
    let _: usize = timed_belt.drain_within_budget_timed(&mut drained_tickets, 600);
    assert_eq!(drained_tickets.len(), 2);
    assert!(timed_belt.get_frame_time_us_used() <= GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME);
    assert_eq!(timed_belt.get_deferred_count(), 8);
}

#[test]
fn world3d_pick_object_ray_exact_triangle_hit_and_aabb_corner_miss() {
    let mut world: World3D = World3D::default();
    let diamond_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(
        build_diamond_pyramid_mesh("diamond"),
    ));
    let back_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "back_wall",
        8.0,
        8.0,
        1.0,
        false,
        PbrMaterial::default(),
    )));
    let diamond_obj: usize = world.spawn_object(
        "front_diamond",
        diamond_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    let back_obj: usize = world.spawn_object(
        "back_box",
        back_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, -6.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    world.set_camera(Camera3D {
        position: Vec3::new(0.0, 0.0, 10.0),
        yaw: -FRAC_PI_2,
        pitch: 0.0,
        fov_deg: 60.0,
        near: 0.1,
        far: 100.0,
    });
    let center_hit: ScenePickHit3D = world.pick_object_ray(0.5, 0.5, 1.0).unwrap();
    assert_eq!(center_hit.get_object_index(), diamond_obj);
    assert!((center_hit.get_distance() - 8.0).abs() < 0.05);
    assert!(center_hit.get_world_normal().get_z() > 0.4);
    let corner_hit: ScenePickHit3D = world.pick_object_ray(0.65, 0.35, 1.0).unwrap();
    assert_eq!(corner_hit.get_object_index(), back_obj);
    assert!(corner_hit.get_distance() > 14.0);
    let sky_miss: Option<ScenePickHit3D> = world.pick_object_ray(0.99, 0.01, 1.0);
    assert!(sky_miss.is_none());
}

#[test]
fn world3d_build_gpu_pbr_scene_pass_into_zero_alloc_lod_cull_and_mip_stream() {
    let mut world: World3D = World3D::default();
    let tex: Texture2D3D = Texture2D3D::from_rgba8(
        "albedo_mip_tex",
        64,
        64,
        vec![196u8; 64 * 64 * 4],
        TextureColorSpace::Srgb,
        true,
    )
    .unwrap();
    world.get_mut_textures().push(tex);
    let sphere_m: usize = world.register_mesh(MeshLodChain::from_mesh(
        build_closed_patch_sphere_mesh("pbr_sphere", 0.9),
    ));
    let box_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "pbr_box",
        1.4,
        1.4,
        1.4,
        false,
        PbrMaterial::default(),
    )));
    let car_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::sports_car(
        "pbr_car",
        PbrMaterial::default(),
    )));
    let mesh_ids: [usize; 3] = [sphere_m, box_m, car_m];
    let mats: [PbrMaterial; 3] = [
        PbrMaterial::pbr(Color::hex(0x38BDF8), 0.15, 0.32, 0.5),
        PbrMaterial::metallic(Color::hex(0xF59E0B), 0.22),
        PbrMaterial::dielectric(Color::hex(0x10B981), 0.65),
    ];
    for idx in 0..256usize {
        let gx: f32 = ((idx % 16) as f32 - 7.5) * 3.0;
        let gz: f32 = -((idx / 16) as f32) * 3.2 - 4.0;
        let _: usize = world.spawn_object(
            &format!("pbr_obj_{idx}"),
            mesh_ids[idx % 3],
            Transform3D::new(Vec3::new(gx, 0.0, gz), 0.0, Vec3::splat(1.0)),
            mats[idx % 3],
            true,
        );
    }
    let _: usize = world.add_point_light(PointLight3D::new(
        Vec3::new(0.0, 5.0, -10.0),
        Color::hex(0x38BDF8),
        3.0,
        24.0,
    ));
    world.set_camera(Camera3D {
        position: Vec3::new(0.0, 6.0, 12.0),
        yaw: -FRAC_PI_2,
        pitch: -0.18,
        fov_deg: 60.0,
        near: 0.2,
        far: 240.0,
    });
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass: GpuPbrScenePass = GpuPbrScenePass::default();
    let mut saw_mip_upload: bool = false;
    for _ in 0..10usize {
        belt.begin_frame();
        world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass);
        if !pass.get_texture_uploads().is_empty() {
            saw_mip_upload = true;
        }
    }
    assert!(saw_mip_upload);
    let mesh_ptr: *const GpuPbrMeshBuffer = Arc::as_ptr(pass.get_mesh_buffer());
    let inst_cap: usize = pass.get_instances().capacity();
    let batch_cap: usize = pass.get_draw_batches().capacity();
    let mat_cap: usize = pass.get_materials().capacity();
    let light_cap: usize = pass.get_local_lights().capacity();
    for _ in 0..5usize {
        belt.begin_frame();
        world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass);
        assert_eq!(Arc::as_ptr(pass.get_mesh_buffer()), mesh_ptr);
        assert_eq!(pass.get_instances().capacity(), inst_cap);
        assert_eq!(pass.get_draw_batches().capacity(), batch_cap);
        assert_eq!(pass.get_materials().capacity(), mat_cap);
        assert_eq!(pass.get_local_lights().capacity(), light_cap);
    }
    assert!(pass.get_instances().len() >= 100);
    assert!(pass.get_draw_batches().len() <= 25);
    assert_eq!(pass.get_local_lights().len(), 1);
    let stats: GpuPbrCullStats = pass.get_stats();
    assert!(stats.get_meshlets_tested() > 0);
    assert!(stats.get_meshlets_culled() > 0);
    assert_eq!(
        stats.get_draw_call_count(),
        pass.get_draw_batches().len() as u32
    );
    assert!(stats.get_uploaded_bytes() <= GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME);
    assert!(stats.get_upload_time_us() <= GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME);
    assert!(world.load_blend_bytes(b"NOT_A_BLEND_FILE").is_err());
    assert!(world.load_euv3d_bytes(b"NOT_EUV3D").is_err());
}

#[test]
fn pbr_shaders_all_four_dialects_and_metal_hardware_pso_compilation() {
    let dialects: [GpuShaderLanguage3D; 4] = [
        GpuShaderLanguage3D::Msl,
        GpuShaderLanguage3D::GlslEs3,
        GpuShaderLanguage3D::Hlsl,
        GpuShaderLanguage3D::Wgsl,
    ];
    for &lang in dialects.iter() {
        let (vert_src, frag_src): (&str, &str) = RenderGraph3D::pbr_scene_shader_source_pair(lang);
        assert!(!vert_src.is_empty());
        assert!(!frag_src.is_empty());
        assert!(vert_src.contains("65535.0"));
        assert!(frag_src.contains("ibl_sh") || frag_src.contains("u_ibl_sh"));
    }
    assert!(MSL_PBR_SCENE_SHADER.contains("dfdx"));
    assert!(MSL_PBR_SCENE_SHADER.contains("euv_pbr_scene_vert"));
    assert!(MSL_PBR_SCENE_SHADER.contains("euv_pbr_scene_frag"));
    assert!(GLSL_ES3_PBR_SKY_VERT_SHADER.contains("#version 300 es"));
    assert!(GLSL_ES3_PBR_SKY_FRAG_SHADER.contains("#version 300 es"));
    assert!(GLSL_ES3_PBR_SCENE_VERT_SHADER.contains("#version 300 es"));
    assert!(GLSL_ES3_PBR_SCENE_FRAG_SHADER.contains("dFdx"));
    assert!(HLSL_PBR_SCENE_SHADER.contains("ddx"));
    assert!(HLSL_PBR_SCENE_SHADER.contains("PbrSceneVS"));
    assert!(HLSL_PBR_SCENE_SHADER.contains("PbrScenePS"));
    assert!(WGSL_PBR_SCENE_SHADER.contains("dpdx"));
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
        if driver.get_adapter().get_hardware_verified() {
            hydrate_metal_scene_3d_pipelines_if_needed(&mut driver);
            assert_eq!(driver.pbr_scene_pipeline_ready_count(), 4);
        }
    }
}

#[test]
fn world3d_vehicle_reverse_steering_matches_ackermann_physics() {
    let actions: ActionMap = ActionMap::default();
    let cases: [(&[char], f32, f32, f32); 4] = [
        (&['w', 'a'], 1.0, -1.0, -1.0),
        (&['w', 'd'], -1.0, 1.0, -1.0),
        (&['s', 'a'], -1.0, -1.0, 1.0),
        (&['s', 'd'], 1.0, 1.0, 1.0),
    ];
    for &(keys, expected_yaw_sign, expected_dx_sign, expected_dz_sign) in cases.iter() {
        let (mut world, car_idx): (World3D, usize) = build_steering_test_world();
        let input: InputState = make_key_input(keys);
        for _ in 0..4usize {
            world.step_simulation(0.05, &input, &actions);
        }
        let tf: Transform3D = world.get_objects()[car_idx].get_transform();
        assert!(tf.get_yaw_rad() * expected_yaw_sign > 0.05);
        assert!(tf.get_position().get_x() * expected_dx_sign > 0.02);
        assert!(tf.get_position().get_z() * expected_dz_sign > 0.5);
    }
    let (mut world_left, car_left): (World3D, usize) = build_steering_test_world();
    let left_only: InputState = make_key_input(&['a']);
    world_left.step_simulation(0.05, &left_only, &actions);
    assert!(
        world_left.get_objects()[car_left]
            .get_transform()
            .get_yaw_rad()
            .abs()
            < 1e-4
    );
    assert!(world_left.player_front_steer_rad() > 0.1);
    let (mut world_right, car_right): (World3D, usize) = build_steering_test_world();
    let right_only: InputState = make_key_input(&['d']);
    world_right.step_simulation(0.05, &right_only, &actions);
    assert!(
        world_right.get_objects()[car_right]
            .get_transform()
            .get_yaw_rad()
            .abs()
            < 1e-4
    );
    assert!(world_right.player_front_steer_rad() < -0.1);
}

#[test]
fn glsl_es3_pbr_shaders_avoid_es310_builtins() {
    let shaders: [&str; 4] = [
        GLSL_ES3_PBR_SKY_VERT_SHADER,
        GLSL_ES3_PBR_SKY_FRAG_SHADER,
        GLSL_ES3_PBR_SCENE_VERT_SHADER,
        GLSL_ES3_PBR_SCENE_FRAG_SHADER,
    ];
    let forbidden: [&str; 6] = [
        "unpackUnorm4x8",
        "packUnorm4x8",
        "unpackSnorm4x8",
        "packSnorm4x8",
        "bitfieldExtract",
        "bitfieldInsert",
    ];
    for shader_src in shaders {
        assert!(shader_src.starts_with("#version 300 es"));
        for builtin_name in forbidden {
            assert!(
                !shader_src.contains(builtin_name),
                "GLSL ES 3.00 shader must not contain ES 3.10+ builtin {builtin_name}"
            );
        }
    }
    assert!(GLSL_ES3_PBR_SCENE_VERT_SHADER.contains("unpack_unorm4x8_es3"));
}

#[test]
fn distinct_worlds_emit_globally_unique_pbr_and_world3d_mesh_revisions() {
    let mut world_first: World3D = World3D::default();
    let mesh_first: usize = world_first.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "cube_first",
        1.0,
        1.0,
        1.0,
        false,
        PbrMaterial::default(),
    )));
    let _: usize = world_first.spawn_object(
        "CubeFirst",
        mesh_first,
        Transform3D::new(Vec3::new(0.0, 0.0, -4.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    let mut world_second: World3D = World3D::default();
    let mesh_second: usize = world_second.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "cube_second",
        2.0,
        2.0,
        2.0,
        false,
        PbrMaterial::default(),
    )));
    let _: usize = world_second.spawn_object(
        "CubeSecond",
        mesh_second,
        Transform3D::new(Vec3::new(0.0, 0.0, -4.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass_first: GpuPbrScenePass = GpuPbrScenePass::default();
    let mut pass_second: GpuPbrScenePass = GpuPbrScenePass::default();
    belt.begin_frame();
    world_first.build_gpu_pbr_scene_pass_into((640, 360), &quality, &mut belt, &mut pass_first);
    belt.begin_frame();
    world_second.build_gpu_pbr_scene_pass_into((640, 360), &quality, &mut belt, &mut pass_second);
    let rev_first: u64 = pass_first.get_mesh_buffer().get_revision();
    let rev_second: u64 = pass_second.get_mesh_buffer().get_revision();
    assert!(rev_first > 0);
    assert!(rev_second > 0);
    assert_ne!(rev_first, rev_second);
    let world_rev_first: u64 = World3D::allocate_gpu_mesh_revision();
    let world_rev_second: u64 = World3D::allocate_gpu_mesh_revision();
    assert!(world_rev_first > 0);
    assert!(world_rev_second > 0);
    assert_ne!(world_rev_first, world_rev_second);
}

#[test]
fn gpu_pbr_and_metal_scene_shaders_enforce_clear_air_fog_and_ocean_ripples() {
    assert!(MSL_GPU_SCENE_SHADER.contains("clamp(fog_t, 0.0, 0.88)"));
    assert!(MSL_GPU_SCENE_SHADER.contains("1.0 / (1.0 + fw_xz * 0.42)"));
    assert!(MSL_GPU_SCENE_SHADER.contains("smoothstep(65.0, 260.0, dist) * 0.65"));
    assert!(MSL_GPU_SCENE_SHADER.contains("float p4 ="));
    assert!(MSL_PBR_SCENE_SHADER.contains("clamp(fog_t, 0.0f, 0.85f)"));
    assert!(GLSL_ES3_PBR_SCENE_FRAG_SHADER.contains("clamp(fog_t, 0.0, 0.85)"));
    assert!(HLSL_PBR_SCENE_SHADER.contains("clamp(fog_t, 0.0, 0.85)"));
    assert!(WGSL_PBR_SCENE_SHADER.contains("clamp(fog_t, 0.0, 0.85)"));
    assert!(WGSL_PBR_SCENE_SHADER.contains("let srgb ="));
}

#[test]
fn tsr_upscaler_simd_1to1_and_subnative_paths_are_deterministic_and_preserve_sky() {
    fn build_scene(w: usize, h: usize) -> (Vec<u8>, Vec<f32>) {
        let mut rgba: Vec<u8> = Vec::with_capacity(w * h * 4);
        let mut depth: Vec<f32> = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                if y < h / 2 {
                    rgba.extend_from_slice(&[90, 165, 235, 255]);
                    depth.push(0.0);
                } else {
                    let r: u8 = ((x * 7 + y * 5) & 0xFF) as u8;
                    let g: u8 = ((x * 3 + y * 11 + 40) & 0xFF) as u8;
                    let b: u8 = ((x * 5 + y * 9 + 80) & 0xFF) as u8;
                    rgba.extend_from_slice(&[r, g, b, 255]);
                    depth.push(0.04 + ((y - h / 2) as f32) * 0.005);
                }
            }
        }
        (rgba, depth)
    }
    let (src_1to1, dep_1to1): (Vec<u8>, Vec<f32>) = build_scene(32, 16);
    let vp: Mat4 = Mat4::identity();
    let mut tsr_a: TsrUpscaler = TsrUpscaler::default();
    let mut tsr_b: TsrUpscaler = TsrUpscaler::default();
    let mut out_a: Vec<u8> = Vec::new();
    let mut out_b: Vec<u8> = Vec::new();
    for (jx, jy) in [
        (0.0_f32, 0.0_f32),
        (0.25_f32, -0.25_f32),
        (-0.125_f32, 0.125_f32),
    ] {
        let params: TsrFrameParams = TsrFrameParams {
            src_width: 32,
            src_height: 16,
            dst_width: 32,
            dst_height: 16,
            camera_position: Vec3::new(0.0, 2.0, 5.0),
            camera_forward: Vec3::new(0.0, 0.0, -1.0),
            camera_right_scaled: Vec3::new(1.0, 0.0, 0.0),
            camera_up_scaled: Vec3::new(0.0, 0.5, 0.0),
            view_projection: vp,
            jitter_offset: (jx, jy),
            sharpness: TSR_DEFAULT_SHARPNESS,
        };
        tsr_a.upscale_rgba(&src_1to1, &dep_1to1, &params, &mut out_a);
        tsr_b.upscale_rgba(&src_1to1, &dep_1to1, &params, &mut out_b);
        assert_eq!(out_a, out_b);
        assert_eq!(out_a.len(), 32 * 16 * 4);
        for x in 0..32 {
            let off: usize = (2 * 32 + x) * 4;
            assert_eq!(&out_a[off..(off + 4)], &[90, 165, 235, 255]);
        }
    }
    let (src_sub, dep_sub): (Vec<u8>, Vec<f32>) = build_scene(24, 12);
    let sub_params: TsrFrameParams = TsrFrameParams {
        src_width: 24,
        src_height: 12,
        dst_width: 36,
        dst_height: 18,
        camera_position: Vec3::new(0.0, 2.0, 5.0),
        camera_forward: Vec3::new(0.0, 0.0, -1.0),
        camera_right_scaled: Vec3::new(1.0, 0.0, 0.0),
        camera_up_scaled: Vec3::new(0.0, 0.5, 0.0),
        view_projection: vp,
        jitter_offset: (0.125, -0.125),
        sharpness: TSR_DEFAULT_SHARPNESS,
    };
    tsr_a.upscale_rgba(&src_sub, &dep_sub, &sub_params, &mut out_a);
    tsr_b.upscale_rgba(&src_sub, &dep_sub, &sub_params, &mut out_b);
    assert_eq!(out_a, out_b);
    assert_eq!(out_a.len(), 36 * 18 * 4);
    for px in out_a.as_chunks::<4>().0 {
        assert_eq!(px[3], 255);
    }
    let nan_params: TsrFrameParams = TsrFrameParams {
        src_width: 24,
        src_height: 12,
        dst_width: 24,
        dst_height: 12,
        camera_position: Vec3::new(0.0, 2.0, 5.0),
        camera_forward: Vec3::new(0.0, 0.0, -1.0),
        camera_right_scaled: Vec3::new(1.0, 0.0, 0.0),
        camera_up_scaled: Vec3::new(0.0, 0.5, 0.0),
        view_projection: vp,
        jitter_offset: (f32::NAN, f32::INFINITY),
        sharpness: f32::NAN,
    };
    tsr_a.upscale_rgba(&src_sub, &dep_sub, &nan_params, &mut out_a);
    assert_eq!(out_a.len(), 24 * 12 * 4);
    let huge_params: TsrFrameParams = TsrFrameParams {
        src_width: 24,
        src_height: 12,
        dst_width: 16_384,
        dst_height: 16_384,
        camera_position: Vec3::new(0.0, 2.0, 5.0),
        camera_forward: Vec3::new(0.0, 0.0, -1.0),
        camera_right_scaled: Vec3::new(1.0, 0.0, 0.0),
        camera_up_scaled: Vec3::new(0.0, 0.5, 0.0),
        view_projection: vp,
        jitter_offset: (0.0, 0.0),
        sharpness: 0.2,
    };
    tsr_a.upscale_rgba(&src_sub, &dep_sub, &huge_params, &mut out_a);
    assert!(out_a.is_empty());
}

#[test]
fn water3d_far_horizon_30_frame_temporal_strobe_and_nyquist_zero_gate() {
    fn luma_at(rgba: &[u8], idx: usize) -> f32 {
        let off: usize = idx * 4;
        0.2126 * (rgba[off] as f32)
            + 0.7152 * (rgba[off + 1] as f32)
            + 0.0722 * (rgba[off + 2] as f32)
    }
    let width: u32 = 480;
    let height: u32 = 270;
    let width_u: usize = width as usize;
    let height_u: usize = height as usize;
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    for _ in 0..30usize {
        sim.step(1.0 / 60.0);
    }
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    sim.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut prev_buf: Vec<u8> = Vec::with_capacity(width_u * height_u * 4);
    let mut curr_buf: Vec<u8> = Vec::with_capacity(width_u * height_u * 4);
    let (rw, rh): (u32, u32) =
        renderer.render_snapshot_into_vec(&snap, width, height, &mut prev_buf);
    assert_eq!((rw, rh), (width, height));
    let horizon_y: usize = ((height_u as f32) * 0.56) as usize;
    let water_h: usize = height_u.saturating_sub(horizon_y).max(1);
    let far_y0: usize = horizon_y + 2;
    let far_y1: usize = (horizon_y + (water_h * 20) / 100).min(height_u.saturating_sub(2));
    let mut deltas: Vec<f32> = Vec::new();
    let mut sum_delta: f64 = 0.0;
    let mut strobe_pixels: usize = 0;
    let mut sample_count: usize = 0;
    let buoy_x_min: usize = (width_u * 12) / 100;
    let buoy_x_max: usize = (width_u * 28) / 100;
    let boat_x_min: usize = (width_u * 62) / 100;
    let boat_x_max: usize = (width_u * 88) / 100;
    for _ in 0..30usize {
        sim.step(1.0 / 60.0);
        sim.capture_snapshot_into(&mut snap);
        let (_, _): (u32, u32) =
            renderer.render_snapshot_into_vec(&snap, width, height, &mut curr_buf);
        for row_y in far_y0..far_y1 {
            let row_off: usize = row_y * width_u;
            for col_x in 4..width_u.saturating_sub(4) {
                if (col_x >= buoy_x_min && col_x <= buoy_x_max)
                    || (col_x >= boat_x_min && col_x <= boat_x_max)
                {
                    continue;
                }
                let idx: usize = row_off + col_x;
                let diff: f32 = (luma_at(&curr_buf, idx) - luma_at(&prev_buf, idx)).abs();
                sum_delta += f64::from(diff);
                deltas.push(diff);
                if diff > 12.0 {
                    strobe_pixels += 1;
                }
                sample_count += 1;
            }
        }
        prev_buf.copy_from_slice(&curr_buf);
    }
    deltas.sort_by(|a: &f32, b: &f32| a.total_cmp(b));
    let mean_delta: f64 = sum_delta / (sample_count.max(1) as f64);
    let p99_idx: usize = ((deltas.len().saturating_sub(1)) * 99) / 100;
    let p99_delta: f32 = deltas.get(p99_idx).copied().unwrap_or(0.0);
    let strobe_ratio: f64 = (strobe_pixels as f64) / (sample_count.max(1) as f64);
    assert!(
        mean_delta < 1.8,
        "far_temporal_mean_delta={mean_delta:.3} exceeded 1.8"
    );
    assert!(
        p99_delta < 12.0,
        "far_temporal_p99_delta={p99_delta:.3} exceeded 12.0"
    );
    assert!(
        strobe_ratio < 0.015,
        "far_strobe_pct={:.4}% exceeded 1.5%",
        strobe_ratio * 100.0
    );
    let near_y0: usize = (height_u * 78) / 100;
    let near_y1: usize = height_u.saturating_sub(4);
    let mut near_grad_sum: f64 = 0.0;
    let mut near_grad_cnt: usize = 0;
    for row_y in near_y0..near_y1 {
        let row_off: usize = row_y * width_u;
        for col_x in 4..width_u.saturating_sub(4) {
            let idx: usize = row_off + col_x;
            let gx: f32 = (luma_at(&curr_buf, idx + 1) - luma_at(&curr_buf, idx - 1)).abs();
            let gy: f32 =
                (luma_at(&curr_buf, idx + width_u) - luma_at(&curr_buf, idx - width_u)).abs();
            near_grad_sum += f64::from(gx + gy);
            near_grad_cnt += 1;
        }
    }
    let near_contrast: f64 = near_grad_sum / (near_grad_cnt.max(1) as f64);
    assert!(
        near_contrast > 3.5,
        "near water contrast collapsed to {near_contrast:.3}"
    );
    let mut ocean_r_sum: f64 = 0.0;
    let mut ocean_g_sum: f64 = 0.0;
    let mut ocean_b_sum: f64 = 0.0;
    let mut ocean_cnt: usize = 0;
    for row_y in (horizon_y + 4)..height_u.saturating_sub(4) {
        let row_off: usize = row_y * width_u;
        for col_x in 4..width_u.saturating_sub(4) {
            let off: usize = (row_off + col_x) * 4;
            ocean_r_sum += f64::from(curr_buf[off]);
            ocean_g_sum += f64::from(curr_buf[off + 1]);
            ocean_b_sum += f64::from(curr_buf[off + 2]);
            ocean_cnt += 1;
        }
    }
    let ocean_avg_r: f64 = ocean_r_sum / (ocean_cnt.max(1) as f64);
    let ocean_avg_g: f64 = ocean_g_sum / (ocean_cnt.max(1) as f64);
    let ocean_avg_b: f64 = ocean_b_sum / (ocean_cnt.max(1) as f64);
    assert!(
        ocean_avg_b > 95.0
            && ocean_avg_b < 165.0
            && ocean_avg_g > 72.0
            && ocean_avg_b > ocean_avg_r + 25.0,
        "3D water ocean must remain rich deep sapphire without darkening or washing out: rgb=({ocean_avg_r:.1}, {ocean_avg_g:.1}, {ocean_avg_b:.1})"
    );
}

#[test]
fn gpu_ocean_and_racing_shaders_enforce_nyquist_toksvig_and_realistic_palette_parity() {
    for ocean_src in [MSL_GPU_SCENE_SHADER, GLSL_ES3_SCENE_OCEAN_FRAG] {
        assert!(ocean_src.contains("-0.5 * nyq * nyq"));
        assert!(ocean_src.contains("px_span_z"));
        assert!(ocean_src.contains("normal_var"));
        assert!(ocean_src.contains("ndf1"));
    }
    for standalone_ocean in [
        WGSL_FLUID_OCEAN_SHADER,
        MSL_FLUID_OCEAN_SHADER,
        GLSL_ES3_FLUID_OCEAN_FRAGMENT_SHADER,
    ] {
        assert!(standalone_ocean.contains("fresnel"));
    }
    let windows_mesh: &str = include_str!("../../src/platform/windows/const.rs")
        .split_once("HLSL_SCENE_3D_SHADER: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    for (shader, eligibility, direct, strength) in [
        (
            MSL_GPU_SCENE_SHADER,
            "in.detail_mode < 0.5 && in.submat_mode < 1.5",
            "cc_ndf * cc_f * 0.32 * clearcoat",
            "clearcoat = 1.0",
        ),
        (
            GLSL_ES3_SCENE_3D_MESH_FRAG,
            "v_detail_mode < 0.5 && v_submat_mode < 1.5",
            "cc_ndf * cc_f * clearcoat * 0.32",
            "clearcoat = 1.0",
        ),
        (
            windows_mesh,
            "detail_mode < 0.5 && submat_mode < 1.5",
            "cc_ndf * cc_f * clearcoat * 0.32",
            "? 1.0 : 0.0",
        ),
    ] {
        assert!(shader.contains(eligibility), "missing {eligibility}");
        assert!(shader.contains("metallic > 0.22 || roughness < 0.36"));
        assert!(shader.contains(strength));
        assert!(shader.contains(direct));
        assert!(shader.contains("clearcoat * 0.94"));
    }
    for racing_src in [MSL_GPU_SCENE_SHADER, GLSL_ES3_SCENE_3D_MESH_FRAG] {
        assert!(racing_src.contains("base_col * 0.94"));
        assert!(racing_src.contains("0.012, 0.014, 0.018"));
        assert!(racing_src.contains("1.28, 0.88, 0.42"));
        assert!(racing_src.contains("0.84, 0.87, 0.92"));
        assert!(racing_src.contains("0.068, 0.165, 0.056"));
        assert!(racing_src.contains("0.018, 0.165, 0.205"));
        assert!(racing_src.contains("1.0 / (1.0 + fw_xz * 0.42)"));
    }
}

#[test]
fn pbr_scene_view_proj_is_zero_one_on_zo_backends() {
    let mut world: World3D = World3D::default();
    let box_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "zo_box",
        1.0,
        1.0,
        1.0,
        false,
        PbrMaterial::default(),
    )));
    let _: usize = world.spawn_object(
        "zo_obj",
        box_m,
        Transform3D::new(Vec3::new(0.0, 0.0, -2.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    let near: f32 = 0.25;
    let far: f32 = 100.0;
    world.set_camera(Camera3D {
        position: Vec3::zero(),
        yaw: -FRAC_PI_2,
        pitch: 0.0,
        fov_deg: 60.0,
        near,
        far,
    });
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass: GpuPbrScenePass = GpuPbrScenePass::default();
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass);
    let uniform: PbrSceneUniformBlock = build_pbr_scene_uniform_block(&pass, 0, 0, [0, 0, 0, 0]);
    let mut gl_mat: Mat4 = Mat4::identity();
    gl_mat.set_elements(pass.get_view_proj());
    let mut zo_mat: Mat4 = Mat4::identity();
    zo_mat.set_elements(uniform.get_view_proj());
    let close_pt: Vec3 = Vec3::new(0.0, 0.0, -(1.2 * near));
    let gl_clip: [f32; 4] = gl_mat.mul_point4(close_pt);
    let zo_clip: [f32; 4] = zo_mat.mul_point4(close_pt);
    let gl_ndc_z: f32 = gl_clip[2] / gl_clip[3];
    let zo_ndc_z: f32 = zo_clip[2] / zo_clip[3];
    assert!(gl_ndc_z < 0.0 && gl_ndc_z > -1.0);
    assert!(zo_ndc_z > 0.0 && zo_ndc_z < 1.0);
    assert!((zo_ndc_z - (gl_ndc_z * 0.5 + 0.5)).abs() < 1.0e-5);
    let near_clip: [f32; 4] = zo_mat.mul_point4(Vec3::new(0.0, 0.0, -near));
    let far_clip: [f32; 4] = zo_mat.mul_point4(Vec3::new(0.0, 0.0, -far));
    assert!((near_clip[2] / near_clip[3]).abs() < 1.0e-4);
    assert!(((far_clip[2] / far_clip[3]) - 1.0).abs() < 1.0e-4);
}

#[test]
fn object_bvh4_culling_matches_flat_across_32_city_camera_poses() {
    let mut world: World3D = World3D::create_open_world_city();
    assert!(world.get_objects().len() >= OBJECT_BVH4_MIN_OBJECTS);
    let mut belt_bvh: GpuUploadBelt = GpuUploadBelt::default();
    let mut belt_flat: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass_bvh: GpuPbrScenePass = GpuPbrScenePass::default();
    let mut pass_flat: GpuPbrScenePass = GpuPbrScenePass::default();
    for pose_idx in 0..36usize {
        let angle: f32 = (pose_idx as f32) * (6.283_185_5 / 36.0);
        let radius: f32 = if pose_idx % 3 == 0 {
            18.0
        } else if pose_idx % 3 == 1 {
            72.0
        } else {
            145.0
        };
        let cam_y: f32 = if pose_idx % 4 == 0 {
            2.2
        } else if pose_idx % 4 == 1 {
            14.0
        } else if pose_idx % 4 == 2 {
            42.0
        } else {
            5.5
        };
        let pitch: f32 = match pose_idx % 5 {
            0 => -0.05,
            1 => -0.35,
            2 => 0.18,
            3 => -0.65,
            _ => 0.0,
        };
        let mut quality: RenderQualityConfig = RenderQualityConfig::default();
        quality.set_draw_distance(if pose_idx % 2 == 0 { 160.0 } else { 320.0 });
        quality.set_frustum_culling(pose_idx != 35);
        quality.set_chunk_streaming(pose_idx != 34);
        world.set_camera(Camera3D {
            position: Vec3::new(64.0 + angle.cos() * radius, cam_y, angle.sin() * radius),
            yaw: angle + 1.1,
            pitch,
            fov_deg: 60.0,
            near: 0.25,
            far: 420.0,
        });
        pass_bvh.clear_frame_payloads();
        pass_flat.clear_frame_payloads();
        world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt_bvh, &mut pass_bvh);
        world.build_gpu_pbr_scene_pass_flat_into(
            (1280, 720),
            &quality,
            &mut belt_flat,
            &mut pass_flat,
        );
        assert_eq!(pass_bvh.get_instances(), pass_flat.get_instances());
        assert_eq!(pass_bvh.get_draw_batches(), pass_flat.get_draw_batches());
        assert_eq!(pass_bvh.get_materials(), pass_flat.get_materials());
        assert_eq!(
            pass_bvh.get_stats().get_meshlets_tested(),
            pass_flat.get_stats().get_meshlets_tested()
        );
        assert_eq!(
            pass_bvh.get_stats().get_meshlets_culled(),
            pass_flat.get_stats().get_meshlets_culled()
        );
        assert_eq!(
            pass_bvh.get_stats().get_lod_instance_counts(),
            pass_flat.get_stats().get_lod_instance_counts()
        );
        assert_eq!(
            pass_bvh.get_stats().get_draw_call_count(),
            pass_flat.get_stats().get_draw_call_count()
        );
    }
}

#[test]
fn pbr_revision_gating_skips_steady_state_repacks_and_preserves_byte_identity() {
    let mut world: World3D = World3D::default();
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "rev_box",
        1.2,
        1.2,
        1.2,
        false,
        PbrMaterial::default(),
    )));
    let mut mat_a: PrincipledMaterial3D = PrincipledMaterial3D::default();
    mat_a.set_base_color_factor([0.85, 0.22, 0.14, 1.0]);
    mat_a.set_roughness_factor(0.32);
    let mut mat_b: PrincipledMaterial3D = PrincipledMaterial3D::default();
    mat_b.set_base_color_factor([0.12, 0.65, 0.92, 1.0]);
    mat_b.set_metallic_factor(0.8);
    world.get_mut_principled_materials().push(mat_a);
    world.get_mut_principled_materials().push(mat_b);
    for idx in 0..8usize {
        let obj_idx: usize = world.spawn_object(
            &format!("rev_obj_{idx}"),
            mesh_id,
            Transform3D::new(
                Vec3::new((idx as f32 - 3.5) * 2.4, 0.0, -8.0),
                0.0,
                Vec3::splat(1.0),
            ),
            PbrMaterial::default(),
            true,
        );
        world.get_mut_objects()[obj_idx].set_principled_material_id(Some((idx % 2) as u32));
    }
    let _: usize = world.add_point_light(PointLight3D::new(
        Vec3::new(0.0, 4.0, -8.0),
        Color::hex(0x38BDF8),
        4.0,
        24.0,
    ));
    let _: usize = world.add_spot_light(SpotLight3D::new(
        Vec3::new(3.0, 6.0, -4.0),
        Vec3::new(0.0, -1.0, -0.5),
        Color::hex(0xF59E0B),
        6.0,
        30.0,
        (18.0, 32.0),
    ));
    world.get_mut_area_lights().push(AreaLight3D::new_rect(
        Vec3::new(-3.0, 5.0, -7.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.95, 0.9),
        3.5,
        (2.0, 1.5),
        20.0,
    ));
    world.set_camera(Camera3D {
        position: Vec3::new(0.0, 2.0, 2.0),
        yaw: -FRAC_PI_2,
        pitch: -0.1,
        fov_deg: 60.0,
        near: 0.25,
        far: 120.0,
    });
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass_cached: GpuPbrScenePass = GpuPbrScenePass::default();
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass_cached);
    assert!(pass_cached.get_tables_revision_valid());
    assert_eq!(world.pbr_table_repack_counts(), (1, 1));
    let rev_mat_1: u64 = pass_cached.get_materials_revision();
    let rev_light_1: u64 = pass_cached.get_lights_revision();
    assert_ne!(rev_mat_1, 0);
    assert_ne!(rev_light_1, 0);
    for _ in 0..5usize {
        world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass_cached);
        assert_eq!(world.pbr_table_repack_counts(), (1, 1));
        assert_eq!(pass_cached.get_materials_revision(), rev_mat_1);
        assert_eq!(pass_cached.get_lights_revision(), rev_light_1);
    }
    let mut fresh_world: World3D = world.clone();
    let mut pass_fresh: GpuPbrScenePass = GpuPbrScenePass::default();
    fresh_world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass_fresh);
    assert_eq!(pass_cached.get_materials(), pass_fresh.get_materials());
    assert_eq!(
        pass_cached.get_local_lights(),
        pass_fresh.get_local_lights()
    );
    world.get_mut_principled_materials()[0].set_roughness_factor(0.75);
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass_cached);
    assert_eq!(world.pbr_table_repack_counts(), (2, 1));
    assert_ne!(pass_cached.get_materials_revision(), rev_mat_1);
    assert_eq!(pass_cached.get_lights_revision(), rev_light_1);
    let rev_mat_2: u64 = pass_cached.get_materials_revision();
    world.get_mut_point_lights()[0].set_intensity(9.5);
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass_cached);
    assert_eq!(world.pbr_table_repack_counts(), (2, 2));
    assert_eq!(pass_cached.get_materials_revision(), rev_mat_2);
    assert_ne!(pass_cached.get_lights_revision(), rev_light_1);
    let mut fresh_world_after: World3D = world.clone();
    let mut pass_fresh_after: GpuPbrScenePass = GpuPbrScenePass::default();
    fresh_world_after.build_gpu_pbr_scene_pass_into(
        (1280, 720),
        &quality,
        &mut belt,
        &mut pass_fresh_after,
    );
    assert_eq!(
        pass_cached.get_materials(),
        pass_fresh_after.get_materials()
    );
    assert_eq!(
        pass_cached.get_local_lights(),
        pass_fresh_after.get_local_lights()
    );
    pass_cached.clear_frame_payloads();
    assert!(!pass_cached.get_tables_revision_valid());
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass_cached);
    assert!(pass_cached.get_tables_revision_valid());
    assert_eq!(world.pbr_table_repack_counts(), (3, 3));
    assert_eq!(
        pass_cached.get_materials(),
        pass_fresh_after.get_materials()
    );
    assert_eq!(
        pass_cached.get_local_lights(),
        pass_fresh_after.get_local_lights()
    );
}
