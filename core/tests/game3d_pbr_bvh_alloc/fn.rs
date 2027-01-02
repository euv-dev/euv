use super::*;

#[test]
fn warmed_pbr_bvh_frames_reuse_output_storage() {
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let mut renderer: Renderer3D = Renderer3D::default();
    for _ in 0..6 {
        let _: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    }
    allocation_probe::r#fn::begin_allocations();
    for _ in 0..4 {
        let _: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    }
    let (allocation_count, allocation_bytes): (u64, u64) =
        allocation_probe::r#fn::end_allocations();
    let stats: RenderStats3D = renderer.get_last_stats();
    assert!(stats.get_rays_traced() > 0);
    assert_eq!(
        allocation_count, 0,
        "steady-state allocations={allocation_count}"
    );
    assert_eq!(allocation_bytes, 0, "steady-state bytes={allocation_bytes}");
}

#[test]
fn retained_pbr_bvh_frames_keep_independent_pixels() {
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let mut renderer: Renderer3D = Renderer3D::default();
    let first: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    let snapshot: Vec<u8> = first.get_pixels().to_vec();
    let mut camera: Camera3D = world.get_camera();
    let position: Vec3 = camera.get_position();
    camera.set_position(Vec3::new(
        position.get_x(),
        position.get_y() + 1.0,
        position.get_z(),
    ));
    world.set_camera(camera);
    let second: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    assert_eq!(first.get_pixels(), snapshot.as_slice());
    assert_ne!(first.get_pixels(), second.get_pixels());
}

fn measure_renderer_geometry_scratch_bytes(renderer: &Renderer3D) -> usize {
    let mut total: usize = renderer
        .shaded_tris
        .capacity()
        .saturating_mul(size_of::<GShadeTri>());
    total = total.saturating_add(
        renderer
            .smooth_tris
            .capacity()
            .saturating_mul(size_of::<GSmoothTri>()),
    );
    total = total.saturating_add(
        renderer
            .raster_tris_scratch
            .capacity()
            .saturating_mul(size_of::<RasterTri2D>()),
    );
    total = total.saturating_add(
        renderer
            .tile_tri_indices_scratch
            .capacity()
            .saturating_mul(size_of::<u32>()),
    );
    for chunk in renderer.geom_chunks_scratch.iter() {
        total = total.saturating_add(
            chunk
                .shaded_tris
                .capacity()
                .saturating_mul(size_of::<GShadeTri>()),
        );
        total = total.saturating_add(
            chunk
                .smooth_tris
                .capacity()
                .saturating_mul(size_of::<GSmoothTri>()),
        );
        total = total.saturating_add(
            chunk
                .raster_tris
                .capacity()
                .saturating_mul(size_of::<RasterTri2D>()),
        );
        total = total.saturating_add(
            chunk
                .projected_verts
                .capacity()
                .saturating_mul(size_of::<([f32; 4], Vec3)>()),
        );
        total = total.saturating_add(
            chunk
                .cluster_ranges
                .capacity()
                .saturating_mul(size_of::<(usize, usize)>()),
        );
        total = total.saturating_add(chunk.mesh_ids.capacity().saturating_mul(size_of::<usize>()));
    }
    total
}

fn build_grid_mesh_with_tris(name: &str, cells_x: usize, cells_z: usize) -> Mesh3D {
    let cols: usize = cells_x + 1;
    let rows: usize = cells_z + 1;
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(cols * rows);
    for iz in 0..rows {
        for ix in 0..cols {
            let fx: f32 = (ix as f32) * 0.1 - 0.5;
            let fz: f32 = (iz as f32) * 0.1 - 0.5;
            verts.push(Vertex3D::new(
                Vec3::new(fx, 0.0, fz),
                Vec3::new(0.0, 1.0, 0.0),
            ));
        }
    }
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(cells_x * cells_z * 2);
    for iz in 0..cells_z {
        for ix in 0..cells_x {
            let i00: u32 = (iz * cols + ix) as u32;
            let i10: u32 = i00 + 1;
            let i01: u32 = ((iz + 1) * cols + ix) as u32;
            let i11: u32 = i01 + 1;
            tris.push([i00, i01, i10]);
            tris.push([i10, i01, i11]);
        }
    }
    Mesh3D::from_parts(name.to_string(), verts, tris, PbrMaterial::default())
}

