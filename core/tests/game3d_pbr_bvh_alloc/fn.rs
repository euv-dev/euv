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