#[test]
fn engine3d_stress_world_256_objects_bounds_geometry_scratch_under_32_mib() {
    assert!(
        size_of::<RtProbeRowScratch>() <= 1024,
        "RtProbeRowScratch must stay heap-backed (got {} B)",
        size_of::<RtProbeRowScratch>()
    );
    let mut world: World3D = World3D::default();
    let mesh: Mesh3D = build_grid_mesh_with_tris("stress_tile", 10, 10);
    assert_eq!(mesh.get_indices().len(), 200);
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(mesh));
    world
        .get_mut_principled_materials()
        .push(PrincipledMaterial3D::default());
    for idx in 0..256usize {
        let gx: f32 = ((idx % 16) as f32 - 7.5) * 2.2;
        let gz: f32 = -8.0 - ((idx / 16) as f32) * 2.2;
        let obj_idx: usize = world.spawn_object(
            &format!("stress_obj_{idx}"),
            mesh_id,
            Transform3D::new(Vec3::new(gx, 0.0, gz), 0.0, Vec3::splat(1.0)),
            PbrMaterial::default(),
            false,
        );
        if let Some(obj_mut) = world.get_mut_objects().get_mut(obj_idx) {
            let _: &mut SceneObject3D = obj_mut.set_principled_material_id(Some(0));
        }
    }
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    let mut renderer: Renderer3D = Renderer3D::default();
    let frame: ImageBuffer = renderer.render_world(&mut world, 320, 180, &quality);
    assert!(frame.get_width() >= 160);
    assert!(frame.get_height() >= 120);
    assert!(!frame.get_pixels().is_empty());
    let total_bytes: usize = measure_renderer_geometry_scratch_bytes(&renderer);
    assert!(
        total_bytes < 32 * 1024 * 1024,
        "256-object smooth stress world scratch exceeded 32 MiB: {total_bytes} B"
    );
}

#[test]
fn engine3d_flat_45k_tri_world_avoids_unused_smooth_reservation() {
    let mut world: World3D = World3D::default();
    let mesh: Mesh3D = build_grid_mesh_with_tris("flat_chunk", 15, 15);
    assert_eq!(mesh.get_indices().len(), 450);
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(mesh));
    for idx in 0..100usize {
        let gx: f32 = ((idx % 10) as f32 - 4.5) * 2.0;
        let gz: f32 = -6.0 - ((idx / 10) as f32) * 2.0;
        let _: usize = world.spawn_object(
            &format!("flat_obj_{idx}"),
            mesh_id,
            Transform3D::new(Vec3::new(gx, 0.0, gz), 0.0, Vec3::splat(1.0)),
            PbrMaterial::default(),
            false,
        );
    }
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    let mut renderer: Renderer3D = Renderer3D::default();
    let frame: ImageBuffer = renderer.render_world(&mut world, 320, 180, &quality);
    assert!(!frame.get_pixels().is_empty());
    assert_eq!(
        renderer.smooth_tris.capacity(),
        0,
        "flat legacy scene should not pre-reserve smooth_tris"
    );
    let total_bytes: usize = measure_renderer_geometry_scratch_bytes(&renderer);
    assert!(
        total_bytes < 20 * 1024 * 1024,
        "45k-tri flat world scratch exceeded 20 MiB: {total_bytes} B"
    );
}

#[test]
fn cinematic_open_world_city_keeps_chunk_smooth_capacity_stable_zero_alloc() {
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut quality: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let _: &mut RenderQualityConfig = quality
        .set_ray_tracing(RayTracingMode::FullPathTracedGi)
        .set_resolution_scale(1.25);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    pool.preallocate(600, 300);
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut fence_id: u64 = 0;
    for warm_step in 0..4usize {
        fence_id += 1;
        let mut camera: Camera3D = world.get_camera();
        camera.set_yaw(camera.get_yaw() + (warm_step as f32) * 0.08);
        world.set_camera(camera);
        if let Some(lease) =
            renderer.render_world_into_pool(&mut world, 480, 240, &quality, &pool, fence_id)
        {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
    }
    let initial_chunk_caps: Vec<usize> = renderer
        .geom_chunks_scratch
        .iter()
        .map(|chunk: &GeomChunkScratch| chunk.smooth_tris.capacity())
        .collect();
    let max_initial_cap: usize = initial_chunk_caps.iter().copied().max().unwrap_or(0);
    assert!(
        max_initial_cap > 3_072,
        "open-world city per-chunk smooth reservation must exceed 3072 (got {max_initial_cap})"
    );
    allocation_probe::r#fn::begin_allocations();
    for step in 0..12usize {
        fence_id += 1;
        let mut camera: Camera3D = world.get_camera();
        camera.set_yaw(camera.get_yaw() + ((step as f32) + 1.0) * 0.14);
        world.set_camera(camera);
        if let Some(lease) =
            renderer.render_world_into_pool(&mut world, 480, 240, &quality, &pool, fence_id)
        {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
    }
    let (allocation_count, allocation_bytes): (u64, u64) =
        allocation_probe::r#fn::end_allocations();
    let final_chunk_caps: Vec<usize> = renderer
        .geom_chunks_scratch
        .iter()
        .map(|chunk: &GeomChunkScratch| chunk.smooth_tris.capacity())
        .collect();
    assert_eq!(
        final_chunk_caps, initial_chunk_caps,
        "chunk smooth_tris capacities grew during cinematic camera sweep"
    );
    assert_eq!(
        allocation_count, 0,
        "cinematic city sweep allocations={allocation_count}"
    );
    assert_eq!(
        allocation_bytes, 0,
        "cinematic city sweep bytes={allocation_bytes}"
    );
}
