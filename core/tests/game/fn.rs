use super::*;

struct TestBounceScene {
    x: f32,
    vx: f32,
    steps: u32,
}

impl GameScene for TestBounceScene {
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let dir: f32 = input.axis(KeyCode::ArrowLeft, KeyCode::ArrowRight);
        self.x += (self.vx + dir * 120.0) * dt;
        self.steps += 1;
    }

    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        ctx.clear(Color::hex(0x0B1120));
        ctx.fill_rounded_rect(
            Rect::new(self.x, 40.0, 28.0, 28.0),
            Color::hex(0x38BDF8),
            6.0,
        );
        ctx.fill_circle(Point::new(self.x + 14.0, 96.0), 12.0, Color::hex(0x34D399));
        let sprite: ImageBuffer = ImageBuffer::new(2, 2, vec![255; 16]);
        ctx.blit_framebuffer(Rect::new(12.0, 12.0, 24.0, 24.0), sprite);
    }
}

#[test]
fn game_engine_host_fixed_timestep_input_and_viewport_rendering_work() {
    let host: GameEngineHost = GameEngineHost::new(
        TestBounceScene {
            x: 16.0,
            vx: 60.0,
            steps: 0,
        },
        1.0 / 60.0,
    );
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec
        .set_window(win)
        .set_clear_color(COLOR_TRANSPARENT);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let host_mount: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        host_mount.mount_viewport(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0)),
        )
    });
    let frame_a: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let right_down: WindowEvent = WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
    );
    host.ingest_event(&right_down);
    app.dispatch_window_event(right_down);
    assert!(app.get_input_state().is_key_down(KeyCode::ArrowRight));
    let fixed_steps: u32 = host.step(0.051);
    assert_eq!(fixed_steps, 3);
    let frame_b: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_ne!(frame_a.get_frame_hash(), 0);
    assert_ne!(frame_b.get_frame_hash(), 0);
    assert_ne!(frame_a.get_frame_hash(), frame_b.get_frame_hash());
}

#[test]
fn scroll_container_clamps_offset_and_dispatches_on_scroll_callback() {
    let scrolled_dy: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let scrolled_c: Rc<Cell<f32>> = scrolled_dy.clone();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(300, 160).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut scroll_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        scroll_id = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(300.0))
                .height(Length::Number(120.0)),
        );
        ctx.on_scroll(scroll_id, move |ui_event: &Event| {
            if let EventKind::Scroll(delta) = ui_event.get_kind() {
                scrolled_c.set(scrolled_c.get() + delta.get_y());
            }
        });
        for item_index in 0..20_u32 {
            let row: NodeId = ctx.text(
                format!("Row #{item_index}"),
                Style::default()
                    .width(Length::Number(280.0))
                    .height(Length::Number(24.0)),
            );
            ctx.append(scroll_id, row);
        }
        scroll_id
    });
    let frame_top: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(40.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 96.0)));
    let frame_scrolled: FrameStats = app.step_frame().unwrap();
    assert!((scrolled_dy.get() - 96.0).abs() < 0.01);
    assert_ne!(frame_top.get_frame_hash(), frame_scrolled.get_frame_hash());
}

#[test]
fn game_world_ecs_physics_raycast_camera_particles_tilemap_and_audio_work_end_to_end() {
    let mut world: GameWorld = GameWorld::with_capacity(64);
    let alpha_val: EntityId = world.spawn(EntityTag::Player, Point::new(100.0, 100.0));
    let blue_val: EntityId = world.spawn(EntityTag::Enemy, Point::new(116.0, 100.0));
    let temp: EntityId = world.spawn(EntityTag::Projectile, Point::new(200.0, 100.0));
    if let Some(ent) = world.get_entity_mut(alpha_val) {
        ent.set_velocity(Velocity2D::new(60.0, 0.0, 0.0));
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 1.0, 0.0)));
        ent.set_collider(Some(Collider2D::circle(
            12.0,
            COLLISION_LAYER_PLAYER,
            COLLISION_LAYER_ALL,
            false,
        )));
        ent.set_sprite(Some(Sprite2D::new(
            EntityVisualShape::Triangle,
            Size::new(24.0, 24.0),
            Color::hex(0x38BDF8),
            COLOR_WHITE,
            5,
            0.0,
            true,
        )));
    }
    if let Some(ent) = world.get_entity_mut(blue_val) {
        ent.set_velocity(Velocity2D::new(-40.0, 0.0, 0.0));
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 1.0, 0.0)));
        ent.set_collider(Some(Collider2D::axis_aligned_box(
            20.0,
            20.0,
            COLLISION_LAYER_ENEMY,
            COLLISION_LAYER_ALL,
            false,
        )));
        ent.set_sprite(Some(Sprite2D::new(
            EntityVisualShape::Diamond,
            Size::new(20.0, 20.0),
            Color::hex(0xF43F5E),
            COLOR_WHITE,
            4,
            0.0,
            true,
        )));
    }
    if let Some(ent) = world.get_entity_mut(temp) {
        ent.set_ttl_secs(Some(0.01));
    }
    let mut config_spec: PhysicsConfig = PhysicsConfig::default();
    config_spec.set_arena_bounds(Some(Rect::new(0.0, 0.0, 400.0, 300.0)));
    let mut physics: PhysicsWorld2D = PhysicsWorld2D::with_config(config_spec);
    let contacts: Vec<CollisionEvent> = physics.step(&mut world, 1.0 / 60.0);
    assert!(!contacts.is_empty());
    let hit: Option<RaycastHit> = PhysicsWorld2D::raycast(
        &world,
        Point::new(40.0, 100.0),
        Point::new(1.0, 0.0),
        200.0,
        COLLISION_LAYER_PLAYER | COLLISION_LAYER_ENEMY,
    );
    assert!(hit.is_some());
    assert_eq!(world.tick_lifetimes(0.05), 1);
    assert!(!world.is_alive(temp));
    let recycled: EntityId = world.spawn(EntityTag::Pickup, Point::new(50.0, 50.0));
    assert_eq!(recycled.get_index(), temp.get_index());
    assert!(recycled.get_generation() > temp.get_generation());
    let mut camera: Camera2D = Camera2D::at(Point::new(100.0, 100.0), 1.5);
    camera.add_trauma(0.5);
    camera.follow(
        Point::new(140.0, 120.0),
        8.0,
        1.0 / 60.0,
        Size::new(320.0, 200.0),
    );
    let box_size: Size = Size::new(320.0, 200.0);
    let world_pt: Point = Point::new(125.0, 110.0);
    let screen_pt: Point = camera.world_to_screen(world_pt, box_size);
    let unproj: Point = camera.screen_to_world(screen_pt, box_size);
    assert!((unproj.get_x() - world_pt.get_x()).abs() < 20.0);
    let mut particles: ParticleSystem = ParticleSystem::with_capacity(64);
    particles.emit_burst(
        Point::new(110.0, 100.0),
        24,
        ParticleEmitterConfig::default(),
    );
    assert_eq!(particles.update(1.0 / 60.0), 24);
    let mut tilemap: TileMap = TileMap::empty(8, 6, 32.0);
    let solid_id: u16 = tilemap.add_palette_entry(TilePaletteEntry::new(
        Color::hex(0x1E293B),
        Color::hex(0x38BDF8),
        true,
    ));
    tilemap.set_tile(2, 2, solid_id);
    assert!(tilemap.is_solid_at_world(Point::new(72.0, 72.0)));
    assert!(!tilemap.is_solid_at_world(Point::new(12.0, 12.0)));
    let sheet: SpriteSheet =
        SpriteSheet::from_grid(ImageBuffer::new(16, 8, vec![255; 16 * 8 * 4]), 8, 8);
    let mut animator: SpriteAnimator = SpriteAnimator::new(0, 2, 10.0, true, 0.0);
    assert_eq!(animator.tick(0.15), 1);
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    let actions: ActionMap = ActionMap::default();
    assert!(actions.is_active(GameAction::MoveRight, &input));
    assert!(actions.movement_vector(&input).get_x() > 0.5);
    let mut audio: AudioBus = AudioBus::default();
    audio.play(SoundCue::Explosion, 0.9, 0.0, 1.0);
    assert_eq!(audio.drain().len(), 1);
    assert_eq!(audio.get_total_played(), 1);
    let mut list: DisplayList = DisplayList::default();
    list.reset(box_size, 1.0);
    let mut ctx: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 320.0, 200.0), &mut list);
    ctx.render_tilemap(&tilemap, &camera);
    let drawn_ent: usize = ctx.render_world(&world, &camera);
    let drawn_part: usize = ctx.render_particles(&particles, &camera);
    ctx.draw_sprite_frame(&sheet, 0, Rect::new(4.0, 4.0, 16.0, 16.0), COLOR_WHITE);
    ctx.draw_debug_colliders(&world, &camera);
    assert!(drawn_ent >= 2);
    assert!(drawn_part >= 1);
    let mut stroke_width: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 200, RenderConfig::software());
    let (_, shaded): (usize, usize) = stroke_width.render(&list, DamageRegion::full());
    assert!(shaded > 0);
}

#[test]
fn idle_frames_skip_rasterization_and_hover_uses_partial_dirty_rect() {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0))
                .padding(Edges::all(16.0))
                .background(COLOR_WHITE),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(32.0))
                .background(Color::hex(0xE4E4E7))
                .cursor(CursorIcon::Pointer),
        );
        ctx.append(root, node_id);
        root
    });
    let first: FrameStats = app.step_frame().unwrap();
    assert!(first.get_pixels_shaded() > 0);
    let idle: FrameStats = app.step_frame().unwrap();
    assert_eq!(idle.get_pixels_shaded(), 0);
    assert_eq!(idle.get_frame_hash(), first.get_frame_hash());
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(40.0, 30.0),
    ));
    let hovered: FrameStats = app.step_frame().unwrap();
    assert!(hovered.get_pixels_shaded() > 0);
    assert!(hovered.get_pixels_shaded() < first.get_pixels_shaded());
    assert_ne!(hovered.get_frame_hash(), first.get_frame_hash());
}

#[test]
fn engine3d_model_import_bvh_raytracing_frustum_culling_lod_and_runtime_quality_work() {
    let mut world: World3D = World3D::create_open_world_city();
    assert!(world.get_objects().len() >= 30);
    assert!(world.get_bvh().get_nodes().len() >= 3);
    let obj_src: &str = "o crystal_arch\nv -1 0 -1\nv 1 0 -1\nv 1 0 1\nv -1 0 1\nv 0 3 0\nf 1 2 5\nf 2 3 5\nf 3 4 5\nf 4 1 5\n";
    let imported_obj: ImportedModel3D = world
        .import_model(
            ModelFormat::Obj,
            obj_src,
            Transform3D::new(Vec3::new(0.0, 0.0, -8.0), 0.0, Vec3::splat(2.0)),
            PbrMaterial::pbr(Color::hex(0x38BDF8), 0.85, 0.15, 0.7),
            0.5,
        )
        .unwrap();
    assert_eq!(imported_obj.get_name(), "crystal_arch");
    assert_eq!(imported_obj.get_total_triangles(), 4);
    let gltf_src: &str = r#"{"asset":{"version":"2.0"},"meshes":[{"name":"gltf_beacon","primitives":[{"positions":[0,0,0, 2,0,0, 1,4,0, 1,0,2],"indices":[0,1,2, 1,3,2, 3,0,2]}]}]}"#;
    let imported_gltf: ImportedModel3D = world
        .import_model(
            ModelFormat::GltfJson,
            gltf_src,
            Transform3D::new(Vec3::new(4.0, 0.0, -10.0), 0.2, Vec3::splat(1.5)),
            PbrMaterial::neon(Color::hex(0xA855F7), 1.6),
            0.3,
        )
        .unwrap();
    assert_eq!(imported_gltf.get_format(), ModelFormat::GltfJson);
    assert_eq!(imported_gltf.get_total_triangles(), 3);
    assert_eq!(world.get_imported_model_count(), 2);
    let mut renderer: Renderer3D = Renderer3D::default();
    let cfg_off: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    let img_off: ImageBuffer = renderer.render_world(&mut world, 360, 200, &cfg_off);
    let stats_off: RenderStats3D = renderer.get_last_stats();
    assert_eq!(stats_off.get_rays_traced(), 0);
    assert!(stats_off.get_triangles_drawn() > 0);
    let mut cfg_rt: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Ultra);
    cfg_rt.set_ray_tracing(RayTracingMode::FullPathTracedGi);
    let img_rt: ImageBuffer = renderer.render_world(&mut world, 360, 200, &cfg_rt);
    let stats_rt: RenderStats3D = renderer.get_last_stats();
    assert!(stats_rt.get_rays_traced() > 0);
    assert!(stats_rt.get_bvh_nodes() > 0);
    assert!(stats_rt.get_instanced_batches() <= stats_rt.get_visible_objects());
    assert_ne!(img_off.get_pixels(), img_rt.get_pixels());
    let mut drs: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let before_scale: f32 = drs.get_resolution_scale();
    assert!(!drs.get_dynamic_resolution());
    drs.adjust_dynamic_resolution(28.0);
    assert!((drs.get_resolution_scale() - before_scale).abs() < 1.0e-5);
    assert!((drs.get_resolution_scale() - 1.0).abs() < 1.0e-5);
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let before_z: f32 = world.get_objects()[world.vehicle_index().unwrap()]
        .get_transform()
        .get_position()
        .get_z();
    world.step_simulation(0.1, &input, &ActionMap::default());
    let after_z: f32 = world.get_objects()[world.vehicle_index().unwrap()]
        .get_transform()
        .get_position()
        .get_z();
    assert!(after_z < before_z);
}

#[test]
fn engine3d_ue5_animation_physics_spatial_audio_camera_lens_and_meshlets_work() {
    let fov_50mm: f32 = Camera3D::focal_length_to_fov_deg(50.0, 24.0);
    assert!(fov_50mm > 24.0 && fov_50mm < 30.0);
    let cam: Camera3D = Camera3D::from_lens(Vec3::new(0.0, 4.0, 12.0), -FRAC_PI_2, -0.1, 35.0);
    let ui_event: f32 = Camera3D::ev100(2.8, 1.0 / 125.0, 100.0);
    assert!(ui_event > 9.0 && ui_event < 11.0);
    let exp: f32 = Camera3D::exposure_scale_from_ev100(ui_event);
    assert!(exp > 0.0 && exp <= 8.0);
    let mut mat_chrome: PbrMaterial = PbrMaterial::metallic(Color::hex(0xE2E8F0), 0.08);
    let _: &mut PbrMaterial = mat_chrome.set_surface_detail(SurfaceDetailMode::None);
    let mut mesh_desc: BoxMeshDesc = BoxMeshDesc::new("cube_desc", Vec3::new(2.0, 2.0, 2.0));
    let _: &mut BoxMeshDesc = mesh_desc.set_ground_pivot(true).set_material(mat_chrome);
    let box_mesh: Mesh3D = Mesh3D::from_box_desc(&mesh_desc);
    assert!(!box_mesh.get_meshlets().is_empty());
    let mut ground_desc: GroundPlaneDesc = GroundPlaneDesc::new("ground_desc", 40.0, 40.0);
    let _: &mut GroundPlaneDesc = ground_desc
        .set_subdivisions(6)
        .set_material(PbrMaterial::dielectric(Color::hex(0x334155), 0.7));
    let ground_mesh: Mesh3D = Mesh3D::from_ground_desc(&ground_desc);
    assert!(ground_mesh.get_meshlets().len() >= 2);
    let mut world: World3D = World3D::default();
    let mid: usize = world.register_mesh(MeshLodChain::from_mesh(box_mesh));
    let mut spawn_desc: SpawnObjectDesc = SpawnObjectDesc::new("hero_cube", mid);
    let _: &mut SpawnObjectDesc = spawn_desc
        .set_transform(Transform3D::default().with_euler(0.4, 0.2, 0.1))
        .set_material(mat_chrome)
        .set_spin_speed(0.5);
    let obj_idx: usize = world.spawn_with(&spawn_desc);
    assert_eq!(obj_idx, 0);
    world.set_camera_mode_enum(CameraMode3D::CinematicDolly);
    assert_eq!(world.active_camera_mode(), CameraMode3D::CinematicDolly);
    let mut rig: SkeletonRig3D = SkeletonRig3D::default();
    let root_j: usize = rig.add_joint("root", None, Transform3D::default());
    let arm_j: usize = rig.add_joint(
        "arm",
        Some(root_j),
        Transform3D::new(Vec3::new(0.0, 2.0, 0.0), 0.0, Vec3::splat(1.0)),
    );
    let track: JointTrack3D = JointTrack3D::new(
        arm_j,
        vec![
            Keyframe3D::new(
                0.0,
                Transform3D::new(Vec3::new(0.0, 2.0, 0.0), 0.0, Vec3::splat(1.0)),
            ),
            Keyframe3D::new(
                1.0,
                Transform3D::new(Vec3::new(2.0, 2.0, 0.0), 1.0, Vec3::splat(1.0)),
            ),
        ],
    );
    let clip: AnimationClip3D = AnimationClip3D::new("wave", 1.0, true).with_track(track);
    let mats: Vec<Mat4> = rig.sample_world_matrices(&clip, 0.5, Transform3D::default());
    assert_eq!(mats.len(), 2);
    assert!((mats[1].get_elements()[12] - 1.0).abs() < 0.05);
    let mut phys3d: PhysicsWorld3D = PhysicsWorld3D::default();
    let b_idx: usize = phys3d.add_body(RigidBody3D::dynamic_box(
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::splat(0.5),
        2.0,
    ));
    let mut hit_ground: bool = false;
    for _ in 0..90 {
        let _: usize = phys3d.step(1.0 / 60.0);
        if phys3d.get_bodies()[b_idx].get_grounded() {
            hit_ground = true;
            break;
        }
    }
    assert!(hit_ground);
    let ray: Ray3D = Ray3D::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let rhit: Option<RayHitPhysics3D> = phys3d.raycast(&ray, 20.0);
    assert_eq!(
        rhit.map(|height_val: RayHitPhysics3D| height_val.get_body_index()),
        Some(b_idx)
    );
    let listener: AudioListener3D = AudioListener3D::from_camera(&cam, Vec3::zero());
    let src: SpatialAudioSource3D = SpatialAudioSource3D::new(
        SoundCue::Explosion,
        cam.get_position().add(cam.right().scale(8.0)),
    )
    .set_velocity(Vec3::new(-15.0, 0.0, 0.0))
    .with_range(0.9, 2.0, 60.0);
    let mut bus: AudioBus = AudioBus::default();
    bus.play_spatial_3d(&listener, &src);
    let cmds: Vec<AudioCommand> = bus.drain();
    assert_eq!(cmds.len(), 1);
    assert!(cmds[0].get_pan() > 0.5);
    assert!(cmds[0].get_volume() > 0.0 && cmds[0].get_volume() < 0.9);
}

struct EdgeCounterScene {
    steps: Rc<Cell<u32>>,
    jump_edges: Rc<Cell<u32>>,
    mouse_edges: Rc<Cell<u32>>,
}

impl GameScene for EdgeCounterScene {
    fn fixed_update(&mut self, _dt: f32, input: &InputState) {
        self.steps.set(self.steps.get() + 1);
        if input.is_key_just_pressed(KeyCode::Space) {
            self.jump_edges.set(self.jump_edges.get() + 1);
        }
        if input.is_button_just_pressed(PointerButton::Primary) {
            self.mouse_edges.set(self.mouse_edges.get() + 1);
        }
    }

    fn render(&mut self, _alpha: f32, _ctx: &mut GameRenderContext<'_>) {}
}

#[test]
fn game_double_buffered_snapshots_interpolate_continuously_and_skip_discontinuities() {
    let mut world: GameWorld = GameWorld::with_capacity(16);
    let smooth_id: EntityId = world.spawn(EntityTag::Player, Point::new(10.0, 20.0));
    let tele_id: EntityId = world.spawn(EntityTag::Enemy, Point::new(0.0, 0.0));
    let despawn_id: EntityId = world.spawn(EntityTag::Projectile, Point::new(50.0, 50.0));
    if let Some(ent) = world.get_entity_mut(smooth_id) {
        ent.get_mut_transform().set_rotation_rad(3.0);
    }
    let cam0: Camera2D = Camera2D::at(Point::new(0.0, 0.0), 1.0);
    let snap0: World2DSnapshot = World2DSnapshot::capture(&world, cam0, false, Vec::new());
    let mut buf2d: DoubleBufferedSnapshot<World2DSnapshot> = DoubleBufferedSnapshot::new(snap0);
    world.set_tick(1);
    if let Some(ent) = world.get_entity_mut(smooth_id) {
        ent.get_mut_transform().set_position(Point::new(50.0, 60.0));
        ent.get_mut_transform().set_rotation_rad(-3.0);
    }
    let _: bool = world.teleport_entity(tele_id, Point::new(300.0, 400.0));
    let _: bool = world.despawn(despawn_id);
    let fresh_id: EntityId = world.spawn(EntityTag::Pickup, Point::new(90.0, 10.0));
    let cam1: Camera2D = Camera2D::at(Point::new(100.0, 200.0), 2.0);
    let events: Vec<DiscreteGameEvent> = vec![
        DiscreteGameEvent::new(DiscreteGameEventKind::Hit, 1, smooth_id.get_index()),
        DiscreteGameEvent::new(DiscreteGameEventKind::Teleport, 1, tele_id.get_index()),
    ];
    let snap1: World2DSnapshot = World2DSnapshot::capture(&world, cam1, false, events);
    buf2d.commit(snap1);
    let mid: World2DSnapshot = buf2d.sample(0.5);
    assert!((mid.get_camera().get_position().get_x() - 50.0).abs() < 0.01);
    assert!((mid.get_camera().get_zoom() - 1.5).abs() < 0.01);
    let smooth_pose: EntityPose2D = mid
        .get_entities()
        .iter()
        .copied()
        .find(|point_val: &EntityPose2D| point_val.get_id() == smooth_id)
        .unwrap();
    assert!((smooth_pose.get_transform().get_position().get_x() - 30.0).abs() < 0.01);
    assert!((smooth_pose.get_transform().get_position().get_y() - 40.0).abs() < 0.01);
    assert!(smooth_pose.get_transform().get_rotation_rad().abs() > 3.0);
    let tele_pose: EntityPose2D = mid
        .get_entities()
        .iter()
        .copied()
        .find(|palette_val: &EntityPose2D| palette_val.get_id() == tele_id)
        .unwrap();
    assert!((tele_pose.get_transform().get_position().get_x() - 300.0).abs() < 0.01);
    let fresh_pose: EntityPose2D = mid
        .get_entities()
        .iter()
        .copied()
        .find(|pixel_slice: &EntityPose2D| pixel_slice.get_id() == fresh_id)
        .unwrap();
    assert!((fresh_pose.get_transform().get_position().get_x() - 90.0).abs() < 0.01);
    assert!(
        !mid.get_entities()
            .iter()
            .any(
                |param_entry: &EntityPose2D| param_entry.get_id() == despawn_id
                    && param_entry.get_alive()
            )
    );
    assert_eq!(mid.get_discrete_events().len(), 2);
    let mut cam_cut: World2DSnapshot = buf2d.get_curr_state().clone();
    cam_cut.set_tick(2);
    cam_cut.set_camera(Camera2D::at(Point::new(500.0, 500.0), 3.0));
    cam_cut.set_camera_cut(true);
    buf2d.commit(cam_cut);
    let after_cut: World2DSnapshot = buf2d.sample(0.25);
    assert!((after_cut.get_camera().get_position().get_x() - 500.0).abs() < 0.01);
    let mut world3d: World3D = World3D::create_open_world_city();
    let v_idx: usize = world3d.vehicle_index().unwrap();
    let mut rig: SkeletonRig3D = SkeletonRig3D::default();
    let rj: usize = rig.add_joint("root", None, Transform3D::default());
    let aj: usize = rig.add_joint(
        "arm",
        Some(rj),
        Transform3D::new(Vec3::new(0.0, 1.0, 0.0), 0.0, Vec3::splat(1.0)),
    );
    let clip: AnimationClip3D =
        AnimationClip3D::new("swing", 1.0, false).with_track(JointTrack3D::new(
            aj,
            vec![
                Keyframe3D::new(
                    0.0,
                    Transform3D::new(Vec3::new(0.0, 1.0, 0.0), 0.0, Vec3::splat(1.0)),
                ),
                Keyframe3D::new(
                    1.0,
                    Transform3D::new(Vec3::new(4.0, 1.0, 0.0), 1.0, Vec3::splat(1.0)),
                ),
            ],
        ));
    let pose0: SkeletonPoseSnapshot = rig.sample_pose_snapshot(&clip, 0.0, false);
    let pose1: SkeletonPoseSnapshot = rig.sample_pose_snapshot(&clip, 1.0, false);
    let snap3d_0: World3DSnapshot =
        World3DSnapshot::capture(&world3d, 0, false, vec![pose0], Vec::new());
    let mut buf3d: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(snap3d_0);
    let orig_pos: Vec3 = world3d.get_objects()[v_idx].get_transform().get_position();
    world3d.get_mut_objects()[v_idx]
        .get_mut_transform()
        .set_position(Vec3::new(
            orig_pos.get_x() + 10.0,
            orig_pos.get_y(),
            orig_pos.get_z(),
        ));
    let snap3d_1: World3DSnapshot =
        World3DSnapshot::capture(&world3d, 1, false, vec![pose1], Vec::new());
    buf3d.commit(snap3d_1);
    let mid3d: World3DSnapshot = buf3d.sample(0.5);
    assert!(
        (mid3d.get_objects()[v_idx]
            .get_transform()
            .get_position()
            .get_x()
            - (orig_pos.get_x() + 5.0))
            .abs()
            < 0.01
    );
    let mid_joint_x: f32 = mid3d.get_skeletons()[0].get_joint_transforms()[1]
        .get_position()
        .get_x();
    assert!((mid_joint_x - 2.0).abs() < 0.01);
    let _: bool = world3d.teleport_object(
        v_idx,
        Transform3D::new(Vec3::new(99.0, 0.0, -40.0), 0.0, Vec3::splat(1.0)),
    );
    let snap3d_2: World3DSnapshot =
        World3DSnapshot::capture(&world3d, 2, false, Vec::new(), Vec::new());
    buf3d.commit(snap3d_2);
    let tele3d: World3DSnapshot = buf3d.sample(0.25);
    assert!(
        (tele3d.get_objects()[v_idx]
            .get_transform()
            .get_position()
            .get_x()
            - 99.0)
            .abs()
            < 0.01
    );
}

#[test]
fn game_input_edges_consume_once_across_multi_substep_and_latch_across_zero_step() {
    let steps: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let jump_edges: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mouse_edges: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let host: GameEngineHost = GameEngineHost::new(
        EdgeCounterScene {
            steps: Rc::clone(&steps),
            jump_edges: Rc::clone(&jump_edges),
            mouse_edges: Rc::clone(&mouse_edges),
        },
        1.0 / 60.0,
    );
    let wid: WindowId = WindowId::new(1);
    host.ingest_event(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    host.ingest_event(&WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(10.0, 10.0),
    ));
    assert_eq!(host.step(0.004), 0);
    assert_eq!(jump_edges.get(), 0);
    assert_eq!(mouse_edges.get(), 0);
    let multi_steps: u32 = host.step(0.050);
    assert_eq!(multi_steps, 3);
    assert_eq!(steps.get(), 3);
    assert_eq!(jump_edges.get(), 1);
    assert_eq!(mouse_edges.get(), 1);
    assert_eq!(host.step(0.020), 1);
    assert_eq!(jump_edges.get(), 1);
    assert_eq!(mouse_edges.get(), 1);
    let mut input_state: InputState = InputState::new();
    input_state.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    assert!(input_state.has_pending_edges());
    assert!(input_state.is_key_just_pressed(KeyCode::Space));
    let no_edges: InputState = input_state.without_edges();
    assert!(!no_edges.is_key_just_pressed(KeyCode::Space));
    assert!(no_edges.is_key_down(KeyCode::Space));
    input_state.begin_frame();
    assert!(!input_state.has_pending_edges());
}

#[test]
fn game_gpu_composite_target_and_render_buffer_pool_zero_alloc_reuse() {
    let tex: GpuTextureHandle = GpuTextureHandle::new(
        42,
        7,
        1,
        (1920, 1080),
        GpuTextureFormat::Rgba8Unorm,
        1,
        true,
    );
    let mut target: GpuCompositeTarget = GpuCompositeTarget::default();
    target.attach_handle(tex, Rect::new(0.0, 0.0, 320.0, 180.0));
    assert_eq!(
        target.resolve_present_path(7),
        ViewportPresentPath::GpuDirectComposite
    );
    assert_eq!(
        target.resolve_present_path(9),
        ViewportPresentPath::CpuPooledFallback
    );
    assert!(target.needs_world_render());
    let desc1: GpuCompositeDescriptor = target.record_composite_present(1).unwrap();
    assert_eq!(desc1.get_handle().get_texture_id(), 42);
    assert!(!target.needs_world_render());
    target.mark_hud_dirty();
    assert!(target.is_hud_only_dirty());
    let _: GpuCompositeDescriptor = target.record_composite_present(2).unwrap();
    assert_eq!(target.get_hud_only_reuses(), 1);
    let mut list: DisplayList = DisplayList::default();
    list.reset(Size::new(320.0, 180.0), 1.0);
    let mut ctx: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 320.0, 180.0), &mut list);
    ctx.composite_gpu_texture(Rect::new(0.0, 0.0, 320.0, 180.0), tex);
    let desc: GpuCompositeDescriptor = ctx.gpu_composite_target().unwrap();
    assert_eq!(desc.get_handle(), tex);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
    let mut lease_a: PooledFrameLease = pool.acquire(8, 8, 10).unwrap();
    lease_a.get_mut_pixels().resize(8 * 8 * 4, 200);
    let img_a: ImageBuffer = lease_a.to_image_buffer_copy();
    assert_eq!(img_a.get_pixels()[0], 200);
    lease_a.submit_in_flight();
    let lease_b: PooledFrameLease = pool.acquire(8, 8, 11).unwrap();
    lease_b.submit_in_flight();
    assert!(pool.acquire(8, 8, 12).is_none());
    let stats_full: RenderBufferPoolStats = pool.stats();
    assert_eq!(stats_full.get_backing_allocations(), 2);
    assert_eq!(stats_full.get_backpressure_rejections(), 1);
    assert_eq!(pool.retire_fence(10), 1);
    let lease_c: PooledFrameLease = pool.acquire(8, 8, 12).unwrap();
    ctx.blit_pooled_frame(Rect::new(0.0, 0.0, 32.0, 32.0), &lease_c);
    drop(lease_c);
    let stats_reused: RenderBufferPoolStats = pool.stats();
    assert_eq!(stats_reused.get_backing_allocations(), 2);
    assert_eq!(stats_reused.get_reuse_hits(), 1);
}

#[test]
fn game_engine3d_split_static_dynamic_bvh_refit_and_hud_dirty_taa_isolation() {
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let initial_static_rebuilds: u64 = world.get_static_bvh_rebuilds();
    let initial_dynamic_refits: u64 = world.get_dynamic_bvh_refits();
    let v_idx: usize = world.vehicle_index().unwrap();
    assert!(world.get_objects()[v_idx].get_is_dynamic());
    assert!(!world.get_dynamic_bvh().is_empty());
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..8 {
        world.step_simulation(0.05, &input, &ActionMap::default());
        world.ensure_bvh();
    }
    assert_eq!(world.get_static_bvh_rebuilds(), initial_static_rebuilds);
    assert!(world.get_dynamic_bvh_refits() > initial_dynamic_refits);
    let moved_pos: Vec3 = world.get_objects()[v_idx].get_transform().get_position();
    let ray_origin: Vec3 = Vec3::new(
        moved_pos.get_x(),
        moved_pos.get_y() + 8.0,
        moved_pos.get_z(),
    );
    let ray_dir: Vec3 = Vec3::new(0.0, -1.0, 0.0);
    let ray_inv: Vec3 = Vec3::new(1e30, -1.0, 1e30);
    let hit: Option<(f32, bool, usize)> = World3D::trace_closest_split(
        (world.get_bvh(), world.get_dynamic_bvh()),
        (ray_origin, ray_dir, ray_inv),
        (0.001, 30.0),
    );
    assert!(hit.is_some());
    assert!(hit.unwrap().1);
    let mut renderer: Renderer3D = Renderer3D::default();
    let config_spec: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Medium);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
    let lease: PooledFrameLease = renderer
        .render_world_into_pool(&mut world, 240, 144, &config_spec, &pool, 1)
        .unwrap();
    assert!(lease.get_width() >= 240);
    assert!(lease.get_height() >= 144);
    drop(lease);
    let rev_before: u64 = world.get_world_revision();
    let (_, reused_first): (&[u8], bool) =
        renderer.render_world_or_reuse_cached(&mut world, 240, 144, &config_spec);
    assert!(!reused_first);
    let taa_before: u32 = renderer.get_taa_accumulated_frames();
    let (_, reused_hud_only): (&[u8], bool) =
        renderer.render_world_or_reuse_cached(&mut world, 240, 144, &config_spec);
    assert!(reused_hud_only);
    assert_eq!(renderer.get_taa_accumulated_frames(), taa_before);
    assert_eq!(world.get_world_revision(), rev_before);
    world.bump_world_revision();
    let (_, reused_after_world_change): (&[u8], bool) =
        renderer.render_world_or_reuse_cached(&mut world, 240, 144, &config_spec);
    assert!(!reused_after_world_change);
}

#[test]
fn game_frame_pacing_controller_eliminates_double_gating_and_defers_non_vsync_events() {
    let mut pacer: FramePacingController = FramePacingController::new(144.0, true, None, 2);
    assert!(pacer.should_bypass_software_gate());
    let first: PacingDecision = pacer.evaluate(FramePacingTrigger::LifecycleFirstFrame, 1_000_000);
    assert_eq!(first.get_action(), PacingAction::RenderWithoutSimAdvance);
    assert_eq!(first.get_sim_dt_secs(), 0.0);
    let input_dec: PacingDecision = pacer.evaluate(FramePacingTrigger::InputEvent, 2_000_000);
    assert_eq!(input_dec.get_action(), PacingAction::DeferToNextVsync);
    assert_eq!(input_dec.get_sim_dt_secs(), 0.0);
    let safe_dec: PacingDecision = pacer.evaluate(FramePacingTrigger::SafeAreaChanged, 3_000_000);
    assert_eq!(safe_dec.get_action(), PacingAction::DeferToNextVsync);
    let fs_dec: PacingDecision = pacer.evaluate(FramePacingTrigger::FullscreenChanged, 4_000_000);
    assert_eq!(fs_dec.get_action(), PacingAction::DeferToNextVsync);
    let period_ns: u64 = pacer.display_period_ns();
    let t1: u64 = 10_000_000;
    let vsync1: PacingDecision = pacer.evaluate(FramePacingTrigger::Vsync, t1);
    assert_eq!(vsync1.get_action(), PacingAction::StepAndRender);
    assert!((vsync1.get_sim_dt_secs() - (1.0 / 144.0)).abs() < 0.001);
    let vsync2: PacingDecision = pacer.evaluate(FramePacingTrigger::Vsync, t1 + period_ns);
    assert_eq!(vsync2.get_action(), PacingAction::StepAndRender);
    let backpressure: PacingDecision =
        pacer.evaluate(FramePacingTrigger::Vsync, t1 + period_ns * 2);
    assert_eq!(backpressure.get_action(), PacingAction::WaitInFlight);
    pacer.notify_present_completed();
    pacer.notify_present_completed();
    pacer.set_user_fps_cap(Some(60));
    assert!(!pacer.should_bypass_software_gate());
    let capped_skip: PacingDecision =
        pacer.evaluate(FramePacingTrigger::Vsync, t1 + period_ns + 4_000_000);
    assert_eq!(capped_skip.get_action(), PacingAction::SkipUserCap);
    let capped_go: PacingDecision =
        pacer.evaluate(FramePacingTrigger::Vsync, t1 + period_ns + 20_000_000);
    assert_eq!(capped_go.get_action(), PacingAction::StepAndRender);
    let stats: FramePacingStats = pacer.get_stats();
    assert_eq!(stats.get_deferred_non_vsync_events(), 3);
    assert_eq!(stats.get_in_flight_waits(), 1);
    assert_eq!(stats.get_user_cap_skips(), 1);
}

#[test]
fn game_frame_pacing_controller_has_zero_false_missed_vsyncs_and_clamps_dt_up_to_1000hz() {
    let rates: [f32; 4] = [240.0, 360.0, 480.0, 1000.0];
    for hz in rates {
        let mut pacer: FramePacingController = FramePacingController::for_display_hz(hz);
        assert!((pacer.get_display_hz() - hz).abs() < 0.01);
        assert!(pacer.should_bypass_software_gate());
        pacer.set_user_fps_cap(Some(60));
        let period_ns: u64 = pacer.display_period_ns();
        let mut timestamp_val: u64 = 10_000_000;
        let mut rendered: u32 = 0;
        for _ in 0..240_u32 {
            let dec: PacingDecision = pacer.evaluate(FramePacingTrigger::Vsync, timestamp_val);
            if dec.get_action() == PacingAction::StepAndRender {
                rendered += 1;
                assert!(dec.get_sim_dt_ns() <= pacer.get_fixed_step_ns().saturating_mul(2));
                pacer.notify_present_completed();
            }
            timestamp_val += period_ns;
        }
        let stats: FramePacingStats = pacer.get_stats();
        assert_eq!(stats.get_missed_vsync_intervals(), 0);
        assert!(stats.get_user_cap_skips() > 0);
        assert!(rendered > 0);
    }
    let mut breakpoint_tier: FramePacingController =
        FramePacingController::new(240.0, true, None, 2);
    let p_ns: u64 = breakpoint_tier.display_period_ns();
    let d0: PacingDecision = breakpoint_tier.evaluate(FramePacingTrigger::Vsync, 10_000_000);
    let d1: PacingDecision = breakpoint_tier.evaluate(FramePacingTrigger::Vsync, 10_000_000 + p_ns);
    let d2: PacingDecision =
        breakpoint_tier.evaluate(FramePacingTrigger::Vsync, 10_000_000 + p_ns * 2);
    let d3: PacingDecision =
        breakpoint_tier.evaluate(FramePacingTrigger::Vsync, 10_000_000 + p_ns * 3);
    assert_eq!(d0.get_action(), PacingAction::StepAndRender);
    assert_eq!(d1.get_action(), PacingAction::StepAndRender);
    assert_eq!(d2.get_action(), PacingAction::WaitInFlight);
    assert_eq!(d3.get_action(), PacingAction::WaitInFlight);
    assert_eq!(breakpoint_tier.get_stats().get_missed_vsync_intervals(), 0);
    assert_eq!(breakpoint_tier.get_stats().get_in_flight_waits(), 2);
    breakpoint_tier.on_display_mode_changed(360.0);
    assert!((breakpoint_tier.get_display_hz() - 360.0).abs() < 0.01);
    breakpoint_tier.on_resume();
    assert_eq!(breakpoint_tier.get_in_flight_frames(), 0);
    let after_resume: PacingDecision =
        breakpoint_tier.evaluate(FramePacingTrigger::Vsync, 9_000_000_000);
    assert_eq!(after_resume.get_action(), PacingAction::StepAndRender);
    assert_eq!(breakpoint_tier.get_stats().get_missed_vsync_intervals(), 0);
    assert!(after_resume.get_sim_dt_ns() <= breakpoint_tier.get_fixed_step_ns().saturating_mul(2));
}

#[test]
fn game_frame_clock_u64_ns_hysteresis_and_dt_invariant_fps_ema_at_high_refresh() {
    let mut clock_60: FrameClock = FrameClock::for_sim_hz(60, 4);
    let base_60: u64 = 16_666_667;
    let jitters: [i64; 8] = [
        -50_000, 42_000, -35_000, 55_000, -40_000, 30_000, -25_000, 48_000,
    ];
    for frame in 0..600_usize {
        let dt_ns: u64 = (base_60 as i64 + jitters[frame & 7]) as u64;
        let steps: u32 = clock_60.tick_ns(dt_ns);
        assert_eq!(steps, 1);
    }
    let high_rates: [(u64, u32); 3] = [(240, 4), (360, 6), (480, 8)];
    for (hz, ratio) in high_rates {
        let mut clock: FrameClock = FrameClock::for_sim_hz(60, 4);
        let nominal_ns: u64 = 1_000_000_000 / hz;
        let mut total_steps: u32 = 0;
        let mut max_steps_single: u32 = 0;
        let frames: u32 = ratio * 120;
        for item_index in 0..frames {
            let jitter: i64 = if (item_index & 1) == 0 {
                18_000
            } else {
                -18_000
            };
            let dt_ns: u64 = (nominal_ns as i64 + jitter) as u64;
            let source_val: u32 = clock.tick_ns(dt_ns);
            max_steps_single = max_steps_single.max(source_val);
            total_steps += source_val;
        }
        assert!(max_steps_single <= 1);
        assert!((total_steps as i32 - 120).abs() <= 2);
    }
    let mut ema_60: FrameClock = FrameClock::for_sim_hz(60, 4);
    let mut ema_480: FrameClock = FrameClock::for_sim_hz(60, 4);
    let _: u32 = ema_60.tick_ns(16_666_667);
    let _: u32 = ema_480.tick_ns(16_666_667);
    for _ in 0..30_u32 {
        let _: u32 = ema_60.tick_ns(8_333_333);
    }
    for _ in 0..120_u32 {
        let _: u32 = ema_480.tick_ns(2_083_333);
    }
    assert!(ema_60.get_fps() > 95.0 && ema_60.get_fps() < 125.0);
    assert!(ema_480.get_fps() > 280.0 && ema_480.get_fps() <= 490.0);
}

struct GpuCompositeProbeScene {
    tex: GpuTextureHandle,
}

impl GameScene for GpuCompositeProbeScene {
    fn fixed_update(&mut self, _dt: f32, _input: &InputState) {}

    fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let _: bool = ctx.composite_gpu_texture(Rect::new(0.0, 0.0, 160.0, 120.0), self.tex);
    }
}

#[test]
fn game_zero_alloc_input_snapshot_pooled_frame_and_2d_engine_hot_paths() {
    let mut input: InputState = InputState::new();
    let wid: WindowId = WindowId::new(1);
    input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    input.ingest(&WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(24.0, 32.0),
    ));
    let copied: InputState = input;
    assert!(copied.is_key_down(KeyCode::Space));
    assert!(copied.is_key_just_pressed(KeyCode::Space));
    assert!(copied.is_button_down(PointerButton::Primary));
    assert!(copied.is_button_just_pressed(PointerButton::Primary));
    let mut world: GameWorld = GameWorld::with_capacity(32);
    let e0: EntityId = world.spawn(EntityTag::Player, Point::new(20.0, 100.0));
    let e1: EntityId = world.spawn(EntityTag::Enemy, Point::new(140.0, 100.0));
    let e2: EntityId = world.spawn(EntityTag::Enemy, Point::new(240.0, 140.0));
    for eid in [e0, e1, e2] {
        if let Some(ent) = world.get_entity_mut(eid) {
            ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.5, 0.0)));
            ent.set_collider(Some(Collider2D::circle(
                14.0,
                COLLISION_LAYER_ENEMY,
                COLLISION_LAYER_ALL,
                false,
            )));
        }
    }
    let cam0: Camera2D = Camera2D::at(Point::new(0.0, 0.0), 1.0);
    let snap0: World2DSnapshot = World2DSnapshot::capture(&world, cam0, false, Vec::new());
    let mut dbl: DoubleBufferedSnapshot<World2DSnapshot> = DoubleBufferedSnapshot::new(snap0);
    let mut sample_out: World2DSnapshot = World2DSnapshot::default();
    dbl.sample_into(0.5, &mut sample_out);
    let sample_ptr: *const EntityPose2D = sample_out.get_entities().as_ptr();
    let sample_cap: usize = sample_out.get_entities().capacity();
    let cached_ptr: *const EntityPose2D = dbl.sample_cached(0.5).get_entities().as_ptr();
    for step_i in 1..20_u64 {
        world.set_tick(step_i);
        if let Some(ent) = world.get_entity_mut(e0) {
            ent.get_mut_transform()
                .set_position(Point::new(20.0 + (step_i as f32) * 4.0, 100.0));
        }
        dbl.capture_into(|slot: &mut World2DSnapshot| {
            slot.capture_into(&world, cam0, false, &[]);
        });
        dbl.sample_into(0.5, &mut sample_out);
        assert_eq!(sample_out.get_entities().as_ptr(), sample_ptr);
        assert_eq!(sample_out.get_entities().capacity(), sample_cap);
        let borrowed: &World2DSnapshot = dbl.sample_cached(0.5);
        assert_eq!(borrowed.get_entities().as_ptr(), cached_ptr);
    }
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
    let mut lease: PooledFrameLease = pool.acquire(16, 16, 1).unwrap();
    lease.get_mut_pixels().resize(16 * 16 * 4, 128);
    let ref_a: PooledFrameRef = lease.to_frame_ref();
    let ref_b: PooledFrameRef = lease.to_frame_ref();
    assert!(ref_a.ptr_eq(&ref_b));
    drop(ref_a);
    drop(ref_b);
    drop(lease);
    let sheet_a: SpriteSheet =
        SpriteSheet::from_grid(ImageBuffer::new(16, 16, vec![200; 16 * 16 * 4]), 8, 8);
    let sheet_b: SpriteSheet = sheet_a.clone();
    assert!(Arc::ptr_eq(
        sheet_a.shared_pixels(),
        sheet_b.shared_pixels()
    ));
    let mut tilemap: TileMap = TileMap::empty(24, 24, 16.0);
    let wall: u16 = tilemap.add_palette_entry(TilePaletteEntry::new(
        Color::hex(0x334155),
        Color::hex(0x64748B),
        true,
    ));
    for col in 2..10_usize {
        tilemap.set_tile(col, 3, wall);
    }
    assert!(!tilemap.has_fresh_chunk_cache());
    tilemap.rebuild_chunk_cache();
    assert!(tilemap.has_fresh_chunk_cache());
    assert!(!tilemap.cached_chunks().is_empty());
    tilemap.set_tile(12, 3, wall);
    assert!(!tilemap.has_fresh_chunk_cache());
    let mut phys: PhysicsWorld2D = PhysicsWorld2D::with_config(PhysicsConfig::default());
    let _: &[CollisionEvent] = phys.step_in_place(&mut world, 1.0 / 60.0);
    let ray_dirs: [Point; 3] = [
        Point::new(1.0, 0.0),
        Point::new(1.0, 0.25),
        Point::new(0.8, -0.1),
    ];
    for dir in ray_dirs {
        let brute: Option<RaycastHit> = PhysicsWorld2D::raycast(
            &world,
            Point::new(0.0, 100.0),
            dir,
            400.0,
            COLLISION_LAYER_ALL,
        );
        let dda: Option<RaycastHit> = phys.raycast_grid(
            &world,
            Point::new(0.0, 100.0),
            dir,
            400.0,
            COLLISION_LAYER_ALL,
        );
        assert_eq!(
            brute.map(|height_val: RaycastHit| height_val.get_entity()),
            dda.map(|span_height: RaycastHit| span_height.get_entity())
        );
        if let (Some(bh), Some(dh)) = (brute, dda) {
            assert!((bh.get_distance() - dh.get_distance()).abs() < 1e-3);
        }
    }
    let mut bus: AudioBus = AudioBus::default();
    let mut drained: Vec<AudioCommand> = Vec::with_capacity(8);
    bus.play(SoundCue::Laser, 0.8, 0.0, 1.0);
    bus.play(SoundCue::Pickup, 0.6, 0.2, 1.1);
    let q_cap: usize = bus.get_queue().capacity();
    bus.drain_into(&mut drained);
    assert_eq!(drained.len(), 2);
    assert!(bus.get_queue().capacity() >= q_cap);
    let tex: GpuTextureHandle =
        GpuTextureHandle::new(77, 3, 1, (320, 200), GpuTextureFormat::Rgba8Unorm, 1, true);
    let gpu_host: GameEngineHost = GameEngineHost::new(GpuCompositeProbeScene { tex }, 1.0 / 60.0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(160, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let host_c: GameEngineHost = gpu_host.clone();
    let _: NodeId = app.mount(move || {
        host_c.mount_viewport(
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(120.0)),
        )
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let desc: GpuCompositeDescriptor = gpu_host.take_last_gpu_composite().unwrap();
    assert_eq!(desc.get_handle(), tex);
    assert!(gpu_host.last_gpu_composite().is_none());
}

#[test]
fn game_engine3d_interpolated_object_space_dynamic_rt_zero_bvh_rebuilds() {
    let mut world: World3D = World3D::default();
    let ground_mesh: Mesh3D = Mesh3D::from_ground_desc(&{
        let mut item_val: GroundPlaneDesc = GroundPlaneDesc::new("rt_ground", 60.0, 60.0);
        let _: &mut GroundPlaneDesc = item_val.set_subdivisions(2);
        let _: &mut GroundPlaneDesc =
            item_val.set_material(PbrMaterial::dielectric(Color::hex(0x475569), 0.7));
        item_val
    });
    let cube_mesh: Mesh3D = Mesh3D::from_box_desc(&{
        let mut item_val: BoxMeshDesc = BoxMeshDesc::new("moving_cube", Vec3::new(2.0, 2.0, 2.0));
        let _: &mut BoxMeshDesc = item_val.set_ground_pivot(true);
        let _: &mut BoxMeshDesc =
            item_val.set_material(PbrMaterial::metallic(Color::hex(0xF43F5E), 0.2));
        item_val
    });
    let ground_id: usize = world.register_mesh(MeshLodChain::from_mesh(ground_mesh));
    let cube_id: usize = world.register_mesh(MeshLodChain::from_mesh(cube_mesh));
    let _: usize = world.spawn_with(&SpawnObjectDesc::new("ground", ground_id));
    let dyn_idx: usize = world.spawn_with(&{
        let mut item_val: SpawnObjectDesc = SpawnObjectDesc::new("mover", cube_id);
        let _: &mut SpawnObjectDesc = item_val.set_transform(Transform3D::new(
            Vec3::new(0.0, 0.0, -8.0),
            0.0,
            Vec3::splat(1.0),
        ));
        let _: &mut SpawnObjectDesc = item_val.set_is_dynamic(true);
        item_val
    });
    world.ensure_bvh();
    let snap0: World3DSnapshot = World3DSnapshot::capture(&world, 0, false, Vec::new(), Vec::new());
    let mut snaps: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(snap0);
    let tr1: Transform3D = Transform3D::new(Vec3::new(10.0, 0.0, -8.0), 0.0, Vec3::splat(1.0));
    world.get_mut_objects()[dyn_idx].set_transform(tr1);
    world.ensure_bvh();
    let snap1: World3DSnapshot = World3DSnapshot::capture(&world, 1, false, Vec::new(), Vec::new());
    snaps.commit(snap1);
    let rebuilds_before: u64 = world.get_dynamic_bvh_rebuilds();
    let refits_before: u64 = world.get_dynamic_bvh_refits();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    config_spec.set_resolution_scale(1.0);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
    let lease_mid: PooledFrameLease = renderer
        .render_world_interpolated_into_pool(
            &mut world,
            &snaps,
            0.5,
            (240, 144),
            &config_spec,
            (&pool, 1),
        )
        .unwrap();
    assert!(!lease_mid.as_slice().is_empty());
    assert_eq!(world.get_dynamic_bvh_rebuilds(), rebuilds_before);
    assert_eq!(world.get_dynamic_bvh_refits(), refits_before);
    drop(lease_mid);
    let mid_tr: Transform3D = Transform3D::new(Vec3::new(5.0, 0.0, -8.0), 0.0, Vec3::splat(1.0));
    let mid_wb: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(4.0, 0.0, -9.0), Vec3::new(6.0, 2.0, -7.0));
    world.override_dynamic_instance_pose(dyn_idx, mid_tr, mid_wb);
    let ray_mid: Ray3D = Ray3D::new(Vec3::new(5.0, 6.0, -8.0), Vec3::new(0.0, -1.0, 0.0));
    let ray_old: Ray3D = Ray3D::new(Vec3::new(0.0, 6.0, -8.0), Vec3::new(0.0, -1.0, 0.0));
    let ray_new: Ray3D = Ray3D::new(Vec3::new(10.0, 6.0, -8.0), Vec3::new(0.0, -1.0, 0.0));
    let hit_mid: RayHit3D = world
        .trace_closest_object_space(&ray_mid, 0.01, 20.0)
        .unwrap();
    let hit_old: RayHit3D = world
        .trace_closest_object_space(&ray_old, 0.01, 20.0)
        .unwrap();
    let hit_new: RayHit3D = world
        .trace_closest_object_space(&ray_new, 0.01, 20.0)
        .unwrap();
    assert!((hit_mid.get_distance() - 4.0).abs() < 0.05);
    assert!((hit_old.get_distance() - 6.0).abs() < 0.05);
    assert!((hit_new.get_distance() - 6.0).abs() < 0.05);
    assert!(world.trace_any_shadow_object_space(&ray_mid, 0.01, 5.0));
    assert!(!world.trace_any_shadow_object_space(&ray_old, 0.01, 5.0));
    assert!(!world.trace_any_shadow_object_space(&ray_new, 0.01, 5.0));
    let pkt: RayPacket4 = RayPacket4::from_rays(&[ray_mid, ray_old, ray_new, ray_mid]);
    let pkt_hits: [Option<RayHit3D>; 4] = world.trace_closest_packet4(&pkt, 0b1111, 0.01, 20.0);
    assert!((pkt_hits[0].unwrap().get_distance() - 4.0).abs() < 0.05);
    assert!((pkt_hits[1].unwrap().get_distance() - 6.0).abs() < 0.05);
    assert!((pkt_hits[2].unwrap().get_distance() - 6.0).abs() < 0.05);
    assert!((pkt_hits[3].unwrap().get_distance() - 4.0).abs() < 0.05);
    assert_eq!(world.get_dynamic_bvh_rebuilds(), rebuilds_before);
    assert_eq!(world.get_dynamic_bvh_refits(), refits_before);
}

#[test]
fn game_engine3d_bvh4_single_and_packet4_parity_vs_bruteforce() {
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let bvh: &Bvh3D = world.get_bvh();
    let tris: &[BvhTriangle] = bvh.get_triangles().as_slice();
    assert!(!tris.is_empty());
    let mut rays: Vec<Ray3D> = Vec::with_capacity(64);
    for idx in 0..64_usize {
        let factor_val: f32 = idx as f32;
        let ox: f32 = ((idx % 8) as f32 - 3.5) * 8.0;
        let oy: f32 = 4.0 + ((idx / 8) as f32) * 3.5;
        let oz: f32 = -5.0 - factor_val * 1.25;
        let dx: f32 = ((factor_val * 1.7).sin()) * 0.65;
        let dy: f32 = -0.35 - ((factor_val * 0.9).cos().abs()) * 0.45;
        let dz: f32 = -0.55 - ((factor_val * 1.3).sin().abs()) * 0.4;
        rays.push(Ray3D::new(Vec3::new(ox, oy, oz), Vec3::new(dx, dy, dz)));
    }
    let t_min: f32 = 0.05;
    let t_max: f32 = 120.0;
    for ray in rays.iter() {
        let mut ref_t: f32 = t_max;
        let mut ref_hit: bool = false;
        for tri in tris.iter() {
            if let Some(blend_factor) = tri.intersect(ray, t_min, ref_t) {
                ref_t = blend_factor;
                ref_hit = true;
            }
        }
        let bvh_hit: Option<RayHit3D> = bvh.trace_closest(ray, t_min, t_max);
        let bvh_occ: bool = bvh.trace_any_shadow(ray, t_min, t_max);
        assert_eq!(bvh_hit.is_some(), ref_hit);
        assert_eq!(bvh_occ, ref_hit);
        if let Some(hit) = bvh_hit {
            assert!((hit.get_distance() - ref_t).abs() < 1e-2);
        }
    }
    let (quads, _): (&[[Ray3D; 4]], &[Ray3D]) = rays.as_chunks::<4>();
    for quad in quads {
        let pkt: RayPacket4 = RayPacket4::from_rays(quad);
        let mut best_t: [f32; 4] = [t_max; 4];
        let mut best_idx: [usize; 4] = [usize::MAX; 4];
        bvh.trace_closest_packet4(&pkt, 0b1111, t_min, &mut best_t, &mut best_idx);
        let mut cache_tri: u32 = u32::MAX;
        let occ_mask: u8 = bvh.trace_any_shadow_packet4(&pkt, 0b1111, t_min, t_max, &mut cache_tri);
        for lane in 0..4_usize {
            let single: Option<RayHit3D> = bvh.trace_closest(&quad[lane], t_min, t_max);
            let single_occ: bool = bvh.trace_any_shadow(&quad[lane], t_min, t_max);
            assert_eq!(((occ_mask >> lane) & 1) != 0, single_occ);
            assert_eq!(best_idx[lane] != usize::MAX, single.is_some());
            if let Some(sh) = single {
                assert!((best_t[lane] - sh.get_distance()).abs() < 1e-2);
            }
        }
    }
}

#[test]
fn game_engine3d_spatial_physics_binary_skeleton_drs_presets_and_gpu_descriptor() {
    let mut phys3d: PhysicsWorld3D = PhysicsWorld3D::default();
    for item_index in 0..24_usize {
        let gx: f32 = ((item_index % 4) as f32) * 1.1;
        let gz: f32 = ((item_index / 4) as f32) * 1.1;
        let mut body: RigidBody3D =
            RigidBody3D::dynamic_box(Vec3::new(gx, 0.5, gz), Vec3::splat(0.6), 1.0);
        body.set_velocity(Vec3::new(0.2, 0.0, -0.1));
        let _: usize = phys3d.add_body(body);
    }
    let contacts: usize = phys3d.step(1.0 / 60.0);
    assert!(contacts > 0);
    let mut rig: SkeletonRig3D = SkeletonRig3D::default();
    let root_j: usize = rig.add_joint("root", None, Transform3D::default());
    let tip_j: usize = rig.add_joint("tip", Some(root_j), Transform3D::default());
    let mut keys: Vec<Keyframe3D> = Vec::with_capacity(32);
    for entry_index in 0..32_usize {
        let blend_factor: f32 = (entry_index as f32) * 0.1;
        keys.push(Keyframe3D::new(
            blend_factor,
            Transform3D::new(
                Vec3::new(blend_factor * 2.0, 0.0, 0.0),
                0.0,
                Vec3::splat(1.0),
            ),
        ));
    }
    let clip: AnimationClip3D =
        AnimationClip3D::new("slide", 3.1, false).with_track(JointTrack3D::new(tip_j, keys));
    let mut pose_scratch: SkeletonPoseSnapshot = SkeletonPoseSnapshot::default();
    let mut mats_scratch: Vec<Mat4> = Vec::with_capacity(4);
    rig.sample_world_matrices_into(
        &clip,
        1.55,
        Transform3D::default(),
        &mut pose_scratch,
        &mut mats_scratch,
    );
    let mat_ptr: *const Mat4 = mats_scratch.as_ptr();
    assert_eq!(mats_scratch.len(), 2);
    assert!((mats_scratch[1].get_elements()[12] - 3.1).abs() < 0.05);
    for source_val in 0..10_u32 {
        let time_step: f32 = 0.25 + (source_val as f32) * 0.2;
        rig.sample_world_matrices_into(
            &clip,
            time_step,
            Transform3D::default(),
            &mut pose_scratch,
            &mut mats_scratch,
        );
        assert_eq!(mats_scratch.as_ptr(), mat_ptr);
        assert!((mats_scratch[1].get_elements()[12] - time_step * 2.0).abs() < 0.05);
    }
    for hz in [240.0_f32, 360.0, 480.0, 1000.0] {
        let mut config_spec: RenderQualityConfig =
            RenderQualityConfig::for_target_hz(QualityPreset::High, hz);
        assert!(!config_spec.get_dynamic_resolution());
        assert!((config_spec.get_target_fps() - hz).abs() < 0.01);
        let s0: f32 = config_spec.get_resolution_scale();
        assert!((s0 - 1.0).abs() < 1.0e-5);
        config_spec.adjust_dynamic_resolution(hz * 0.5);
        assert!((config_spec.get_resolution_scale() - s0).abs() < 1.0e-5);
    }
    let mut renderer: Renderer3D = Renderer3D::default();
    let gpu_tex: GpuTextureHandle =
        GpuTextureHandle::new(99, 5, 2, (1200, 600), GpuTextureFormat::Rgba8Unorm, 1, true);
    renderer.attach_gpu_target(gpu_tex, Rect::new(0.0, 0.0, 1200.0, 600.0));
    let desc: GpuCompositeDescriptor = renderer.prepare_gpu_composite_descriptor(1).unwrap();
    assert_eq!(desc.get_handle(), gpu_tex);
}

#[test]
fn game_engine3d_temporal_probe_reuse_and_invalidation() {
    let mut world: World3D = World3D::create_open_world_city();
    let mut config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::High);
    config_spec.set_ray_tracing(RayTracingMode::ShadowsAndReflections);
    config_spec.set_resolution_scale(1.0);
    let mut renderer: Renderer3D = Renderer3D::default();
    let frame0: ImageBuffer = renderer.render_world(&mut world, 400, 225, &config_spec);
    let rays0: usize = renderer.get_last_stats().get_rays_traced();
    assert!(rays0 > 0);
    assert_eq!(frame0.get_pixels().len(), (400 * 225 * 4) as usize);
    assert!(
        frame0
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px: &[u8; 4]| px[3] == 255)
    );
    let frame1: ImageBuffer = renderer.render_world(&mut world, 400, 225, &config_spec);
    let rays1: usize = renderer.get_last_stats().get_rays_traced();
    assert!(rays1 < rays0);
    assert!(
        frame1
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px: &[u8; 4]| px[3] == 255)
    );
    let mut sun: DirectionalLight3D = world.get_sun();
    sun.set_direction(Vec3::new(-0.6, 0.7, 0.35).normalize());
    world.set_sun(sun);
    let _: ImageBuffer = renderer.render_world(&mut world, 400, 225, &config_spec);
    let rays_after_sun: usize = renderer.get_last_stats().get_rays_traced();
    assert!(rays_after_sun > rays1);
    renderer.invalidate_taa_history();
    let _: ImageBuffer = renderer.render_world(&mut world, 400, 225, &config_spec);
    let rays_after_inval: usize = renderer.get_last_stats().get_rays_traced();
    assert!(rays_after_inval > rays1);
}

#[test]
fn game_viewport_opaque_swar_bilinear_and_nearest_blit_fidelity() {
    let src_w: u32 = 64;
    let src_h: u32 = 36;
    let mut opaque_px: Vec<u8> = Vec::with_capacity((src_w * src_h * 4) as usize);
    for pos_y in 0..src_h {
        for pos_x in 0..src_w {
            opaque_px.push(((pos_x * 255) / (src_w - 1)) as u8);
            opaque_px.push(((pos_y * 255) / (src_h - 1)) as u8);
            opaque_px.push(140);
            opaque_px.push(255);
        }
    }
    let opaque_img: ImageBuffer = ImageBuffer::new(src_w, src_h, opaque_px);
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(160.0, 90.0), 1.0);
    display_list.push(DrawCommand::Clear(Color::hex(0x000000)));
    display_list.push(DrawCommand::Image {
        rect: Rect::new(0.0, 0.0, 160.0, 90.0),
        buffer: opaque_img,
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    let mut stroke_width: SoftwareRenderer =
        SoftwareRenderer::with_config(160, 90, RenderConfig::software());
    let _: (usize, usize) = stroke_width.render(&display_list, DamageRegion::full());
    let fb_bi: &[u8] = stroke_width.get_framebuffer().get_pixels().as_slice();
    assert_eq!(fb_bi.len(), (160 * 90 * 4) as usize);
    assert!(
        fb_bi
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px: &[u8; 4]| px[3] == 255)
    );
    let tl_r: u8 = fb_bi[0];
    let br_off: usize = ((89 * 160) + 159) * 4;
    let br_r: u8 = fb_bi[br_off];
    let br_g: u8 = fb_bi[br_off + 1];
    let br_b: u8 = fb_bi[br_off + 2];
    assert!(tl_r <= 8);
    assert!(br_r >= 245);
    assert!(br_g >= 245);
    assert_eq!(br_b, 140);
    let mut nn_cfg: RenderConfig = RenderConfig::software();
    nn_cfg.set_antialiasing(AntialiasingMode::None);
    let mut sw_nn: SoftwareRenderer = SoftwareRenderer::with_config(160, 90, nn_cfg);
    let _: (usize, usize) = sw_nn.render(&display_list, DamageRegion::full());
    let fb_nn: &[u8] = sw_nn.get_framebuffer().get_pixels().as_slice();
    assert!(
        fb_nn
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px: &[u8; 4]| px[3] == 255)
    );
    assert!(fb_nn[br_off] >= 245);
    assert!(fb_nn[br_off + 1] >= 245);
    let mut semi_px: Vec<u8> = Vec::with_capacity((src_w * src_h * 4) as usize);
    for _ in 0..(src_w * src_h) {
        semi_px.extend_from_slice(&[200, 0, 0, 128]);
    }
    let semi_img: ImageBuffer = ImageBuffer::new(src_w, src_h, semi_px);
    let mut dl_semi: DisplayList = DisplayList::default();
    dl_semi.reset(Size::new(160.0, 90.0), 1.0);
    dl_semi.push(DrawCommand::Clear(Color::rgb(0, 0, 200)));
    dl_semi.push(DrawCommand::Image {
        rect: Rect::new(0.0, 0.0, 160.0, 90.0),
        buffer: semi_img,
        radius: CornerRadius::default(),
        opacity: 1.0,
    });
    let _: (usize, usize) = stroke_width.render(&dl_semi, DamageRegion::full());
    let mid_off: usize = ((45 * 160) + 80) * 4;
    let fb_semi: &[u8] = stroke_width.get_framebuffer().get_pixels().as_slice();
    assert!(fb_semi[mid_off] >= 85 && fb_semi[mid_off] <= 115);
    assert!(fb_semi[mid_off + 2] >= 85 && fb_semi[mid_off + 2] <= 115);
}

#[test]
fn fixed_timestep_3d_session_is_invariant_across_60_144_240_hz_and_shared_gpu_zero_readback() {
    let cadences: [(f32, usize, u64); 4] = [
        (60.0, 60, 16_666_667),
        (120.0, 120, 8_333_333),
        (144.0, 144, 6_944_444),
        (240.0, 240, 4_166_667),
    ];
    let mut final_positions: Vec<f32> = Vec::new();
    for (hz, frame_count, dt_ns) in cadences.into_iter() {
        let mut session: FixedTimestep3DSession = FixedTimestep3DSession::new(60, 8, hz);
        let mut prev_pos: f32 = 0.0;
        let mut cur_pos: f32 = 0.0;
        let mut saw_mid_alpha: bool = false;
        for _ in 0..frame_count {
            let outcome: SimPresentFrame = session.advance_present_ns(dt_ns, |step_dt: f32| {
                prev_pos = cur_pos;
                cur_pos += 120.0 * step_dt;
            });
            if outcome.get_interpolated_only()
                && outcome.get_render_alpha() > 0.05
                && outcome.get_render_alpha() < 0.95
            {
                saw_mid_alpha = true;
            }
            let interp: f32 = FixedTimestep3DSession::interpolate_scalar(
                prev_pos,
                cur_pos,
                outcome.get_render_alpha(),
            );
            assert!(interp >= prev_pos - 1e-4 && interp <= cur_pos + 1e-4);
        }
        assert_eq!(session.get_sim_steps_total(), 60);
        assert_eq!(session.get_present_frames_total(), frame_count as u64);
        if frame_count > 60 {
            assert_eq!(
                session.get_interpolated_only_frames(),
                (frame_count - 60) as u64
            );
            assert!(saw_mid_alpha);
        }
        final_positions.push(cur_pos);
    }
    for pos in final_positions.iter().skip(1) {
        assert!((*pos - final_positions[0]).abs() < 1e-3);
    }
    let mut hitch_session: FixedTimestep3DSession = FixedTimestep3DSession::new(60, 4, 144.0);
    let hitch: SimPresentFrame = hitch_session.advance_present_ns(500_000_000, |_: f32| {});
    assert!(hitch.get_fixed_steps_run() <= 4);
    assert!(hitch.get_clamped_substeps());
    assert_eq!(hitch_session.get_clamped_stall_frames(), 1);
    let device_id: u64 = 77;
    let handle: GpuTextureHandle = GpuTextureHandle::new(
        9001,
        device_id,
        1,
        (1280, 720),
        GpuTextureFormat::Rgba8Unorm,
        1,
        true,
    );
    let vp_rect: Rect = Rect::new(0.0, 0.0, 640.0, 360.0);
    let hud_rect: Rect = Rect::new(0.0, 0.0, 640.0, 48.0);
    let mut shared: GpuSharedSurface = GpuSharedSurface::new_shared(handle, vp_rect, hud_rect);
    assert!(shared.get_zero_cpu_readback());
    assert!(shared.is_shared_gpu_ready(device_id));
    let mut display_list: DisplayList = DisplayList::default();
    let mut render_ctx: GameRenderContext<'_> = GameRenderContext::new(vp_rect, &mut display_list);
    let receipt_1: SharedGpuCompositeReceipt =
        render_ctx.compose_shared_gpu_surface(&mut shared, device_id);
    assert!(receipt_1.get_zero_cpu_readback());
    assert!(receipt_1.get_world_rerendered());
    assert!(receipt_1.get_hud_composited());
    assert_eq!(receipt_1.get_cpu_readback_bytes(), 0);
    assert_eq!(receipt_1.get_upload_bytes(), 0);
    assert!(render_ctx.gpu_composite_target().is_some());
    shared.mark_hud_updated();
    let receipt_2: SharedGpuCompositeReceipt =
        render_ctx.compose_shared_gpu_surface(&mut shared, device_id);
    assert!(receipt_2.get_zero_cpu_readback());
    assert!(!receipt_2.get_world_rerendered());
    assert!(receipt_2.get_hud_composited());
    assert_eq!(receipt_2.get_cpu_readback_bytes(), 0);
    assert_eq!(receipt_2.get_upload_bytes(), 0);
    assert_eq!(shared.get_cpu_readback_bytes(), 0);
    assert_eq!(shared.get_full_frame_uploads(), 0);
    assert_eq!(shared.get_hud_only_reuses(), 1);
    assert_eq!(shared.get_shared_gpu_composites(), 2);
}

#[test]
fn engine3d_real_mesh_collision_eliminates_air_walls_and_thin_wall_tunneling() {
    let arch_obj: &str = "\
o hollow_arch
v -4.0 0.0 -1.0
v -2.5 0.0 -1.0
v -2.5 4.0 -1.0
v -4.0 4.0 -1.0
v -4.0 0.0 1.0
v -2.5 0.0 1.0
v -2.5 4.0 1.0
v -4.0 4.0 1.0
f 1 2 3
f 1 3 4
f 5 6 7
f 5 7 8
f 2 6 7
f 2 7 3
f 1 5 8
f 1 8 4
v 2.5 0.0 -1.0
v 4.0 0.0 -1.0
v 4.0 4.0 -1.0
v 2.5 4.0 -1.0
v 2.5 0.0 1.0
v 4.0 0.0 1.0
v 4.0 4.0 1.0
v 2.5 4.0 1.0
f 9 10 11
f 9 11 12
f 13 14 15
f 13 15 16
f 9 13 16
f 9 16 12
f 10 14 15
f 10 15 11
v -4.0 3.2 -1.0
v 4.0 3.2 -1.0
v 4.0 4.2 -1.0
v -4.0 4.2 -1.0
v -4.0 3.2 1.0
v 4.0 3.2 1.0
v 4.0 4.2 1.0
v -4.0 4.2 1.0
f 17 18 19
f 17 19 20
f 21 22 23
f 21 23 24
f 17 18 22
f 17 22 21
";
    let mut world: World3D = World3D::default();
    let ground_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::ground_plane(
        "arena",
        160.0,
        160.0,
        4,
        PbrMaterial::default(),
    )));
    let _: usize = world.spawn_object(
        "arena_ground",
        ground_mesh,
        Transform3D::default(),
        PbrMaterial::default(),
        false,
    );
    let _: ImportedModel3D = world
        .import_model(
            ModelFormat::Obj,
            arch_obj,
            Transform3D::default(),
            PbrMaterial::default(),
            0.0,
        )
        .unwrap();
    let clear_box: OrientedBox3D = OrientedBox3D::from_bounds(AxisAlignedBox3D::new(
        Vec3::new(-1.0, 0.1, -0.8),
        Vec3::new(1.0, 1.8, 0.8),
    ));
    assert!(world.mesh_oriented_box_collision(clear_box, None).is_none());
    let pillar_box: OrientedBox3D = OrientedBox3D::from_bounds(AxisAlignedBox3D::new(
        Vec3::new(-3.2, 0.1, -0.5),
        Vec3::new(-2.0, 1.8, 0.5),
    ));
    let pillar_hit: MeshCollisionHit3D =
        world.mesh_oriented_box_collision(pillar_box, None).unwrap();
    assert!(pillar_hit.get_penetration() > 0.0);
    let car_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "test_car",
        1.8,
        1.2,
        3.6,
        true,
        PbrMaterial::default(),
    )));
    let car_idx: usize = world.spawn_object(
        "car",
        car_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 5.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    world.set_player_vehicle_index(Some(car_idx));
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let actions: ActionMap = ActionMap::default();
    for _ in 0..16 {
        world.step_simulation(0.05, &forward_input, &actions);
    }
    let z_through_arch: f32 = world.get_objects()[car_idx]
        .get_transform()
        .get_position()
        .get_z();
    assert!(z_through_arch < -2.0);
    let mut wall_world: World3D = World3D::default();
    let g_id: usize = wall_world.register_mesh(MeshLodChain::from_mesh(Mesh3D::ground_plane(
        "flat",
        200.0,
        200.0,
        4,
        PbrMaterial::default(),
    )));
    let _: usize = wall_world.spawn_object(
        "flat_ground",
        g_id,
        Transform3D::default(),
        PbrMaterial::default(),
        false,
    );
    let thin_wall_mesh: usize = wall_world.register_mesh(MeshLodChain::from_mesh(
        Mesh3D::box_mesh("thin_wall", 16.0, 4.0, 0.25, true, PbrMaterial::default()),
    ));
    let _: usize = wall_world.spawn_object(
        "thin_wall",
        thin_wall_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    let c_mesh: usize = wall_world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "fast_car",
        1.8,
        1.2,
        3.6,
        true,
        PbrMaterial::default(),
    )));
    let fast_car: usize = wall_world.spawn_object(
        "fast_car",
        c_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 2.4), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    wall_world.set_player_vehicle_index(Some(fast_car));
    for _ in 0..6 {
        wall_world.step_simulation(0.1, &forward_input, &actions);
    }
    let stopped_z: f32 = wall_world.get_objects()[fast_car]
        .get_transform()
        .get_position()
        .get_z();
    assert!(stopped_z > 1.85);
    let quarter_pi: f32 = FRAC_PI_2 * 0.5;
    let rotated_tr: Transform3D =
        Transform3D::new(Vec3::new(0.0, 0.0, 2.25), quarter_pi, Vec3::splat(1.0));
    let local_car: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(-0.9, 0.0, -1.8), Vec3::new(0.9, 1.2, 1.8));
    let rotated_oriented_box: OrientedBox3D = rotated_tr.to_oriented_box(local_car);
    assert!(
        wall_world
            .mesh_oriented_box_collision(rotated_oriented_box, Some(fast_car))
            .is_none()
    );
    let _: bool = wall_world.teleport_object(
        fast_car,
        Transform3D::new(Vec3::new(0.0, 0.0, 2.4), -quarter_pi, Vec3::splat(1.0)),
    );
    for _ in 0..5 {
        wall_world.step_simulation(0.05, &forward_input, &actions);
    }
    let slide_pos: Vec3 = wall_world.get_objects()[fast_car]
        .get_transform()
        .get_position();
    assert!(slide_pos.get_x() > 0.5);
    assert!(slide_pos.get_z() > 1.0);
    let bar_mesh: usize = wall_world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "spinner_bar",
        10.0,
        1.0,
        0.5,
        true,
        PbrMaterial::default(),
    )));
    let spin_idx: usize = wall_world.spawn_with(
        &{
            let mut item_val: SpawnObjectDesc = SpawnObjectDesc::new("spinner", bar_mesh);
            let _: &mut SpawnObjectDesc = item_val.set_transform(Transform3D::new(
                Vec3::new(20.0, 0.0, 20.0),
                0.0,
                Vec3::splat(1.0),
            ));
            item_val
        }
        .with_spin(3.0),
    );
    let spin_z_before: f32 = wall_world.get_objects()[spin_idx]
        .get_world_bounds()
        .get_max()
        .get_z()
        - wall_world.get_objects()[spin_idx]
            .get_world_bounds()
            .get_min()
            .get_z();
    let idle_input: InputState = InputState::new();
    wall_world.step_simulation(0.4, &idle_input, &actions);
    let spin_z_after: f32 = wall_world.get_objects()[spin_idx]
        .get_world_bounds()
        .get_max()
        .get_z()
        - wall_world.get_objects()[spin_idx]
            .get_world_bounds()
            .get_min()
            .get_z();
    assert!(spin_z_after > spin_z_before + 3.0);
    let mut cam_world: World3D = World3D::default();
    let cam_car_mesh: usize = cam_world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "cam_car",
        1.8,
        1.2,
        3.6,
        true,
        PbrMaterial::default(),
    )));
    let cam_car_idx: usize = cam_world.spawn_object(
        "cam_car",
        cam_car_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    cam_world.set_player_vehicle_index(Some(cam_car_idx));
    let blocker_mesh: usize = cam_world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "cam_blocker",
        16.0,
        12.0,
        0.5,
        true,
        PbrMaterial::default(),
    )));
    let _: usize = cam_world.spawn_object(
        "cam_blocker",
        blocker_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 5.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    for _ in 0..20 {
        cam_world.step_simulation(0.1, &idle_input, &actions);
    }
    assert!(cam_world.get_camera().get_position().get_z() < 4.75);
    let mut phys: PhysicsWorld3D = PhysicsWorld3D::default();
    phys.set_gravity(Vec3::zero());
    let mut bullet: RigidBody3D =
        RigidBody3D::dynamic_box(Vec3::new(0.0, 2.0, 0.0), Vec3::splat(0.4), 1.0);
    bullet.set_velocity(Vec3::new(80.0, 0.0, 0.0));
    let b_idx: usize = phys.add_body(bullet);
    let _: usize = phys.add_body(RigidBody3D::static_box(
        Vec3::new(3.0, 2.0, 0.0),
        Vec3::new(0.1, 4.0, 4.0),
    ));
    let ccd_contacts: usize = phys.step(1.0 / 20.0);
    assert!(ccd_contacts > 0);
    assert!(phys.get_bodies()[b_idx].get_position().get_x() < 3.0);
    let mut mesh_phys: PhysicsWorld3D = PhysicsWorld3D::default();
    mesh_phys.set_gravity(Vec3::zero());
    let mut pass_body: RigidBody3D =
        RigidBody3D::dynamic_box(Vec3::new(0.0, 1.0, 3.0), Vec3::splat(0.5), 1.0);
    pass_body.set_velocity(Vec3::new(0.0, 0.0, -18.0));
    let pass_idx: usize = mesh_phys.add_body(pass_body);
    let mut hit_body: RigidBody3D =
        RigidBody3D::dynamic_box(Vec3::new(-3.2, 1.0, 3.0), Vec3::splat(0.5), 1.0);
    hit_body.set_velocity(Vec3::new(0.0, 0.0, -18.0));
    let hit_idx: usize = mesh_phys.add_body(hit_body);
    let mut total_world_hits: usize = 0;
    for _ in 0..18 {
        total_world_hits += mesh_phys.step_with_world(1.0 / 60.0, &world);
    }
    assert!(total_world_hits > 0);
    assert!(mesh_phys.get_bodies()[pass_idx].get_position().get_z() < -1.5);
    assert!(mesh_phys.get_bodies()[hit_idx].get_position().get_z() > 0.5);
}

#[test]
fn engine3d_ue5_hiz_occlusion_and_nanite_cluster_dag_work() {
    let cam: Camera3D = Camera3D {
        position: Vec3::new(0.0, 4.0, 20.0),
        yaw: -FRAC_PI_2,
        pitch: 0.0,
        fov_deg: 60.0,
        near: 0.3,
        far: 300.0,
    };
    let aspect: f32 = 640.0 / 360.0;
    let vp: Mat4 = cam.view_projection(aspect);
    let frustum: Frustum3D = Frustum3D::from_view_proj(&vp);
    let mut hiz: HiZPyramid = HiZPyramid::new(640, 360);
    hiz.clear_for_prepass();
    let wall_mesh: Mesh3D = Mesh3D::box_mesh(
        "occluder_wall",
        14.0,
        14.0,
        1.0,
        true,
        PbrMaterial::default(),
    );
    let wall_tr: Transform3D = Transform3D::new(Vec3::new(0.0, 0.0, 6.0), 0.0, Vec3::splat(1.0));
    let mvp_wall: Mat4 = vp.mul(wall_tr.to_mat4());
    let wall_verts: &[Vertex3D] = wall_mesh.get_vertices().as_slice();
    for tri in wall_mesh.get_indices().iter() {
        let c0: [f32; 4] = mvp_wall.mul_point4(wall_verts[tri[0] as usize].get_position());
        let c1: [f32; 4] = mvp_wall.mul_point4(wall_verts[tri[1] as usize].get_position());
        let c2: [f32; 4] = mvp_wall.mul_point4(wall_verts[tri[2] as usize].get_position());
        if c0[3] > 0.3 && c1[3] > 0.3 && c2[3] > 0.3 {
            let iw0: f32 = 1.0 / c0[3];
            let iw1: f32 = 1.0 / c1[3];
            let iw2: f32 = 1.0 / c2[3];
            hiz.stamp_occluder_triangle_conservative(
                [
                    (c0[0] * iw0 * 0.5 + 0.5) * 640.0,
                    (c1[0] * iw1 * 0.5 + 0.5) * 640.0,
                    (c2[0] * iw2 * 0.5 + 0.5) * 640.0,
                ],
                [
                    (0.5 - c0[1] * iw0 * 0.5) * 360.0,
                    (0.5 - c1[1] * iw1 * 0.5) * 360.0,
                    (0.5 - c2[1] * iw2 * 0.5) * 360.0,
                ],
                [iw0, iw1, iw2],
            );
        }
    }
    hiz.rebuild_mips();
    assert!(hiz.get_valid());
    assert!(hiz.mip_count() >= 4);
    let hidden_box: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(-1.5, 2.0, -6.0), Vec3::new(1.5, 5.0, -3.0));
    let visible_front: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(-1.0, 2.0, 10.0), Vec3::new(1.0, 5.0, 12.0));
    let visible_side: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(11.0, 2.0, -4.0), Vec3::new(13.0, 5.0, -2.0));
    assert!(hiz.is_bounds_occluded(hidden_box, &vp, 0.3));
    assert!(!hiz.is_bounds_occluded(visible_front, &vp, 0.3));
    assert!(!hiz.is_bounds_occluded(visible_side, &vp, 0.3));
    let car_mesh: Mesh3D = Mesh3D::sports_car("nanite_car", PbrMaterial::default());
    let dag: NaniteClusterDag = NaniteClusterDag::from_mesh(&car_mesh);
    assert!(!dag.get_nodes().is_empty());
    let hidden_tr: Transform3D = Transform3D::new(Vec3::new(0.0, 2.5, -5.0), 0.0, Vec3::splat(0.6));
    let cut_ctx_hidden: NaniteCutContext<'_> = NaniteCutContext::for_object(
        (cam.get_position(), frustum),
        (hidden_tr.to_mat4(), vp, hidden_tr.normal_mat3()),
        true,
        (311.0, 0.3, 640.0, 360.0),
        car_mesh.get_indices().len(),
    )
    .with_hiz(Some(&hiz));
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let hidden_stats: NaniteCutStats = dag.select_cut(&cut_ctx_hidden, &mut ranges);
    assert!(hidden_stats.get_clusters_hiz_culled() > 0);
    let visible_tr: Transform3D =
        Transform3D::new(Vec3::new(0.0, 2.5, 11.0), 0.0, Vec3::splat(1.0));
    let cut_ctx_vis: NaniteCutContext<'_> = NaniteCutContext::for_object(
        (cam.get_position(), frustum),
        (visible_tr.to_mat4(), vp, visible_tr.normal_mat3()),
        true,
        (311.0, 0.3, 640.0, 360.0),
        car_mesh.get_indices().len(),
    )
    .with_hiz(Some(&hiz));
    let vis_stats: NaniteCutStats = dag.select_cut(&cut_ctx_vis, &mut ranges);
    assert!(vis_stats.get_clusters_drawn() > 0);
    assert!(!ranges.is_empty());
}

#[test]
fn engine3d_ue5_lumen_radiance_cache_and_motion_vector_probe_reprojection_work() {
    let mut cache: LumenRadianceCache = LumenRadianceCache::default();
    let sun_a: Vec3 = Vec3::new(0.4, 0.8, 0.4).normalize();
    let cam_pos: Vec3 = Vec3::new(0.0, 5.0, 15.0);
    let surf_pos: Vec3 = Vec3::new(2.0, 1.0, 0.0);
    let surf_n: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    cache.begin_frame(sun_a);
    assert!(cache.lookup(surf_pos, surf_n, cam_pos).is_none());
    cache.accumulate_sample(
        surf_pos,
        surf_n,
        cam_pos,
        Vec3::new(0.8, 0.4, 0.2),
        0.9,
        1.0,
    );
    cache.accumulate_sample(
        surf_pos,
        surf_n,
        cam_pos,
        Vec3::new(0.4, 0.6, 0.4),
        0.7,
        0.8,
    );
    let (irrad, ao, vis): (Vec3, f32, f32) = cache.lookup(surf_pos, surf_n, cam_pos).unwrap();
    assert!((irrad.get_x() - 0.6).abs() < 0.05);
    assert!((ao - 0.8).abs() < 0.05);
    assert!((vis - 0.9).abs() < 0.05);
    assert!(cache.stats().get_active_cells() >= 1);
    let sun_b: Vec3 = Vec3::new(-0.8, 0.5, -0.3).normalize();
    cache.begin_frame(sun_b);
    assert!(cache.lookup(surf_pos, surf_n, cam_pos).is_none());
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let _: ImageBuffer = renderer.render_world(&mut world, 480, 270, &config_spec);
    let stats0: RenderStats3D = renderer.get_last_stats();
    assert!(stats0.get_lumen_cache_cells() > 0);
    assert!(stats0.get_active_local_lights() > 0);
    world.step_simulation(1.0 / 60.0, &input, &actions);
    world.ensure_bvh();
    let _: ImageBuffer = renderer.render_world(&mut world, 480, 270, &config_spec);
    let stats1: RenderStats3D = renderer.get_last_stats();
    assert!(stats1.get_probe_reproj_hits() > 0);
    assert!(stats1.get_rays_traced() < stats0.get_rays_traced());
}

#[test]
fn engine3d_ue5_clustered_lighting_vsm_and_niagara_3d_work() {
    let mut world: World3D = World3D::create_open_world_city();
    let cam: Camera3D = world.get_camera();
    let mut grid: LightClusterGrid3D = LightClusterGrid3D::default();
    grid.build_clusters(
        &cam,
        16.0 / 9.0,
        world.get_point_lights().as_slice(),
        world.get_spot_lights().as_slice(),
    );
    assert!(grid.has_active_lights());
    assert!(grid.get_total_assignments() > 0);
    let lit_pos: Vec3 = Vec3::new(0.0, 0.2, 1.0);
    let lit_n: Vec3 = Vec3::new(0.0, 1.0, 0.0);
    let lit_rad: Vec3 = grid.evaluate_irradiance_fast(lit_pos, lit_n, (0.5, 0.6, 17.5));
    let full_rad: Vec3 = grid.evaluate_pixel(
        lit_pos,
        lit_n,
        Vec3::new(0.0, 0.4, 0.9).normalize(),
        (Vec3::splat(0.8), Vec3::splat(0.04), 0.16, 0.8),
        (0.5, 0.6, 17.5),
    );
    assert!(lit_rad.get_x() + lit_rad.get_y() + lit_rad.get_z() > 0.0);
    assert!(full_rad.get_x() + full_rad.get_y() + full_rad.get_z() > 0.0);
    let mut vsm: VirtualShadowMap = VirtualShadowMap::default();
    vsm.update_from_world(&world);
    let rebuilds_after_first: u64 = vsm.get_static_rebuilds();
    assert!(rebuilds_after_first >= 1);
    vsm.update_from_world(&world);
    assert!(vsm.get_static_cache_hits() >= 1);
    assert_eq!(vsm.get_static_rebuilds(), rebuilds_after_first);
    let sun_dir: Vec3 = world.get_sun().get_direction();
    let vis_val: f32 = vsm.sample_visibility(Vec3::new(0.0, 0.1, 6.0), lit_n, sun_dir);
    assert!((0.20..=1.0).contains(&vis_val));
    let mut niagara: NiagaraSystem3D = NiagaraSystem3D::with_capacity(64);
    let mut cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
    cfg.set_origin(Vec3::new(0.0, 2.0, 6.0));
    cfg.set_base_velocity(Vec3::new(0.0, -4.0, 0.0));
    niagara.emit_burst(16, &cfg);
    assert_eq!(niagara.get_active_count(), 16);
    let still_alive: usize = niagara.update(0.1, 0.0);
    assert!(still_alive > 0);
    let vp: Mat4 = cam.view_projection(16.0 / 9.0);
    let mut depth_clear: Vec<f32> = vec![0.0; 160 * 90];
    let mut rgba: Vec<u8> = vec![0; 160 * 90 * 4];
    let drawn_clear: usize =
        niagara.composite_depth_tested(&vp, 75.0, (160, 90), &depth_clear, &mut rgba);
    assert!(drawn_clear > 0);
    depth_clear.fill(10.0);
    let drawn_occluded: usize =
        niagara.composite_depth_tested(&vp, 75.0, (160, 90), &depth_clear, &mut rgba);
    assert_eq!(drawn_occluded, 0);
    let _: usize = world.emit_particles_3d(&cfg, 8);
    assert!(world.get_niagara().get_active_count() >= 8);
}

#[test]
fn engine3d_ue5_tsr_governor_rdg_gpu_shaders_chaos_and_skinning_work() {
    let mut world: World3D = World3D::create_dense_open_world_city(2);
    assert!(world.get_objects().len() > 80);
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    cfg.set_resolution_scale(0.65);
    cfg.set_upscaler(UpscalerMode::Tsr);
    let tsr_f0: ImageBuffer = renderer.render_world_tsr(&mut world, 640, 360, &cfg);
    assert_eq!(tsr_f0.get_width(), 640);
    assert_eq!(tsr_f0.get_height(), 360);
    assert_eq!(tsr_f0.get_pixels().len(), 640 * 360 * 4);
    assert!(
        tsr_f0
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .all(|px: &[u8; 4]| px[3] == 255)
    );
    let stats_dense: RenderStats3D = renderer.get_last_stats();
    assert!(stats_dense.get_hiz_culled_objects() > 0);
    let mut gov_cfg: RenderQualityConfig =
        RenderQualityConfig::for_target_hz(QualityPreset::High, 120.0);
    gov_cfg.set_resolution_scale(1.0);
    let orig_lod: f32 = gov_cfg.get_lod_bias();
    let mut last_tele: FramePacingTelemetry3D = FramePacingTelemetry3D::default();
    for _ in 0..12 {
        last_tele = renderer.apply_frame_pacing_feedback(15.0, &mut gov_cfg);
    }
    assert!((gov_cfg.get_resolution_scale() - 1.0).abs() < 1.0e-5);
    assert!((gov_cfg.get_lod_bias() - orig_lod).abs() < 1.0e-5);
    assert_eq!(last_tele.get_effective_rt_stride_bias(), 0);
    assert!(last_tele.get_budget_utilization() > 1.0);
    let schedule: RenderGraphSchedule3D = renderer.compile_frame_graph(1280, 720, &cfg);
    assert!(!schedule.get_ordered_passes().is_empty());
    assert!(schedule.get_aliased_peak_bytes() <= schedule.get_unaliased_bytes());
    let mut rdg_dead: RenderGraph3D = RenderGraph3D::default();
    let res_a: usize = rdg_dead.declare_resource("gbuffer_a", 1_048_576, false);
    let res_dead: usize = rdg_dead.declare_resource("unused_tmp", 2_097_152, false);
    let res_out: usize = rdg_dead.declare_resource("swapchain", 1_048_576, true);
    let _: usize = rdg_dead.add_pass(
        RenderPassKind3D::LumenGlobalIllumination,
        "dead_pass",
        &[],
        &[res_dead],
    );
    let _: usize = rdg_dead.add_pass(
        RenderPassKind3D::DeferredGBufferPbr,
        "main_a",
        &[],
        &[res_a],
    );
    let _: usize = rdg_dead.add_pass(
        RenderPassKind3D::HudCompositePresent,
        "present",
        &[res_a],
        &[res_out],
    );
    let dead_sched: RenderGraphSchedule3D = rdg_dead.compile();
    assert_eq!(dead_sched.get_culled_pass_count(), 1);
    for lang in [
        GpuShaderLanguage3D::Wgsl,
        GpuShaderLanguage3D::Msl,
        GpuShaderLanguage3D::GlslEs3,
        GpuShaderLanguage3D::Hlsl,
    ] {
        assert!(!lang.primary_pbr_shader_source().is_empty());
    }
    let packet: GpuFramePacket3D =
        GpuFramePacket3D::build_from_world(&world, 640, 360, &cfg, Mat4::identity());
    assert!(!packet.get_batches().is_empty());
    assert!(packet.get_batches().len() < packet.get_instances().len());
    let mut phys: PhysicsWorld3D = PhysicsWorld3D::default();
    let box_idx: usize = phys.add_body(RigidBody3D::dynamic_box(
        Vec3::new(0.0, 0.5, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    for _ in 0..45 {
        let _: usize = phys.step(1.0 / 60.0);
    }
    assert_eq!(phys.awake_body_count(), 0);
    phys.get_mut_bodies()[box_idx].apply_impulse(Vec3::new(0.0, 8.0, 0.0));
    assert_eq!(phys.awake_body_count(), 1);
    let mut rig: SkeletonRig3D = SkeletonRig3D::default();
    let _: usize = rig.add_joint("root", None, Transform3D::default());
    let _: usize = rig.add_joint(
        "tip",
        Some(0),
        Transform3D::new(Vec3::new(0.0, 2.0, 0.0), 0.0, Vec3::splat(1.0)),
    );
    let bind_verts: [Vertex3D; 2] = [
        Vertex3D::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        Vertex3D::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
    ];
    let weights: [SkinWeight3D; 2] = [
        SkinWeight3D::new([0, 1, 0, 0], [1.0, 0.0, 0.0, 0.0]),
        SkinWeight3D::new([0, 1, 0, 0], [0.5, 0.5, 0.0, 0.0]),
    ];
    let world_mats: [Mat4; 2] = [
        Transform3D::new(Vec3::new(0.0, 0.0, 0.0), 0.0, Vec3::splat(1.0)).to_mat4(),
        Transform3D::new(Vec3::new(0.0, 4.0, 0.0), 0.0, Vec3::splat(1.0)).to_mat4(),
    ];
    let mut skinned: Vec<Vertex3D> = Vec::new();
    rig.skin_vertices_into(&bind_verts, &weights, &world_mats, &mut skinned);
    assert_eq!(skinned.len(), 2);
    assert!((skinned[1].get_position().get_y() - 2.0).abs() < 1e-4);
    let bvh_hit: Option<RayHit3D> = world.raycast_solid_meshes(
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        40.0,
        world.vehicle_index(),
    );
    assert!(bvh_hit.is_some());
}

#[test]
fn game_engine3d_round2_parallel_geom_swar_tsr_determinism_and_auto_exposure() {
    let mut world_a: World3D = World3D::create_dense_open_world_city(3);
    let mut world_b: World3D = world_a.clone();
    let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    cfg.set_anti_aliasing(AntiAliasingMode::Tsr);
    cfg.set_resolution_scale(0.67);
    let mut ren_a: Renderer3D = Renderer3D::default();
    let mut ren_b: Renderer3D = Renderer3D::default();
    let img_a0: ImageBuffer = ren_a.render_world_tsr(&mut world_a, 640, 360, &cfg);
    let img_b0: ImageBuffer = ren_b.render_world_tsr(&mut world_b, 640, 360, &cfg);
    assert_eq!(img_a0.get_pixels(), img_b0.get_pixels());
    assert!(ren_a.get_last_stats().get_visible_objects() >= 48);
    let img_a1: ImageBuffer = ren_a.render_world_tsr(&mut world_a, 640, 360, &cfg);
    let img_b1: ImageBuffer = ren_b.render_world_tsr(&mut world_b, 640, 360, &cfg);
    assert_eq!(img_a1.get_pixels(), img_b1.get_pixels());
    let mut exp_world: World3D = World3D::create_open_world_city();
    let exp_cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let mut exp_ren: Renderer3D = Renderer3D::default();
    let _: f32 = exp_world.apply_atmosphere_preset(3);
    for _ in 0..8_usize {
        let _: ImageBuffer = exp_ren.render_world(&mut exp_world, 320, 180, &exp_cfg);
    }
    let night_exp: f32 = exp_ren.get_adapted_exposure();
    assert!(night_exp > 1.01);
    exp_ren.invalidate_taa_history();
    assert!((exp_ren.get_adapted_exposure() - 1.0).abs() < 1e-5);
    let _: f32 = exp_world.apply_atmosphere_preset(2);
    for _ in 0..8_usize {
        let _: ImageBuffer = exp_ren.render_world(&mut exp_world, 320, 180, &exp_cfg);
    }
    let noon_exp: f32 = exp_ren.get_adapted_exposure();
    assert!(noon_exp < night_exp);
}

#[test]
fn game_engine3d_round2_supercar_ai_traffic_and_rainy_night_atmosphere() {
    let car: Mesh3D = Mesh3D::sports_car("test_gt", PbrMaterial::default());
    assert!(car.get_is_closed());
    assert!(car.get_indices().len() >= 100);
    let mut world: World3D = World3D::create_open_world_city();
    assert_eq!(world.traffic_vehicle_count(), 8);
    let ai_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "ai_traffic_0")
        .unwrap();
    let initial_ai_z: f32 = world.get_objects()[ai_idx]
        .get_transform()
        .get_position()
        .get_z();
    let v_idx: usize = world.vehicle_index().unwrap();
    let initial_car_z: f32 = world.get_objects()[v_idx]
        .get_transform()
        .get_position()
        .get_z();
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let actions: ActionMap = ActionMap::default();
    for _ in 0..10_usize {
        world.step_simulation(0.05, &input, &actions);
    }
    let moved_ai_z: f32 = world.get_objects()[ai_idx]
        .get_transform()
        .get_position()
        .get_z();
    let moved_car_z: f32 = world.get_objects()[v_idx]
        .get_transform()
        .get_position()
        .get_z();
    assert!((moved_ai_z - initial_ai_z).abs() > 1.0);
    assert!(moved_car_z < initial_car_z - 5.0);
    let rain_hour: f32 = world.apply_atmosphere_preset(1);
    assert!(rain_hour > 20.0);
    assert_eq!(world.get_atmosphere_preset(), 1);
    assert!(world.get_niagara().get_active_count() > 0);
}

#[test]
fn game_engine3d_stationary_player_car_blocks_ai_traffic_without_clipping() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let ai_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "ai_traffic_0")
        .unwrap();
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_local_bounds: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let parked_tr: Transform3D = Transform3D::new(Vec3::new(-5.6, 0.0, 0.0), 0.0, Vec3::splat(1.1));
    let parked_bounds: AxisAlignedBox3D = parked_tr.transform_bounds(car_local_bounds);
    world.get_mut_objects()[car_idx].set_transform(parked_tr);
    world.get_mut_objects()[car_idx].set_world_bounds(parked_bounds);
    let idle_input: InputState = InputState::new();
    let actions: ActionMap = ActionMap::default();
    let initial_ai_z: f32 = world.get_objects()[ai_idx]
        .get_transform()
        .get_position()
        .get_z();
    for _ in 0..80_usize {
        world.step_simulation(0.05, &idle_input, &actions);
        let player_box: OrientedBox3D = world.get_objects()[car_idx]
            .get_transform()
            .to_oriented_box(car_local_bounds);
        assert!(
            world
                .mesh_oriented_box_collision(player_box, Some(car_idx))
                .is_none(),
            "AI traffic clipped into stationary player car"
        );
    }
    let stopped_ai_z: f32 = world.get_objects()[ai_idx]
        .get_transform()
        .get_position()
        .get_z();
    assert!(
        stopped_ai_z > initial_ai_z + 6.0,
        "AI traffic should advance toward stationary player before braking"
    );
    assert!(
        stopped_ai_z < -3.0,
        "AI traffic should brake before reaching stationary player at z=0 (got z={stopped_ai_z})"
    );
    let clear_tr: Transform3D = Transform3D::new(Vec3::new(0.0, 0.0, 6.0), 0.0, Vec3::splat(1.1));
    let clear_bounds: AxisAlignedBox3D = clear_tr.transform_bounds(car_local_bounds);
    world.get_mut_objects()[car_idx].set_transform(clear_tr);
    world.get_mut_objects()[car_idx].set_world_bounds(clear_bounds);
    for _ in 0..20_usize {
        world.step_simulation(0.05, &idle_input, &actions);
    }
    let resumed_ai_z: f32 = world.get_objects()[ai_idx]
        .get_transform()
        .get_position()
        .get_z();
    assert!(
        resumed_ai_z > stopped_ai_z + 4.0,
        "AI traffic should resume moving once stationary player clears the lane"
    );
}

#[test]
fn game_engine3d_all_buildings_and_props_stay_within_island_bounds() {
    let world: World3D = World3D::create_open_world_city();
    let (min_x, max_x, min_z, max_z): (f32, f32, f32, f32) = world.ground_play_bounds().unwrap();
    assert!((min_x - CITY_GROUND_X_MIN).abs() < 0.5);
    assert!((max_x - CITY_GROUND_X_MAX).abs() < 0.5);
    assert!((min_z - CITY_GROUND_Z_MIN).abs() < 0.5);
    assert!((max_z - CITY_GROUND_Z_MAX).abs() < 0.5);
    let mut found_ocean: bool = false;
    let mut seawall_count: usize = 0;
    for scene_object in world.get_objects().iter() {
        let object_name: &str = scene_object.get_name().as_str();
        let bounds: AxisAlignedBox3D = scene_object.get_world_bounds();
        let bmin: Vec3 = bounds.get_min();
        let bmax: Vec3 = bounds.get_max();
        if scene_object.get_material().get_surface_detail() == SurfaceDetailMode::OceanWater {
            found_ocean = true;
            assert!(
                bmin.get_x() < min_x - 100.0,
                "ocean west boundary must extend past city ground west edge"
            );
            assert!(
                bmax.get_x() > max_x + 100.0,
                "ocean east boundary must extend past city ground east edge"
            );
            assert!(
                bmin.get_z() < min_z - 100.0,
                "ocean north boundary must extend past city ground north edge"
            );
            assert!(
                bmax.get_z() > max_z + 100.0,
                "ocean south boundary must extend past city ground south edge"
            );
            assert!(
                bmax.get_y() < 0.0,
                "ocean plane must sit below road surface"
            );
            continue;
        }
        if object_name.starts_with("coastal_seawall_") {
            seawall_count += 1;
        }
        if object_name.starts_with("tower_")
            || object_name.starts_with("landmark_tower_")
            || object_name.starts_with("rim_tower_")
            || object_name.starts_with("skyline_silhouette_")
        {
            assert!(
                bmax.get_x() <= CITY_EAST_OCEAN_MIN_X,
                "building `{object_name}` must stay west of East Coastal Ocean Bay (max_x={})",
                bmax.get_x()
            );
            for cx in [bmin.get_x(), bmax.get_x()] {
                for cz in [bmin.get_z(), bmax.get_z()] {
                    let (_, road_u): (f32, f32) = World3D::loop_lateral_offset(cx, cz);
                    assert!(
                        road_u.abs() >= CITY_LOOP_ROAD_HALF_WIDTH + 0.5,
                        "building `{object_name}` corner ({cx}, {cz}) encroaches roadway (road_u={road_u})"
                    );
                }
            }
        }
        assert!(
            bmin.get_x() >= min_x - 1.2 && bmax.get_x() <= max_x + 1.2,
            "object `{object_name}` X bounds [{}, {}] exceed ground [{min_x}, {max_x}]",
            bmin.get_x(),
            bmax.get_x()
        );
        assert!(
            bmin.get_z() >= min_z - 1.2 && bmax.get_z() <= max_z + 1.2,
            "object `{object_name}` Z bounds [{}, {}] exceed ground [{min_z}, {max_z}]",
            bmin.get_z(),
            bmax.get_z()
        );
    }
    assert!(
        found_ocean,
        "city island must include surrounding ocean water"
    );
    assert!(
        seawall_count >= 21,
        "closed-loop coastal circuit must have continuous East straight and curved coastal seawalls (got {seawall_count})"
    );
}

#[test]
fn game_engine3d_coastal_ocean_boundary_renders_and_animates() {
    let mut world: World3D = World3D::create_open_world_city();
    let bay_camera: Camera3D =
        Camera3D::from_lens(Vec3::new(64.0, 26.0, -300.0), -1.570_796_4, -0.22, 28.0);
    world.set_camera(bay_camera);
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let frame_a: Vec<u8> = renderer
        .render_world_rgba(&mut world, 320, 180, &quality)
        .to_vec();
    let (rw, rh): (u32, u32) = (
        renderer.get_last_stats().get_render_width(),
        renderer.get_last_stats().get_render_height(),
    );
    let mut teal_pixels: usize = 0;
    let mut min_luma: u32 = 255;
    let mut max_luma: u32 = 0;
    let row_start: usize = (rh as usize) * 58 / 100;
    let row_end: usize = (rh as usize) * 90 / 100;
    let col_start: usize = (rw as usize) * 20 / 100;
    let col_end: usize = (rw as usize) * 80 / 100;
    for py in row_start..row_end {
        for px in col_start..col_end {
            let idx: usize = (py * (rw as usize) + px) * 4;
            let red: u32 = frame_a[idx] as u32;
            let green: u32 = frame_a[idx + 1] as u32;
            let blue: u32 = frame_a[idx + 2] as u32;
            let luma: u32 = (red * 77 + green * 150 + blue * 29) >> 8;
            if luma < min_luma {
                min_luma = luma;
            }
            if luma > max_luma {
                max_luma = luma;
            }
            if blue + green > red * 2 + 12 {
                teal_pixels += 1;
            }
        }
    }
    let sample_count: usize = (row_end - row_start) * (col_end - col_start);
    assert!(
        teal_pixels * 3 > sample_count,
        "north bay vista must show emerald-teal liquid ocean water (teal={teal_pixels}/{sample_count})"
    );
    assert!(
        max_luma > min_luma + 18,
        "ocean waves must exhibit visible crest/trough and specular luminance contrast (range {min_luma}..{max_luma})"
    );
    let idle_input: InputState = InputState::new();
    let actions: ActionMap = ActionMap::default();
    for _ in 0..8_usize {
        world.step_simulation(0.08, &idle_input, &actions);
    }
    world.set_camera(bay_camera);
    let frame_b: Vec<u8> = renderer
        .render_world_rgba(&mut world, 320, 180, &quality)
        .to_vec();
    let mut wave_delta_sum: u64 = 0;
    for py in row_start..row_end {
        for px in col_start..col_end {
            let idx: usize = (py * (rw as usize) + px) * 4;
            wave_delta_sum += (frame_a[idx] as i32 - frame_b[idx] as i32).unsigned_abs() as u64;
            wave_delta_sum +=
                (frame_a[idx + 1] as i32 - frame_b[idx + 1] as i32).unsigned_abs() as u64;
            wave_delta_sum +=
                (frame_a[idx + 2] as i32 - frame_b[idx + 2] as i32).unsigned_abs() as u64;
        }
    }
    let mean_wave_delta: f64 = (wave_delta_sum as f64) / ((sample_count * 3) as f64);
    assert!(
        mean_wave_delta > 0.4,
        "ocean waves must animate over simulation time (mean delta {mean_wave_delta})"
    );
}

#[test]
fn game_engine3d_stationary_scene_zero_flicker_in_cinematic_mode() {
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let mut settled_frames: Vec<Vec<u8>> = Vec::with_capacity(3);
    for frame_num in 0..8_usize {
        let pixels: Vec<u8> = renderer
            .render_world_rgba(&mut world, 320, 180, &quality)
            .to_vec();
        if frame_num >= 5 {
            settled_frames.push(pixels);
        }
    }
    let pairs: [(usize, usize); 3] = [(0, 1), (1, 2), (0, 2)];
    for (first_idx, second_idx) in pairs.into_iter() {
        let first_frame: &[u8] = settled_frames[first_idx].as_slice();
        let second_frame: &[u8] = settled_frames[second_idx].as_slice();
        assert_eq!(first_frame.len(), second_frame.len());
        let pixel_count: usize = first_frame.len() / 4;
        let mut total_channel_diff: u64 = 0;
        let mut flickering_pixels: usize = 0;
        for pixel_idx in 0..pixel_count {
            let base: usize = pixel_idx * 4;
            let dr: u32 = (first_frame[base] as i32 - second_frame[base] as i32).unsigned_abs();
            let dg: u32 =
                (first_frame[base + 1] as i32 - second_frame[base + 1] as i32).unsigned_abs();
            let db: u32 =
                (first_frame[base + 2] as i32 - second_frame[base + 2] as i32).unsigned_abs();
            total_channel_diff += (dr + dg + db) as u64;
            let max_diff: u32 = dr.max(dg).max(db);
            if max_diff > 6 {
                flickering_pixels += 1;
            }
        }
        let mean_diff: f64 = (total_channel_diff as f64) / ((pixel_count * 3) as f64);
        let flicker_ratio: f64 = (flickering_pixels as f64) / (pixel_count as f64);
        assert!(
            mean_diff < 1.2,
            "stationary cinematic frames ({first_idx} vs {second_idx}) flickered with mean RGB diff {mean_diff:.3}"
        );
        assert!(
            flicker_ratio < 0.01,
            "stationary cinematic frames ({first_idx} vs {second_idx}) had {flickering_pixels}/{pixel_count} flickering pixels ({flicker_ratio:.4})"
        );
    }
}

#[test]
fn game_engine3d_steady_state_interpolated_pool_pre_reserves_without_reallocation() {
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    pool.preallocate(800, 450);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let mut snapshots: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(init_snap);
    world.step_simulation(1.0 / 60.0, &input, &actions);
    world.ensure_bvh();
    snapshots.commit(World3DSnapshot::capture(
        &world,
        1,
        false,
        Vec::new(),
        Vec::new(),
    ));
    if let Some(warm_lease) = renderer.render_world_interpolated_into_pool(
        &mut world,
        &snapshots,
        0.5,
        (800, 450),
        &quality,
        (&pool, 1),
    ) {
        warm_lease.submit_in_flight();
        let _: usize = pool.retire_fence(1);
    }
    let cap_shaded: usize = renderer.shaded_tris.capacity();
    let cap_raster: usize = renderer.raster_tris_scratch.capacity();
    let cap_tile_idx: usize = renderer.tile_tri_indices_scratch.capacity();
    let cap_saved_objs: usize = renderer.saved_objs_scratch.capacity();
    let cap_hiz_flags: usize = renderer.hiz_occluder_flags_scratch.capacity();
    assert!(cap_shaded >= 8_192);
    assert!(cap_raster >= 8_192);
    assert!(cap_tile_idx >= cap_shaded * 8);
    assert!(cap_saved_objs >= world.get_objects().len());
    assert!(cap_hiz_flags >= world.get_objects().len());
    assert_eq!(renderer.geom_chunks_scratch.len(), GEOM_PARALLEL_CHUNKS);
    let mut fence_val: u64 = 2;
    for tick_idx in 2..=12_u64 {
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        snapshots.capture_into(|dst: &mut World3DSnapshot| {
            dst.capture_into(&world, tick_idx, false, &[], &[]);
        });
        for sub_step in 0..4_u32 {
            fence_val += 1;
            let blend_alpha: f32 = (sub_step as f32) * 0.25;
            if let Some(frame_lease) = renderer.render_world_interpolated_into_pool(
                &mut world,
                &snapshots,
                blend_alpha,
                (800, 450),
                &quality,
                (&pool, fence_val),
            ) {
                frame_lease.submit_in_flight();
                let _: usize = pool.retire_fence(fence_val);
            }
        }
    }
    assert_eq!(renderer.shaded_tris.capacity(), cap_shaded);
    assert_eq!(renderer.raster_tris_scratch.capacity(), cap_raster);
    assert_eq!(renderer.tile_tri_indices_scratch.capacity(), cap_tile_idx);
    assert_eq!(renderer.saved_objs_scratch.capacity(), cap_saved_objs);
    assert_eq!(
        renderer.hiz_occluder_flags_scratch.capacity(),
        cap_hiz_flags
    );
    assert_eq!(pool.stats().get_backing_allocations(), 3);
}

#[test]
fn game_engine3d_all_city_buildings_and_props_block_top_speed_car_without_penetration() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_local_bounds: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let mut tower_count: usize = 0;
    let mut skyline_count: usize = 0;
    let mut palm_count: usize = 0;
    let mut pillar_count: usize = 0;
    let mut lamp_count: usize = 0;
    for (idx, obj) in world.get_objects().iter().enumerate() {
        let name: &str = obj.get_name().as_str();
        if name.starts_with("tower_") {
            tower_count += 1;
            assert!(obj.get_solid_collider());
        } else if name.starts_with("skyline_silhouette_") {
            skyline_count += 1;
            assert!(obj.get_solid_collider());
        } else if name.starts_with("palm_") {
            palm_count += 1;
            assert!(obj.get_solid_collider());
        } else if name.starts_with("arch_pillar_") {
            pillar_count += 1;
            assert!(obj.get_solid_collider());
        } else if name.starts_with("lamp_pole_") {
            lamp_count += 1;
            assert!(obj.get_is_dynamic());
        } else if name == "player_gt_car" || name.starts_with("ai_traffic_") {
            let v_bounds: AxisAlignedBox3D = world.get_mesh_library()[obj.get_mesh_id()]
                .get_levels()
                .first()
                .unwrap()
                .get_bounds();
            let v_obb: OrientedBox3D = obj.get_transform().to_oriented_box(v_bounds);
            assert!(
                world
                    .mesh_oriented_box_collision(v_obb, Some(idx))
                    .is_none()
            );
        }
    }
    assert_eq!(tower_count, 18);
    assert_eq!(skyline_count, 6);
    assert_eq!(palm_count, 12);
    assert_eq!(pillar_count, 6);
    assert_eq!(lamp_count, 8);
    let tower_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "tower_3")
        .unwrap();
    let tower_center: Vec3 = world.get_objects()[tower_idx]
        .get_world_bounds()
        .get_min()
        .add(world.get_objects()[tower_idx].get_world_bounds().get_max())
        .scale(0.5);
    let inside_tower_obb: OrientedBox3D = Transform3D::new(
        Vec3::new(tower_center.get_x(), 0.0, tower_center.get_z()),
        0.0,
        Vec3::splat(1.1),
    )
    .to_oriented_box(car_local_bounds);
    let inside_hit: MeshCollisionHit3D = world
        .mesh_oriented_box_collision(inside_tower_obb, Some(car_idx))
        .unwrap();
    assert!(inside_hit.get_penetration() > 1.0);
    let target_names: [&str; 6] = [
        "tower_3",
        "skyline_silhouette_4",
        "palm_1_0",
        "arch_pillar_0_0",
        "eco_bus_shelter_0",
        "coastal_seawall_2",
    ];
    let actions: ActionMap = ActionMap::default();
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let approach_angles: [f32; 3] = [0.0, 0.45, -0.45];
    for target_name in target_names.iter() {
        let target_idx: usize = world
            .get_objects()
            .iter()
            .position(|obj: &SceneObject3D| obj.get_name().as_str() == *target_name)
            .unwrap_or_else(|| panic!("missing static collider target `{target_name}`"));
        let target_bounds: AxisAlignedBox3D = world.get_objects()[target_idx].get_world_bounds();
        let target_x: f32 =
            (target_bounds.get_min().get_x() + target_bounds.get_max().get_x()) * 0.5;
        let target_z: f32 =
            (target_bounds.get_min().get_z() + target_bounds.get_max().get_z()) * 0.5;
        let approach_x: f32 = (target_bounds.get_max().get_x() + 4.8).min(42.0);
        let approach_z: f32 = target_z;
        for &angle_offset in approach_angles.iter() {
            let dir_x: f32 = target_x - approach_x;
            let dir_z: f32 = target_z - approach_z;
            let base_yaw: f32 = (-dir_x).atan2(-dir_z);
            let spawn_tr: Transform3D = Transform3D::new(
                Vec3::new(approach_x, 0.0, approach_z),
                base_yaw + angle_offset,
                Vec3::splat(1.1),
            );
            if world
                .mesh_oriented_box_collision(
                    spawn_tr.to_oriented_box(car_local_bounds),
                    Some(car_idx),
                )
                .is_some()
            {
                continue;
            }
            let _: bool = world.teleport_object(car_idx, spawn_tr);
            for _ in 0..16_usize {
                world.step_simulation(0.08, &forward_input, &actions);
                let live_obb: OrientedBox3D = world.get_objects()[car_idx]
                    .get_transform()
                    .to_oriented_box(car_local_bounds);
                if let Some(pen_hit) = world.mesh_oriented_box_collision(live_obb, Some(car_idx)) {
                    let hit_name: &str = world.get_objects()[pen_hit.get_object_index()]
                        .get_name()
                        .as_str();
                    panic!(
                        "player car penetrated `{hit_name}` (target `{target_name}`, angle {angle_offset}, pen={})",
                        pen_hit.get_penetration()
                    );
                }
            }
            if angle_offset.abs() < 0.01 && *target_name != "coastal_seawall_2" {
                let end_x: f32 = world.get_objects()[car_idx]
                    .get_transform()
                    .get_position()
                    .get_x();
                let stop_x: f32 = if target_name.starts_with("palm_") {
                    world.get_objects()[target_idx]
                        .get_transform()
                        .get_position()
                        .get_x()
                } else {
                    target_bounds.get_max().get_x()
                };
                assert!(
                    end_x > stop_x,
                    "car tunneled past `{target_name}` (end_x={end_x}, stop_x={stop_x})"
                );
            }
        }
    }
}

#[test]
fn game_engine3d_gpu_scene_pass_into_reuses_capacity_with_zero_allocs() {
    let mut world: World3D = World3D::create_open_world_city();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(1);
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let snapshots: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(init_snap);
    let ref_pass: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &snapshots,
        0.5,
        (1280, 720),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
    );
    let mut recycled: Box<GpuWorld3dScenePass> = take_recycled_world3d_scene_pass();
    world.build_gpu_scene_pass_into(
        &snapshots,
        0.5,
        (1280, 720),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
        &mut recycled,
    );
    assert_eq!(
        recycled.get_instances().len(),
        ref_pass.get_instances().len()
    );
    assert_eq!(
        recycled.get_draw_batches().len(),
        ref_pass.get_draw_batches().len()
    );
    let inst_cap: usize = recycled.get_instances().capacity();
    let batch_cap: usize = recycled.get_draw_batches().capacity();
    for _ in 0..16_usize {
        world.build_gpu_scene_pass_into(
            &snapshots,
            0.5,
            (1280, 720),
            &quality,
            (&mesh_buf, mesh_ranges.as_slice()),
            &mut recycled,
        );
    }
    assert_eq!(recycled.get_instances().capacity(), inst_cap);
    assert_eq!(recycled.get_draw_batches().capacity(), batch_cap);
}

#[test]
fn platform_direct_gpu_scene_pass_capability_and_frame_budget_stabilizer() {
    assert!(PlatformKind::MacOs.supports_direct_gpu_scene_pass(GraphicsBackend::Metal));
    assert!(PlatformKind::Ios.supports_direct_gpu_scene_pass(GraphicsBackend::Metal));
    assert!(PlatformKind::IpadOs.supports_direct_gpu_scene_pass(GraphicsBackend::Metal));
    assert!(PlatformKind::Web.supports_direct_gpu_scene_pass(GraphicsBackend::WebGl2));
    assert!(PlatformKind::Web.supports_direct_gpu_scene_pass(GraphicsBackend::WebGpu));
    assert!(PlatformKind::Android.supports_direct_gpu_scene_pass(GraphicsBackend::OpenGlEs));
    assert!(PlatformKind::Android.supports_direct_gpu_scene_pass(GraphicsBackend::Vulkan));
    assert!(PlatformKind::Linux.supports_direct_gpu_scene_pass(GraphicsBackend::OpenGlEs));
    assert!(PlatformKind::Windows.supports_direct_gpu_scene_pass(GraphicsBackend::Direct3D11));
    assert!(PlatformKind::Windows.supports_direct_gpu_scene_pass(GraphicsBackend::Direct3D12));
    assert!(!PlatformKind::MacOs.supports_direct_gpu_scene_pass(GraphicsBackend::SoftwareCpu));
    assert!(!PlatformKind::Headless.supports_direct_gpu_scene_pass(GraphicsBackend::Metal));
    assert!(!PlatformKind::Terminal.supports_direct_gpu_scene_pass(GraphicsBackend::OpenGlEs));
    let mut stab: FrameBudgetStabilizer = FrameBudgetStabilizer::default();
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-5);
    let _: f32 = stab.record_frame(14.0, 12.0, 120.0);
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-5);
    for _ in 0..32_usize {
        let _: f32 = stab.record_frame(13.5, 11.0, 120.0);
    }
    let stable_scale: f32 = stab.get_workload_scale();
    assert!((stable_scale - 1.0).abs() < 1.0e-5);
    for _ in 0..1_200_usize {
        let _: f32 = stab.record_frame(4.0, 2.5, 120.0);
    }
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-4);
}

#[test]
fn frame_budget_stabilizer_keeps_full_resolution_on_vsync_paced_direct_gpu_frames() {
    let mut stab: FrameBudgetStabilizer = FrameBudgetStabilizer::default();
    for wall_ms in [5.56_f32, 8.33_f32, 16.67_f32] {
        for _ in 0..64_usize {
            let scale: f32 = stab.record_frame(wall_ms, 2.5, 180.0);
            assert!(
                (scale - 1.0).abs() < 1.0e-5,
                "healthy direct GPU work ({wall_ms}ms wall, 2.5ms work @ 180Hz) must stay at 1.0x, got {scale}"
            );
        }
    }
    for _ in 0..40_usize {
        let _: f32 = stab.record_frame(8.33, 5.4, 180.0);
    }
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-5);
    for _ in 0..1_200_usize {
        let _: f32 = stab.record_frame(8.33, 2.5, 180.0);
    }
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-4);
}

#[test]
fn frame_budget_stabilizer_ignores_brief_hitches_enforces_crisp_floor_and_recovers_rapidly() {
    let mut stab: FrameBudgetStabilizer = FrameBudgetStabilizer::default();
    assert!((stab.get_min_scale() - 1.0).abs() < 1.0e-5);
    let sw_stab: FrameBudgetStabilizer =
        FrameBudgetStabilizer::with_min_scale(FRAME_BUDGET_MIN_SCALE_SOFTWARE);
    assert!((sw_stab.get_min_scale() - 1.0).abs() < 1.0e-5);
    for _ in 0..5_usize {
        let scale: f32 = stab.record_frame(16.67, 14.0, 120.0);
        assert!(
            (scale - 1.0).abs() < 1.0e-5,
            "brief 5-frame spike must not degrade quality, got {scale}"
        );
    }
    for _ in 0..80_usize {
        let scale: f32 = stab.record_frame(20.0, 18.0, 120.0);
        assert!(
            (scale - 1.0).abs() < 1.0e-5,
            "sustained load must keep full 1.0x native scale, got {scale}"
        );
    }
    assert!((stab.get_workload_scale() - 1.0).abs() < 1.0e-5);
    for _ in 0..300_usize {
        let _: f32 = stab.record_frame(8.33, 2.5, 120.0);
    }
    assert!(
        (stab.get_workload_scale() - 1.0).abs() < 1.0e-4,
        "stabilizer must snap back to 1.0 within 300 healthy frames, got {}",
        stab.get_workload_scale()
    );
}

#[test]
fn external_surface_shaders_include_fxaa_edge_aa_guard_across_all_gpu_backends() {
    assert!(WGSL_UI_SHADER.contains("kind == 7u && ext_dims.x >= 64.0"));
    assert!(WGSL_UI_SHADER.contains("0.0312"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("kind == 7u && ext_dims.x >= 64.0"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("0.0312"));
    #[cfg(not(target_arch = "wasm32"))]
    {
        assert!(MSL_UI_SHADER.contains("kind == 7u && ext_dims.x >= 64.0f"));
        assert!(MSL_UI_SHADER.contains("0.0312f"));
        assert!(HLSL_UI_SHADER.contains("kind == 7u && ext_dims.x >= 64.0"));
        assert!(HLSL_UI_SHADER.contains("0.0312"));
    }
}

#[test]
fn runner_measures_game_work_without_telemetry_and_fluid_renders_both_gpu_and_software() {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720)
        .set_render(RenderConfig::hardware_direct());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(120.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let mut app: App = App::with_platform(cfg, backend).unwrap();
    app.set_telemetry_enabled(false);
    let fluid_scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let host: GameEngineHost = GameEngineHost::new(fluid_scene, 1.0 / 60.0);
    app.attach_game_host(host.clone());
    let mount_host: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        let mut vp_style: Style = Style::default();
        let _: &mut LayoutStyle = vp_style
            .get_mut_layout()
            .set_width(Length::Number(1280.0))
            .set_height(Length::Number(720.0));
        mount_host.mount_viewport(vp_style)
    });
    for _ in 0..4_usize {
        let stats: FrameStats = app.step_frame().unwrap();
        assert!(stats.get_frame_index() > 0);
    }
    assert!((app.scene_workload_scale() - 1.0).abs() < 1.0e-4);
    let mut sw_scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(1280.0, 720.0), 2.0);
    let bounds: Rect = Rect::new(0.0, 0.0, 1280.0, 720.0);
    let mut ctx: GameRenderContext<'_> = GameRenderContext::new(bounds, &mut dl);
    sw_scene.render(0.5, &mut ctx);
    assert!(!dl.get_commands().is_empty());
}

#[test]
fn water_sailboat_camera_remains_smooth_across_60hz_and_180hz_with_active_waves_and_motion() {
    for subframes_per_tick in [1_usize, 3_usize] {
        let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
        let mut init_snap: FluidSimSnapshot = FluidSimSnapshot::default();
        solver.capture_snapshot_into(&mut init_snap);
        let mut snapshots: DoubleBufferedSnapshot<FluidSimSnapshot> =
            DoubleBufferedSnapshot::new(init_snap);
        let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
        let mut pass: GpuOceanScenePass = GpuOceanScenePass::default();
        let fixed_dt: f32 = 1.0 / 60.0;
        let mut prev_horizon: Option<f32> = None;
        let mut prev_d_horizon: Option<f32> = None;
        let mut prev_roll: Option<f32> = None;
        let mut prev_d_roll: Option<f32> = None;
        let mut prev_boat_x: Option<f32> = None;
        let mut prev_d_boat_x: Option<f32> = None;
        let mut max_d_horizon: f32 = 0.0;
        let mut max_dd_horizon: f32 = 0.0;
        let mut max_dd_roll: f32 = 0.0;
        let mut max_dd_boat_x: f32 = 0.0;
        for tick in 0..90_usize {
            if tick == 10 {
                solver.apply_shake_impulse(14.0, -7.0);
                solver.apply_stir_impulse(0.55, 0.72, 1.3, -0.5);
            }
            let t_sec: f32 = (tick as f32) * fixed_dt;
            let noise_sign: f32 = if (tick & 1) == 0 { 1.0 } else { -1.0 };
            let roll_target: f32 = if tick < 30 {
                0.0
            } else {
                0.22 * ((t_sec - 0.5) * 1.4).sin()
            };
            let gx: f32 = STANDARD_GRAVITY_MPS2 * roll_target.sin() + noise_sign * 0.03;
            let gy: f32 = STANDARD_GRAVITY_MPS2 * roll_target.cos() - noise_sign * 0.02;
            let sample: DeviceMotionSample = DeviceMotionSample::from_gravity(gx, gy, 0.0);
            solver.apply_device_motion(sample, fixed_dt);
            solver.step(fixed_dt);
            snapshots.capture_into(|dst: &mut FluidSimSnapshot| {
                solver.capture_snapshot_into(dst);
            });
            for sub in 0..subframes_per_tick {
                let alpha: f32 = ((sub + 1) as f32) / (subframes_per_tick as f32);
                let snap: &FluidSimSnapshot = snapshots.sample_cached(alpha);
                renderer.build_gpu_ocean_pass_into(snap, 1280, 720, &mut pass);
                let hv: f32 = pass.get_horizon_v();
                let roll_rad: f32 = pass.get_roll_sin().atan2(pass.get_roll_cos());
                let bx: f32 = pass.get_boat_uv()[0];
                assert!(hv.is_finite() && roll_rad.is_finite() && bx.is_finite());
                if let Some(ph) = prev_horizon {
                    let dh: f32 = hv - ph;
                    max_d_horizon = max_d_horizon.max(dh.abs());
                    if let Some(pdh) = prev_d_horizon {
                        max_dd_horizon = max_dd_horizon.max((dh - pdh).abs());
                    }
                    prev_d_horizon = Some(dh);
                }
                if let Some(pr) = prev_roll {
                    let dr: f32 = roll_rad - pr;
                    if let Some(pdr) = prev_d_roll {
                        max_dd_roll = max_dd_roll.max((dr - pdr).abs());
                    }
                    prev_d_roll = Some(dr);
                }
                if let Some(pb) = prev_boat_x {
                    let db: f32 = bx - pb;
                    if let Some(pdb) = prev_d_boat_x {
                        max_dd_boat_x = max_dd_boat_x.max((db - pdb).abs());
                    }
                    prev_d_boat_x = Some(db);
                }
                prev_horizon = Some(hv);
                prev_roll = Some(roll_rad);
                prev_boat_x = Some(bx);
            }
        }
        assert!(
            max_d_horizon < 0.002,
            "subframes={subframes_per_tick}: horizon step too large ({max_d_horizon})"
        );
        assert!(
            max_dd_horizon < 0.001,
            "subframes={subframes_per_tick}: horizon jitter too large ({max_dd_horizon})"
        );
        assert!(
            max_dd_roll < 0.015,
            "subframes={subframes_per_tick}: roll camera jitter too large ({max_dd_roll})"
        );
        assert!(
            max_dd_boat_x < 0.015,
            "subframes={subframes_per_tick}: boat X jitter too large ({max_dd_boat_x})"
        );
    }
}

#[test]
fn game3d_world_space_sky_sun_stays_fixed_across_car_headings() {
    let sun_dir: Vec3 = Vec3::new(0.0, 0.24, -0.9708).normalize();
    let base_yaw: f32 = (-0.9708_f32).atan2(0.0);
    let pitch_rad: f32 = 0.08;
    let aspects: [f32; 3] = [16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0];
    for aspect in aspects {
        let cam_front: Camera3D = Camera3D {
            position: Vec3::new(0.0, 2.6, 12.0),
            yaw: base_yaw,
            pitch: pitch_rad,
            fov_deg: 64.0,
            near: 0.25,
            far: 480.0,
        };
        let vp_front: Mat4 = cam_front.view_projection(aspect);
        let (u_front, v_front): (f32, f32) = vp_front
            .project_direction_uv(sun_dir)
            .expect("sun must project when facing sun");
        assert!(
            (u_front - 0.5).abs() < 0.02,
            "expected centered sun u, got {u_front}"
        );
        assert!(
            v_front > 0.05 && v_front < 0.50,
            "expected sun above horizon, got {v_front}"
        );
        let ray_front: Vec3 = vp_front.unproject_sky_ray(u_front, v_front);
        assert!(
            ray_front.dot(sun_dir) > 0.9999,
            "unprojected ray must match sun_dir, dot={}",
            ray_front.dot(sun_dir)
        );
        let cam_turn_right: Camera3D = Camera3D {
            yaw: base_yaw + 0.26,
            ..cam_front
        };
        let vp_right: Mat4 = cam_turn_right.view_projection(aspect);
        let (u_right, v_right): (f32, f32) = vp_right
            .project_direction_uv(sun_dir)
            .expect("sun must stay visible on slight right turn");
        assert!(
            u_right < u_front - 0.05,
            "turning car right must move fixed world sun left in viewport: front={u_front} right={u_right}"
        );
        let ray_right: Vec3 = vp_right.unproject_sky_ray(u_right, v_right);
        assert!(ray_right.dot(sun_dir) > 0.9999);
        let cam_turn_left: Camera3D = Camera3D {
            yaw: base_yaw - 0.26,
            ..cam_front
        };
        let vp_left: Mat4 = cam_turn_left.view_projection(aspect);
        let (u_left, v_left): (f32, f32) = vp_left
            .project_direction_uv(sun_dir)
            .expect("sun must stay visible on slight left turn");
        assert!(
            u_left > u_front + 0.05,
            "turning car left must move fixed world sun right in viewport: front={u_front} left={u_left}"
        );
        let ray_left: Vec3 = vp_left.unproject_sky_ray(u_left, v_left);
        assert!(ray_left.dot(sun_dir) > 0.9999);
        let heading_offsets: [f32; 4] = [0.0, FRAC_PI_2, PI, -FRAC_PI_2];
        for deg_offset in heading_offsets {
            let cam_rot: Camera3D = Camera3D {
                yaw: base_yaw + deg_offset,
                ..cam_front
            };
            let vp_rot: Mat4 = cam_rot.view_projection(aspect);
            for iy in 0..5_usize {
                for ix in 0..5_usize {
                    let uv_x: f32 = ((ix as f32) + 0.5) / 5.0;
                    let uv_y: f32 = ((iy as f32) + 0.5) / 5.0;
                    let ray: Vec3 = vp_rot.unproject_sky_ray(uv_x, uv_y);
                    let (proj_u, proj_v): (f32, f32) = vp_rot
                        .project_direction_uv(ray)
                        .expect("viewport sky ray must lie in front of camera");
                    assert!(
                        (proj_u - uv_x).abs() < 1.0e-4 && (proj_v - uv_y).abs() < 1.0e-4,
                        "sky ray roundtrip mismatch: ({uv_x}, {uv_y}) -> ({proj_u}, {proj_v})"
                    );
                }
            }
        }
        let cam_away: Camera3D = Camera3D {
            yaw: base_yaw + PI,
            ..cam_front
        };
        let vp_away: Mat4 = cam_away.view_projection(aspect);
        assert!(
            vp_away.project_direction_uv(sun_dir).is_none(),
            "sun must disappear behind camera when turned 180 degrees"
        );
        for iy in 0..9_usize {
            for ix in 0..9_usize {
                let uv_x: f32 = ((ix as f32) + 0.5) / 9.0;
                let uv_y: f32 = ((iy as f32) + 0.5) / 9.0;
                let ray_away: Vec3 = vp_away.unproject_sky_ray(uv_x, uv_y);
                assert!(
                    ray_away.dot(sun_dir) < 0.0,
                    "180-deg away viewport ray must not face world sun, dot={}",
                    ray_away.dot(sun_dir)
                );
            }
        }
    }
    let mut world: World3D = World3D::create_open_world_city();
    let world_sun: Vec3 = world.get_sun().get_direction().normalize();
    let sun_yaw: f32 = world_sun.get_z().atan2(world_sun.get_x());
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Medium);
    let mut cam_toward: Camera3D = world.get_camera();
    cam_toward.set_position(Vec3::new(0.0, 24.0, 0.0));
    cam_toward.set_yaw(sun_yaw);
    cam_toward.set_pitch(0.18);
    world.set_camera(cam_toward);
    let img_toward: ImageBuffer = renderer.render_world(&mut world, 240, 140, &quality);
    let mut cam_opposite: Camera3D = cam_toward;
    cam_opposite.set_yaw(sun_yaw + PI);
    world.set_camera(cam_opposite);
    let img_opposite: ImageBuffer = renderer.render_world(&mut world, 240, 140, &quality);
    let pix_toward: &[u8] = img_toward.get_pixels();
    let pix_opposite: &[u8] = img_opposite.get_pixels();
    let mut bright_toward: usize = 0;
    let mut bright_opposite: usize = 0;
    for py in 0..60_usize {
        for px in 60..180_usize {
            let idx: usize = (py * 240 + px) * 4;
            let l_t: u32 = ((pix_toward[idx] as u32) * 77
                + (pix_toward[idx + 1] as u32) * 150
                + (pix_toward[idx + 2] as u32) * 29)
                >> 8;
            let l_o: u32 = ((pix_opposite[idx] as u32) * 77
                + (pix_opposite[idx + 1] as u32) * 150
                + (pix_opposite[idx + 2] as u32) * 29)
                >> 8;
            if l_t >= 235 {
                bright_toward += 1;
            }
            if l_o >= 235 {
                bright_opposite += 1;
            }
        }
    }
    assert!(
        bright_toward > bright_opposite + 25,
        "world sun disk must appear when facing sun ({bright_toward}) and disappear when facing 180 deg away ({bright_opposite})"
    );
}

#[test]
fn water_ocean_sky_is_bright_sunlit_coastal_day_not_dark() {
    let mut scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    for _ in 0..10_usize {
        scene.fixed_update(1.0 / 60.0, &input);
    }
    let lease: PooledFrameLease = scene
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("ocean coastal day frame");
    let rw: usize = lease.get_width() as usize;
    let rh: usize = lease.get_height() as usize;
    let pixels: &[u8] = lease.as_slice();
    let sky_end_y: usize = ((rh as f32) * 0.48) as usize;
    let mut sum_r: f64 = 0.0;
    let mut sum_g: f64 = 0.0;
    let mut sum_b: f64 = 0.0;
    let mut sum_luma: f64 = 0.0;
    let mut dark_pixels: usize = 0;
    let mut sky_count: usize = 0;
    for py in 0..sky_end_y {
        for px in 0..rw {
            let idx: usize = (py * rw + px) * 4;
            let rv: f64 = pixels[idx] as f64;
            let gv: f64 = pixels[idx + 1] as f64;
            let bv: f64 = pixels[idx + 2] as f64;
            let luma: f64 = 0.2126 * rv + 0.7152 * gv + 0.0722 * bv;
            sum_r += rv;
            sum_g += gv;
            sum_b += bv;
            sum_luma += luma;
            if luma < 75.0 {
                dark_pixels += 1;
            }
            sky_count += 1;
        }
    }
    let water_start_y: usize = ((rh as f32) * 0.62) as usize;
    let mut water_g: f64 = 0.0;
    let mut water_b: f64 = 0.0;
    let mut water_cnt: usize = 0;
    for py in water_start_y..rh {
        for px in (rw / 8)..(rw * 7 / 8) {
            let idx: usize = (py * rw + px) * 4;
            water_g += pixels[idx + 1] as f64;
            water_b += pixels[idx + 2] as f64;
            water_cnt += 1;
        }
    }
    lease.release_now();
    let denom: f64 = sky_count.max(1) as f64;
    let mean_r: f64 = sum_r / denom;
    let mean_g: f64 = sum_g / denom;
    let mean_b: f64 = sum_b / denom;
    let mean_luma: f64 = sum_luma / denom;
    let dark_ratio: f64 = (dark_pixels as f64) / denom;
    assert!(
        mean_luma > 135.0,
        "ocean sky must be bright sunlit coastal day (mean_luma={mean_luma:.1}, rgb=({mean_r:.1},{mean_g:.1},{mean_b:.1}))"
    );
    assert!(
        mean_b > mean_r * 1.02,
        "ocean sky must have clear azure/blue hue (mean_r={mean_r:.1}, mean_g={mean_g:.1}, mean_b={mean_b:.1})"
    );
    assert!(
        dark_ratio < 0.01,
        "ocean sky must not have dark gloomy storm clouds (dark_ratio={dark_ratio:.4})"
    );
    let w_denom: f64 = water_cnt.max(1) as f64;
    assert!(
        water_b / w_denom > 95.0 && water_g / w_denom > 75.0,
        "ocean surface must reflect sunlit turquoise-emerald tones"
    );
}

#[test]
fn game3d_and_water_anti_aliasing_suppresses_thin_line_shimmer() {
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Medium);
    let mut cam: Camera3D = world.get_camera();
    cam.set_position(Vec3::new(0.0, 2.2, 24.0));
    cam.set_yaw(-FRAC_PI_2);
    cam.set_pitch(-0.04);
    world.set_camera(cam);
    let frame0: ImageBuffer = renderer.render_world(&mut world, 360, 200, &quality);
    cam.set_position(Vec3::new(0.0, 2.2, 23.65));
    world.set_camera(cam);
    let frame1: ImageBuffer = renderer.render_world(&mut world, 360, 200, &quality);
    let fw: usize = frame0.get_width() as usize;
    let fh: usize = frame0.get_height() as usize;
    let p0: &[u8] = frame0.get_pixels();
    let p1: &[u8] = frame1.get_pixels();
    let mut high_flicker_px: usize = 0;
    let mut total_px: usize = 0;
    let y0: usize = fh / 6;
    let y1: usize = fh.saturating_sub(fh / 12);
    let x0: usize = fw / 32;
    let x1: usize = fw.saturating_sub(fw / 32);
    for py in y0..y1 {
        for px in x0..x1 {
            let idx: usize = (py * fw + px) * 4;
            let l0: i32 =
                (((p0[idx] as u32) * 77 + (p0[idx + 1] as u32) * 150 + (p0[idx + 2] as u32) * 29)
                    >> 8) as i32;
            let l1: i32 =
                (((p1[idx] as u32) * 77 + (p1[idx + 1] as u32) * 150 + (p1[idx + 2] as u32) * 29)
                    >> 8) as i32;
            if (l1 - l0).abs() > 48 {
                high_flicker_px += 1;
            }
            total_px += 1;
        }
    }
    let flicker_ratio: f64 = (high_flicker_px as f64) / (total_px.max(1) as f64);
    assert!(
        flicker_ratio < 0.06,
        "game3d motion shimmer ratio too high: {flicker_ratio:.4}"
    );
    let mut scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    for _ in 0..16_usize {
        scene.fixed_update(1.0 / 60.0, &input);
    }
    let lease0: PooledFrameLease = scene
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("water shimmer frame 0");
    let rw: usize = lease0.get_width() as usize;
    let rh: usize = lease0.get_height() as usize;
    let w0: Vec<u8> = lease0.as_slice().to_vec();
    lease0.release_now();
    scene.fixed_update(1.0 / 60.0, &input);
    let lease1: PooledFrameLease = scene
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("water shimmer frame 1");
    let w1: &[u8] = lease1.as_slice();
    let hy: usize = ((rh as f32) * 0.55) as usize;
    let mut water_diff_sum: f64 = 0.0;
    let mut water_cnt: usize = 0;
    for py in hy..rh {
        for px in 0..rw {
            let idx: usize = (py * rw + px) * 4;
            let l0: f64 = 0.2126 * (w0[idx] as f64)
                + 0.7152 * (w0[idx + 1] as f64)
                + 0.0722 * (w0[idx + 2] as f64);
            let l1: f64 = 0.2126 * (w1[idx] as f64)
                + 0.7152 * (w1[idx + 1] as f64)
                + 0.0722 * (w1[idx + 2] as f64);
            water_diff_sum += (l1 - l0).abs();
            water_cnt += 1;
        }
    }
    lease1.release_now();
    let mean_water_temporal_diff: f64 = water_diff_sum / (water_cnt.max(1) as f64);
    assert!(
        mean_water_temporal_diff < 5.5,
        "water consecutive-frame temporal shimmer too high: {mean_water_temporal_diff:.3}"
    );
}

#[test]
fn hardware_shaders_enforce_world_sky_coastal_day_and_pixel_snap_aa() {
    assert!(MSL_GPU_SCENE_SHADER.contains("u.view_proj[0].x"));
    assert!(MSL_GPU_SCENE_SHADER.contains("euv_box_pulse"));
    assert!(MSL_GPU_SCENE_SHADER.contains("euv_box_band"));
    assert!(MSL_GPU_SCENE_SHADER.contains("dfdx(norm)"));
    assert!(MSL_GPU_SCENE_SHADER.contains("cloud_bright"));
    assert!(!MSL_GPU_SCENE_SHADER.contains("float2(0.55, 0.34)"));
    assert!(WGSL_UI_SHADER.contains("snap_bounds"));
    assert!(WGSL_UI_SHADER.contains("bw_alpha"));
    assert!(MSL_UI_SHADER.contains("snap_bounds"));
    assert!(MSL_UI_SHADER.contains("bw_alpha"));
    assert!(GLSL_ES3_UI_VERTEX_SHADER.contains("snap_bounds"));
    assert!(GLSL_ES3_UI_FRAGMENT_SHADER.contains("bw_alpha"));
    assert!(HLSL_UI_SHADER.contains("snap_bounds"));
    assert!(HLSL_UI_SHADER.contains("bw_alpha"));
}

#[test]
fn game3d_wet_asphalt_pbr_fresnel_and_coastal_bay_parity() {
    assert!(MSL_GPU_SCENE_SHADER.contains("euv_loop_arc_s"));
    assert!(MSL_GPU_SCENE_SHADER.contains("0.02 + 0.98"));
    assert!(MSL_GPU_SCENE_SHADER.contains("1.15, 0.88, 0.72"));
    assert!(MSL_GPU_SCENE_SHADER.contains("curb_pool_guard"));
    assert!(MSL_GPU_SCENE_SHADER.contains("seawall_lip"));
    assert!(MSL_GPU_SCENE_SHADER.contains("0.005, 0.044, 0.118"));
    assert!(MSL_GPU_SCENE_SHADER.contains("0.018, 0.165, 0.205"));
    let mut world: World3D = World3D::create_open_world_city();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(1);
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let snapshots: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(init_snap);
    let pass_t0: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &snapshots,
        0.5,
        (640, 360),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
    );
    world.set_world_time_secs(world.get_world_time_secs() + 4.25);
    let pass_t1: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &snapshots,
        0.5,
        (640, 360),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
    );
    let tod_delta: f32 =
        (pass_t1.get_sky_horizon_tod()[3] - pass_t0.get_sky_horizon_tod()[3]).abs();
    assert!(
        tod_delta > 4.0 && tod_delta < 4.5,
        "gpu scene pass sky_horizon_tod[3] must advance with world_time_secs (delta={tod_delta:.3})"
    );
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut chase_cam: Camera3D = world.get_camera();
    chase_cam.set_position(Vec3::new(1.5, 2.35, 22.0));
    chase_cam.set_yaw(-FRAC_PI_2);
    chase_cam.set_pitch(-0.12);
    world.set_camera(chase_cam);
    let chase_frame: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    let mut steep_cam: Camera3D = world.get_camera();
    steep_cam.set_position(Vec3::new(-3.6, 5.2, 12.0));
    steep_cam.set_yaw(-FRAC_PI_2);
    steep_cam.set_pitch(-1.08);
    world.set_camera(steep_cam);
    let steep_frame: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    let mut bay_cam: Camera3D = world.get_camera();
    bay_cam.set_position(Vec3::new(138.0, 5.5, 0.0));
    bay_cam.set_yaw(0.0);
    bay_cam.set_pitch(-0.22);
    world.set_camera(bay_cam);
    let bay_frame: ImageBuffer = renderer.render_world(&mut world, 480, 270, &quality);
    let measure_road_luma: fn(&ImageBuffer) -> (f64, f64) = |img: &ImageBuffer| -> (f64, f64) {
        let width: usize = img.get_width() as usize;
        let height: usize = img.get_height() as usize;
        let pixels: &[u8] = img.get_pixels();
        let row_start: usize = (height * 65) / 100;
        let row_end: usize = (height * 94) / 100;
        let col_start: usize = (width * 20) / 100;
        let col_end: usize = (width * 80) / 100;
        let mut sum: f64 = 0.0;
        let mut sum_sq: f64 = 0.0;
        let mut count: usize = 0;
        for row_idx in row_start..row_end {
            for col_idx in col_start..col_end {
                let offset: usize = (row_idx * width + col_idx) * 4;
                let luma: f64 = 0.2126 * (pixels[offset] as f64)
                    + 0.7152 * (pixels[offset + 1] as f64)
                    + 0.0722 * (pixels[offset + 2] as f64);
                sum += luma;
                sum_sq += luma * luma;
                count += 1;
            }
        }
        let denom: f64 = count.max(1) as f64;
        let mean: f64 = sum / denom;
        let variance: f64 = (sum_sq / denom - mean * mean).max(0.0);
        (mean, variance.sqrt())
    };
    let (chase_mean, chase_std): (f64, f64) = measure_road_luma(&chase_frame);
    let (steep_mean, steep_std): (f64, f64) = measure_road_luma(&steep_frame);
    assert!(
        chase_std > 6.0 && steep_std > 4.0,
        "wet road must preserve aggregate, lane-paint, and puddle contrast (chase_std={chase_std:.2}, steep_std={steep_std:.2})"
    );
    assert!(
        steep_mean < chase_mean + 35.0 && steep_mean < 165.0,
        "steep downward view must not produce blown-out silver film glare (steep_mean={steep_mean:.2}, chase_mean={chase_mean:.2})"
    );
    let bay_width: usize = bay_frame.get_width() as usize;
    let bay_height: usize = bay_frame.get_height() as usize;
    let bay_pixels: &[u8] = bay_frame.get_pixels();
    let mut bay_r: f64 = 0.0;
    let mut bay_b: f64 = 0.0;
    let mut bay_cnt: usize = 0;
    for row_idx in ((bay_height * 60) / 100)..((bay_height * 90) / 100) {
        for col_idx in ((bay_width * 20) / 100)..((bay_width * 80) / 100) {
            let offset: usize = (row_idx * bay_width + col_idx) * 4;
            bay_r += bay_pixels[offset] as f64;
            bay_b += bay_pixels[offset + 2] as f64;
            bay_cnt += 1;
        }
    }
    let bay_denom: f64 = bay_cnt.max(1) as f64;
    let mean_bay_r: f64 = bay_r / bay_denom;
    let mean_bay_b: f64 = bay_b / bay_denom;
    assert!(
        mean_bay_b > mean_bay_r * 1.05,
        "east coastal bay view must show marine blue-turquoise water (r={mean_bay_r:.1}, b={mean_bay_b:.1})"
    );
}

#[test]
fn game_engine3d_aventador_and_shelby_cobra_sculpted_meshes_and_live_switch() {
    let aventador: Mesh3D = Mesh3D::aventador_svj(
        "test_aventador",
        World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12),
    );
    let shelby: Mesh3D = Mesh3D::shelby_cobra(
        "test_shelby",
        World3D::hero_vehicle_material(HeroVehicleStyle::ShelbyCobra),
    );
    assert!(aventador.get_is_closed());
    assert!(shelby.get_is_closed());
    assert!(aventador.get_indices().len() >= 300);
    assert!(shelby.get_indices().len() >= 300);
    assert!(aventador.get_sub_materials().len() >= 9);
    assert!(shelby.get_sub_materials().len() >= 9);
    assert_ne!(aventador.get_indices().len(), shelby.get_indices().len());
    let av_b: AxisAlignedBox3D = aventador.get_bounds();
    let sh_b: AxisAlignedBox3D = shelby.get_bounds();
    assert!((av_b.get_max().get_x() - sh_b.get_max().get_x()).abs() < 0.25);
    assert!((av_b.get_max().get_z() - sh_b.get_max().get_z()).abs() < 0.25);
    let mut world: World3D = World3D::create_open_world_city();
    assert_eq!(
        world.get_hero_vehicle_style(),
        HeroVehicleStyle::AventadorV12
    );
    let car_idx: usize = world.vehicle_index().unwrap();
    let driven_tr: Transform3D =
        Transform3D::new(Vec3::new(1.5, 0.0, -24.0), 0.35, Vec3::splat(1.1));
    assert!(world.teleport_object(car_idx, driven_tr));
    let before_mesh: usize = world.get_objects()[car_idx].get_mesh_id();
    let before_spots: Vec<SpotLight3D> = world.get_spot_lights().clone();
    let before_tail: PointLight3D = world.get_point_lights()[0];
    let before_rev: u64 = world.get_world_revision();
    assert!(world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra));
    assert_eq!(
        world.get_hero_vehicle_style(),
        HeroVehicleStyle::ShelbyCobra
    );
    let after_mesh: usize = world.get_objects()[car_idx].get_mesh_id();
    assert_ne!(before_mesh, after_mesh);
    assert!(world.get_world_revision() > before_rev);
    assert_eq!(world.get_objects()[car_idx].get_transform(), driven_tr);
    assert_eq!(world.get_spot_lights().as_slice(), before_spots.as_slice());
    assert_eq!(world.get_point_lights()[0], before_tail);
    let shelby_local: AxisAlignedBox3D = world.get_mesh_library()[after_mesh]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    assert!(
        world
            .mesh_oriented_box_collision(driven_tr.to_oriented_box(shelby_local), Some(car_idx))
            .is_none()
    );
    assert!(!world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra));
    assert!(world.set_hero_vehicle_style(HeroVehicleStyle::AventadorV12));
    assert_eq!(world.get_objects()[car_idx].get_mesh_id(), before_mesh);
}

#[test]
fn game_engine3d_six_building_archetypes_sculpted_closed_and_unit_aligned() {
    let mut base_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x1D4E89), 0.78, 0.12, 0.76);
    let _: &mut PbrMaterial = base_mat.set_surface_detail(SurfaceDetailMode::ArchitecturalFacade);
    let archetypes: [Mesh3D; 6] = [
        Mesh3D::building_art_deco_tower("a1", base_mat),
        Mesh3D::building_chamfered_glass_tower("a2", base_mat),
        Mesh3D::building_twisted_spire_tower("a3", base_mat),
        Mesh3D::building_cantilever_tech_tower("a4", base_mat),
        Mesh3D::building_cylindrical_landmark("a5", base_mat),
        Mesh3D::building_boutique_podium_block("a6", base_mat),
    ];
    for (idx, mesh) in archetypes.iter().enumerate() {
        assert!(mesh.get_is_closed(), "archetype {idx} must be closed");
        assert!(
            mesh.get_indices().len() >= 48,
            "archetype {idx} must have sculpted multi-part geometry"
        );
        assert!(
            mesh.get_sub_materials().len() >= 4,
            "archetype {idx} must define architectural accent sub-materials"
        );
        let b: AxisAlignedBox3D = mesh.get_bounds();
        assert!(
            b.get_min().get_x() >= -0.505 && b.get_max().get_x() <= 0.505,
            "archetype {idx} X bounds [{}, {}] exceed [-0.5, 0.5]",
            b.get_min().get_x(),
            b.get_max().get_x()
        );
        assert!(
            b.get_min().get_y() >= -0.005 && b.get_max().get_y() <= 1.005,
            "archetype {idx} Y bounds [{}, {}] exceed [0.0, 1.0]",
            b.get_min().get_y(),
            b.get_max().get_y()
        );
        assert!(
            b.get_min().get_z() >= -0.505 && b.get_max().get_z() <= 0.505,
            "archetype {idx} Z bounds [{}, {}] exceed [-0.5, 0.5]",
            b.get_min().get_z(),
            b.get_max().get_z()
        );
    }
    let world: World3D = World3D::create_open_world_city();
    let mut distinct_building_meshes: Vec<usize> = Vec::new();
    for obj in world.get_objects().iter() {
        if obj.get_material().get_surface_detail() == SurfaceDetailMode::ArchitecturalFacade {
            let mid: usize = obj.get_mesh_id();
            if !distinct_building_meshes.contains(&mid) {
                distinct_building_meshes.push(mid);
            }
        }
    }
    assert!(
        distinct_building_meshes.len() >= 6,
        "city skyline must instantiate all 6 sculpted building archetypes (found {})",
        distinct_building_meshes.len()
    );
}

#[test]
fn game_engine3d_closed_loop_962m_circuit_continuous_full_lap_and_seawall_collision() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let spawn_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    assert!(spawn_pos.get_x().abs() < 0.01 && spawn_pos.get_z().abs() < 0.01);
    let (d_spawn, u_spawn): (f32, f32) =
        World3D::loop_lateral_offset(spawn_pos.get_x(), spawn_pos.get_z());
    assert!((d_spawn - CITY_LOOP_RADIUS).abs() < 0.01);
    assert!(u_spawn.abs() < 0.01);
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_local: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let mut sample_s: f32 = 0.0;
    while sample_s < CITY_LOOP_TOTAL_LENGTH {
        let (pt, yaw): (Vec3, f32) = World3D::loop_pose_at(sample_s, 0.0);
        let (_, u_lat): (f32, f32) = World3D::loop_lateral_offset(pt.get_x(), pt.get_z());
        assert!(
            u_lat.abs() < 0.05,
            "loop centerline at s={sample_s} drifted from radius (u={u_lat})"
        );
        let probe_tr: Transform3D = Transform3D::new(pt, yaw, Vec3::splat(1.1));
        assert!(
            world
                .mesh_oriented_box_collision(probe_tr.to_oriented_box(car_local), Some(car_idx))
                .is_none(),
            "loop centerline obstructed at s={sample_s} pos=({}, {})",
            pt.get_x(),
            pt.get_z()
        );
        sample_s += 4.0;
    }
    let east_approach: Transform3D =
        Transform3D::new(Vec3::new(132.0, 0.0, 12.0), -FRAC_PI_2, Vec3::splat(1.1));
    assert!(world.teleport_object(car_idx, east_approach));
    let actions: ActionMap = ActionMap::default();
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..24_usize {
        world.step_simulation(0.08, &forward_input, &actions);
        let live_tr: Transform3D = world.get_objects()[car_idx].get_transform();
        assert!(
            live_tr.get_position().get_x() < CITY_EAST_OCEAN_MIN_X,
            "car drove past East Coastal Seawall into ocean bay (x={})",
            live_tr.get_position().get_x()
        );
        assert!(
            world
                .mesh_oriented_box_collision(live_tr.to_oriented_box(car_local), Some(car_idx))
                .is_none(),
            "car penetrated East Coastal Seawall"
        );
    }
    let idle_input: InputState = InputState::new();
    let ai_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "ai_traffic_2")
        .unwrap();
    let mut max_step_jump: f32 = 0.0;
    let mut total_dist: f32 = 0.0;
    let mut prev_pos: Vec3 = world.get_objects()[ai_idx].get_transform().get_position();
    for _ in 0..800_usize {
        world.step_simulation(0.1, &idle_input, &actions);
        let cur_pos: Vec3 = world.get_objects()[ai_idx].get_transform().get_position();
        let step_d: f32 = cur_pos.sub(prev_pos).length();
        max_step_jump = max_step_jump.max(step_d);
        total_dist += step_d;
        prev_pos = cur_pos;
    }
    assert_eq!(
        world.get_objects()[ai_idx].get_teleport_epoch(),
        0,
        "closed-loop AI traffic must never teleport or respawn"
    );
    assert!(
        max_step_jump < 2.5,
        "closed-loop AI traffic jumped discontinuously ({max_step_jump}m)"
    );
    assert!(
        total_dist > CITY_LOOP_TOTAL_LENGTH,
        "closed-loop AI traffic must travel more than one full 962m lap continuously (traveled {total_dist}m)"
    );
}

fn sim_racing_touch_drag(dx_px: f32, dy_px: f32, act_map: &ActionMap) -> (f32, f32, f32) {
    let mut world: World3D = World3D::create_open_world_city();
    let vehicle_idx: usize = world.vehicle_index().expect("street racer vehicle");
    let start_pos: Vec3 = world.get_objects()[vehicle_idx]
        .get_transform()
        .get_position();
    let mut input: InputState = InputState::new();
    input.set_virtual_stick(
        (dx_px / 48.0).clamp(-1.0, 1.0),
        (dy_px / 48.0).clamp(-1.0, 1.0),
    );
    for _ in 0..10usize {
        world.step_simulation(1.0 / 60.0, &input, act_map);
    }
    let tr: Transform3D = world.get_objects()[vehicle_idx].get_transform();
    let end_pos: Vec3 = tr.get_position();
    (
        end_pos.get_x() - start_pos.get_x(),
        end_pos.get_z() - start_pos.get_z(),
        tr.get_yaw_rad(),
    )
}

fn sim_racing_kb_steer(
    throttle_key: KeyCode,
    steer_key: KeyCode,
    act_map: &ActionMap,
) -> (f32, f32, f32, f32) {
    let mut world: World3D = World3D::create_open_world_city();
    let vehicle_idx: usize = world.vehicle_index().expect("street racer vehicle");
    let start_pos: Vec3 = world.get_objects()[vehicle_idx]
        .get_transform()
        .get_position();
    let mut kb_in: InputState = InputState::new();
    kb_in.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(throttle_key, Modifiers::default(), false),
    ));
    kb_in.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(steer_key, Modifiers::default(), false),
    ));
    for _ in 0..10usize {
        world.step_simulation(1.0 / 60.0, &kb_in, act_map);
    }
    let tr: Transform3D = world.get_objects()[vehicle_idx].get_transform();
    let end_pos: Vec3 = tr.get_position();
    (
        end_pos.get_x() - start_pos.get_x(),
        end_pos.get_z() - start_pos.get_z(),
        tr.get_yaw_rad(),
        world.player_front_steer_rad(),
    )
}

#[test]
fn racing_car_touch_reverse_steering_all_quadrants_and_pointer_cancel() {
    let actions: ActionMap = ActionMap::default();
    let (fl_dx, fl_dz, fl_yaw): (f32, f32, f32) = sim_racing_touch_drag(-48.0, -48.0, &actions);
    assert!(fl_dx < -0.05 && fl_dz < -0.5 && fl_yaw > 0.05);
    let (fr_dx, fr_dz, fr_yaw): (f32, f32, f32) = sim_racing_touch_drag(48.0, -48.0, &actions);
    assert!(fr_dx > 0.05 && fr_dz < -0.5 && fr_yaw < -0.05);
    let (rl_dx, rl_dz, rl_yaw): (f32, f32, f32) = sim_racing_touch_drag(-48.0, 48.0, &actions);
    assert!(rl_dx < -0.05 && rl_dz > 0.5 && rl_yaw < -0.05);
    let (rr_dx, rr_dz, rr_yaw): (f32, f32, f32) = sim_racing_touch_drag(48.0, 48.0, &actions);
    assert!(rr_dx > 0.05 && rr_dz > 0.5 && rr_yaw > 0.05);
    let (kb_fl_dx, kb_fl_dz, kb_fl_yaw, kb_fl_wheel): (f32, f32, f32, f32) =
        sim_racing_kb_steer(KeyCode::Character('w'), KeyCode::Character('a'), &actions);
    assert!(kb_fl_dx < -0.05 && kb_fl_dz < -0.5 && kb_fl_yaw > 0.05 && kb_fl_wheel > 0.1);
    let (kb_fr_dx, kb_fr_dz, kb_fr_yaw, kb_fr_wheel): (f32, f32, f32, f32) =
        sim_racing_kb_steer(KeyCode::Character('w'), KeyCode::Character('d'), &actions);
    assert!(kb_fr_dx > 0.05 && kb_fr_dz < -0.5 && kb_fr_yaw < -0.05 && kb_fr_wheel < -0.1);
    let (kb_rl_dx, kb_rl_dz, kb_rl_yaw, kb_rl_wheel): (f32, f32, f32, f32) =
        sim_racing_kb_steer(KeyCode::Character('s'), KeyCode::Character('a'), &actions);
    assert!(kb_rl_dx < -0.05 && kb_rl_dz > 0.5 && kb_rl_yaw < -0.05 && kb_rl_wheel > 0.1);
    let (kb_rr_dx, kb_rr_dz, kb_rr_yaw, kb_rr_wheel): (f32, f32, f32, f32) =
        sim_racing_kb_steer(KeyCode::Character('s'), KeyCode::Character('d'), &actions);
    assert!(kb_rr_dx > 0.05 && kb_rr_dz > 0.5 && kb_rr_yaw > 0.05 && kb_rr_wheel < -0.1);
    let mut idle_world: World3D = World3D::create_open_world_city();
    let idle_idx: usize = idle_world.vehicle_index().expect("street racer vehicle");
    let idle_yaw0: f32 = idle_world.get_objects()[idle_idx]
        .get_transform()
        .get_yaw_rad();
    let mut idle_steer_in: InputState = InputState::new();
    idle_steer_in.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
    ));
    for _ in 0..10usize {
        idle_world.step_simulation(1.0 / 60.0, &idle_steer_in, &actions);
    }
    let idle_yaw1: f32 = idle_world.get_objects()[idle_idx]
        .get_transform()
        .get_yaw_rad();
    assert!((idle_yaw1 - idle_yaw0).abs() < 1e-4);
    assert!(idle_world.player_front_steer_rad() > 0.1);
    let mut trans_world: World3D = World3D::create_open_world_city();
    let trans_idx: usize = trans_world.vehicle_index().expect("street racer vehicle");
    let mut fwd_only: InputState = InputState::new();
    fwd_only.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..18usize {
        trans_world.step_simulation(1.0 / 60.0, &fwd_only, &actions);
    }
    assert!(trans_world.player_forward_speed_mps() > 5.0);
    let mut brake_left: InputState = InputState::new();
    brake_left.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('s'), Modifiers::default(), false),
    ));
    brake_left.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
    ));
    let mut prev_yaw: f32 = trans_world.get_objects()[trans_idx]
        .get_transform()
        .get_yaw_rad();
    let mut saw_braking_low_fwd: bool = false;
    let mut saw_reverse_turn: bool = false;
    for _ in 0..100usize {
        let pre_vfwd: f32 = trans_world.player_forward_speed_mps();
        trans_world.step_simulation(1.0 / 120.0, &brake_left, &actions);
        let post_vfwd: f32 = trans_world.player_forward_speed_mps();
        let next_yaw: f32 = trans_world.get_objects()[trans_idx]
            .get_transform()
            .get_yaw_rad();
        if pre_vfwd > 0.08 && post_vfwd > 0.08 {
            if post_vfwd <= 0.55 {
                saw_braking_low_fwd = true;
            }
            assert!(
                next_yaw >= prev_yaw - 1e-5,
                "must not prematurely invert yaw while still moving forward (pre={pre_vfwd:.3}, post={post_vfwd:.3})"
            );
        } else if post_vfwd < -1.5 {
            saw_reverse_turn = true;
            assert!(
                next_yaw < prev_yaw,
                "must steer Ackermann reverse-left once moving backward (post={post_vfwd:.3})"
            );
        }
        prev_yaw = next_yaw;
    }
    assert!(saw_braking_low_fwd && saw_reverse_turn);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(400, 300)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless 3d host app");
    let host: GameEngineHost = GameEngineHost::new(
        TestBounceScene {
            x: 16.0,
            vx: 60.0,
            steps: 0,
        },
        1.0 / 60.0,
    );
    let host_mount: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        let mut vp_style: Style = Style::default();
        let _: &mut LayoutStyle = vp_style
            .get_mut_layout()
            .set_width(Length::Number(400.0))
            .set_height(Length::Number(300.0));
        host_mount.mount_viewport(vp_style)
    });
    app.attach_game_host(host.clone());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("initial frame");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 200.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 152.0, 198.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("drag move frame");
    let axis_active: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_active.get_x() < -0.5 && axis_active.get_y() > 0.5);
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 1));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("cancel frame");
    let axis_cleared: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_cleared.get_x().abs() < 1e-4 && axis_cleared.get_y().abs() < 1e-4);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(200.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(248.0, 198.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("leave drag frame");
    let axis_before_leave: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_before_leave.get_x() > 0.5 && axis_before_leave.get_y() > 0.5);
    app.dispatch_window_event(WindowEvent::PointerLeave(wid));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("leave clear frame");
    let axis_after_leave: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_after_leave.get_x().abs() < 1e-4 && axis_after_leave.get_y().abs() < 1e-4);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 100.0),
    ));
    let _: FrameStats = app
        .step_game_frame(1.0 / 60.0)
        .expect("post-leave move frame");
    let axis_post_leave: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_post_leave.get_x().abs() < 1e-4 && axis_post_leave.get_y().abs() < 1e-4);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 200.0, 150.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 152.0, 198.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("freeze drag frame");
    assert!(host.get_input().borrow().get_virtual_axis().get_x() < -0.5);
    host.freeze();
    let axis_after_freeze: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_after_freeze.get_x().abs() < 1e-4 && axis_after_freeze.get_y().abs() < 1e-4);
    host.resume_clean();
    let axis_after_resume: Point = host.get_input().borrow().get_virtual_axis();
    assert!(axis_after_resume.get_x().abs() < 1e-4 && axis_after_resume.get_y().abs() < 1e-4);
}

#[test]
fn game3d_shift_and_space_input_actions_work_via_modifiers_keys_and_virtual_triggers() {
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    assert!(!actions.is_active(GameAction::Boost, &input));
    assert!(!actions.is_active(GameAction::Drift, &input));
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Unknown,
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    assert!(actions.is_active(GameAction::Boost, &input));
    input.ingest(&WindowEvent::KeyUp(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Unknown,
            Modifiers::new(false, false, false, false),
            false,
        ),
    ));
    assert!(!actions.is_active(GameAction::Boost, &input));
    input.set_virtual_boost(true);
    assert!(actions.is_active(GameAction::Boost, &input));
    input.set_virtual_boost(false);
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    assert!(actions.is_active(GameAction::Drift, &input));
    input.ingest(&WindowEvent::KeyUp(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    assert!(!actions.is_active(GameAction::Drift, &input));
    input.set_virtual_drift(true);
    assert!(actions.is_active(GameAction::Drift, &input));
}

#[test]
fn game3d_shift_boost_accelerates_faster_and_exceeds_normal_top_speed() {
    let actions: ActionMap = ActionMap::default();
    let mut normal_world: World3D = World3D::create_open_world_city();
    let mut boost_world: World3D = World3D::create_open_world_city();
    let mut normal_input: InputState = InputState::new();
    normal_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let mut boost_input: InputState = InputState::new();
    boost_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    let mut v_normal_peak: f32 = 0.0;
    let mut v_boost_peak: f32 = 0.0;
    let mut boost_fov_peak: f32 = 0.0;
    for _ in 0..120_usize {
        normal_world.step_simulation(1.0 / 60.0, &normal_input, &actions);
        boost_world.step_simulation(1.0 / 60.0, &boost_input, &actions);
        v_normal_peak = v_normal_peak.max(normal_world.player_speed_mps());
        v_boost_peak = v_boost_peak.max(boost_world.player_speed_mps());
        boost_fov_peak = boost_fov_peak.max(boost_world.player_camera_fov_boost());
    }
    assert!(
        v_boost_peak > v_normal_peak * 1.35,
        "boost peak ({v_boost_peak:.2} m/s) must exceed 1.35x normal peak ({v_normal_peak:.2} m/s)"
    );
    assert!(boost_world.player_boost_active());
    assert!(boost_world.player_boost_charge() < 0.95);
    assert!(boost_fov_peak > 4.0);
    assert!(boost_world.player_body_pitch_rad() > 0.01);
    assert!(boost_world.get_niagara().get_active_count() > 0);
}

#[test]
fn game3d_space_drift_produces_sustained_slip_angle_higher_yaw_and_exit_kick() {
    let actions: ActionMap = ActionMap::default();
    let mut grip_world: World3D = World3D::create_open_world_city();
    let mut drift_world: World3D = World3D::create_open_world_city();
    let mut accel_input: InputState = InputState::new();
    accel_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..45_usize {
        grip_world.step_simulation(1.0 / 60.0, &accel_input, &actions);
        drift_world.step_simulation(1.0 / 60.0, &accel_input, &actions);
    }
    let grip_idx: usize = grip_world.vehicle_index().unwrap();
    let drift_idx: usize = drift_world.vehicle_index().unwrap();
    let start_yaw_grip: f32 = grip_world.get_objects()[grip_idx]
        .get_transform()
        .get_yaw_rad();
    let start_yaw_drift: f32 = drift_world.get_objects()[drift_idx]
        .get_transform()
        .get_yaw_rad();
    let mut grip_turn_input: InputState = accel_input;
    grip_turn_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
    ));
    let mut drift_turn_input: InputState = grip_turn_input;
    drift_turn_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    let mut peak_slip_deg: f32 = 0.0;
    let mut peak_roll: f32 = 0.0;
    let mut drift_ticks: usize = 0;
    for _ in 0..36_usize {
        grip_world.step_simulation(1.0 / 60.0, &grip_turn_input, &actions);
        drift_world.step_simulation(1.0 / 60.0, &drift_turn_input, &actions);
        if drift_world.player_drift_active() {
            drift_ticks += 1;
        }
        let slip_deg: f32 = drift_world.player_drift_slip_angle_rad().abs().to_degrees();
        peak_slip_deg = peak_slip_deg.max(slip_deg);
        peak_roll = peak_roll.max(drift_world.player_body_roll_rad().abs());
    }
    let end_yaw_grip: f32 = grip_world.get_objects()[grip_idx]
        .get_transform()
        .get_yaw_rad();
    let end_yaw_drift: f32 = drift_world.get_objects()[drift_idx]
        .get_transform()
        .get_yaw_rad();
    let grip_yaw_delta: f32 = (end_yaw_grip - start_yaw_grip).abs();
    let drift_yaw_delta: f32 = (end_yaw_drift - start_yaw_drift).abs();
    let speed_in_drift: f32 = drift_world.player_speed_mps();
    assert!(drift_ticks >= 25);
    assert!(
        (12.0..=55.0).contains(&peak_slip_deg),
        "Space drift must sustain a controllable >=12 deg slip angle (got {peak_slip_deg:.2} deg)"
    );
    assert!(
        drift_yaw_delta > grip_yaw_delta * 1.15,
        "Space drift yaw turn-in ({drift_yaw_delta:.3}) must exceed normal grip ({grip_yaw_delta:.3})"
    );
    assert!(
        speed_in_drift > 10.0,
        "Space drift must preserve forward momentum (got {speed_in_drift:.2} m/s)"
    );
    assert!(peak_roll > 0.015);
    assert!(drift_world.get_niagara().get_active_count() > 0);
    let speed_before_release: f32 = drift_world.player_speed_mps();
    drift_world.step_simulation(1.0 / 60.0, &accel_input, &actions);
    let speed_after_release: f32 = drift_world.player_speed_mps();
    assert!(
        speed_after_release > speed_before_release + 2.5,
        "releasing a sustained drift must deliver an exit-drift speed kick ({speed_before_release:.2} -> {speed_after_release:.2})"
    );
}

#[test]
fn game3d_car_vs_building_rigid_body_bounce_angular_deflection_and_zero_penetration() {
    let actions: ActionMap = ActionMap::default();
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_local: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let tower_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "tower_3")
        .unwrap();
    let tb: AxisAlignedBox3D = world.get_objects()[tower_idx].get_world_bounds();
    let wall_x: f32 = tb.get_max().get_x();
    let wall_cz: f32 = (tb.get_min().get_z() + tb.get_max().get_z()) * 0.5;
    let head_on_tr: Transform3D = Transform3D::new(
        Vec3::new(wall_x + 14.0, 0.0, wall_cz),
        FRAC_PI_2,
        Vec3::splat(1.1),
    );
    assert!(world.teleport_object(car_idx, head_on_tr));
    let mut boost_fwd: InputState = InputState::new();
    boost_fwd.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    let mut bounced_positive_x: f32 = 0.0;
    let mut peak_shake: f32 = 0.0;
    for _ in 0..60_usize {
        world.step_simulation(1.0 / 60.0, &boost_fwd, &actions);
        let live_obb: OrientedBox3D = world.get_objects()[car_idx]
            .get_transform()
            .to_oriented_box(car_local);
        assert!(
            world
                .mesh_oriented_box_collision(live_obb, Some(car_idx))
                .is_none(),
            "head-on building collision must maintain 0 penetrations"
        );
        bounced_positive_x = bounced_positive_x.max(world.player_velocity().get_x());
        peak_shake = peak_shake.max(world.player_camera_shake());
    }
    let end_car_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    let end_car_vel: Vec3 = world.player_velocity();
    assert!(
        bounced_positive_x > 1.5,
        "head-on building impact must produce positive normal restitution bounce (got {bounced_positive_x:.2} m/s, end_pos=({:.2},{:.2}), wall_x={wall_x:.2}, end_vel=({:.2},{:.2}), shake={peak_shake:.3})",
        end_car_pos.get_x(),
        end_car_pos.get_z(),
        end_car_vel.get_x(),
        end_car_vel.get_z()
    );
    assert!(peak_shake > 0.05);
    assert!(world.get_niagara().get_active_count() > 0);
    let corner_tower_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "tower_1")
        .unwrap();
    let corner_tb: AxisAlignedBox3D = world.get_objects()[corner_tower_idx].get_world_bounds();
    let corner_wall_x: f32 = corner_tb.get_max().get_x();
    let corner_z: f32 = corner_tb.get_max().get_z() - 0.25;
    let clip_tr: Transform3D = Transform3D::new(
        Vec3::new(corner_wall_x + 12.0, 0.0, corner_z),
        FRAC_PI_2,
        Vec3::splat(1.1),
    );
    assert!(world.teleport_object(car_idx, clip_tr));
    let mut peak_clip_yaw_rate: f32 = 0.0;
    for _ in 0..60_usize {
        world.step_simulation(1.0 / 60.0, &boost_fwd, &actions);
        let live_obb: OrientedBox3D = world.get_objects()[car_idx]
            .get_transform()
            .to_oriented_box(car_local);
        assert!(
            world
                .mesh_oriented_box_collision(live_obb, Some(car_idx))
                .is_none(),
            "off-center corner clip must maintain 0 penetrations"
        );
        peak_clip_yaw_rate = peak_clip_yaw_rate.max(world.player_yaw_rate().abs());
    }
    assert!(
        peak_clip_yaw_rate > 0.1,
        "off-center building corner clip must impart angular deflection (got {peak_clip_yaw_rate:.3} rad/s)"
    );
}

#[test]
fn game3d_car_vs_npc_rigid_body_momentum_spin_and_off_road_knockback() {
    let actions: ActionMap = ActionMap::default();
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let npc_slot: usize = 0;
    let npc_idx: usize = world.traffic_vehicle_object_index(npc_slot).unwrap();
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_local: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let npc_mesh_id: usize = world.get_objects()[npc_idx].get_mesh_id();
    let npc_local: AxisAlignedBox3D = world.get_mesh_library()[npc_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let npc_start_pos: Vec3 = world.get_objects()[npc_idx].get_transform().get_position();
    let ram_tr: Transform3D = Transform3D::new(
        Vec3::new(
            npc_start_pos.get_x() + 11.5,
            0.0,
            npc_start_pos.get_z() + 5.0,
        ),
        FRAC_PI_2 - 0.12,
        Vec3::splat(1.1),
    );
    assert!(world.teleport_object(car_idx, ram_tr));
    let mut boost_fwd: InputState = InputState::new();
    boost_fwd.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    let mut npc_peak_lateral_speed: f32 = 0.0;
    let mut npc_peak_yaw_rate: f32 = 0.0;
    let mut max_npc_abs_u: f32 = 0.0;
    for _ in 0..90_usize {
        world.step_simulation(1.0 / 60.0, &boost_fwd, &actions);
        let npc_vel: Vec3 = world.traffic_vehicle_velocity(npc_slot).unwrap();
        let npc_omega: f32 = world.traffic_vehicle_yaw_rate(npc_slot).unwrap();
        let npc_pos: Vec3 = world.get_objects()[npc_idx].get_transform().get_position();
        let (_, road_u): (f32, f32) =
            World3D::loop_lateral_offset(npc_pos.get_x(), npc_pos.get_z());
        npc_peak_lateral_speed = npc_peak_lateral_speed.max(npc_vel.get_x().abs());
        npc_peak_yaw_rate = npc_peak_yaw_rate.max(npc_omega.abs());
        max_npc_abs_u = max_npc_abs_u.max(road_u.abs());
        let p_obb: OrientedBox3D = world.get_objects()[car_idx]
            .get_transform()
            .to_oriented_box(car_local);
        let n_obb: OrientedBox3D = world.get_objects()[npc_idx]
            .get_transform()
            .to_oriented_box(npc_local);
        assert!(
            world
                .mesh_oriented_box_collision(p_obb, Some(car_idx))
                .is_none()
        );
        assert!(
            world
                .mesh_oriented_box_collision(n_obb, Some(npc_idx))
                .is_none()
        );
    }
    assert!(
        npc_peak_lateral_speed > 5.0,
        "ramming NPC must transfer >5.0 m/s lateral momentum (got {npc_peak_lateral_speed:.2} m/s)"
    );
    assert!(
        npc_peak_yaw_rate > 0.2,
        "ramming NPC must impart angular spin >0.2 rad/s (got {npc_peak_yaw_rate:.3} rad/s)"
    );
    assert!(
        max_npc_abs_u > CITY_LOOP_ROAD_HALF_WIDTH,
        "rammed NPC must be knocked freely off the asphalt road (max |u|={max_npc_abs_u:.2} <= 10.2)"
    );
    assert_eq!(world.traffic_vehicle_is_free_roam(npc_slot), Some(true));
    let idle_input: InputState = InputState::new();
    for _ in 0..90_usize {
        world.step_simulation(1.0 / 60.0, &idle_input, &actions);
        let n_obb: OrientedBox3D = world.get_objects()[npc_idx]
            .get_transform()
            .to_oriented_box(npc_local);
        assert!(
            world
                .mesh_oriented_box_collision(n_obb, Some(npc_idx))
                .is_none()
        );
    }
    let settled_pos: Vec3 = world.get_objects()[npc_idx].get_transform().get_position();
    let (_, settled_u): (f32, f32) =
        World3D::loop_lateral_offset(settled_pos.get_x(), settled_pos.get_z());
    assert!(
        settled_u.abs() > CITY_LOOP_ROAD_HALF_WIDTH,
        "knocked NPC must remain freely off-road without snapping back to a road lane (|u|={:.2})",
        settled_u.abs()
    );
    assert_eq!(world.get_objects()[npc_idx].get_teleport_epoch(), 0);
}

#[test]
fn game3d_off_road_npc_free_roaming_outside_asphalt_zero_penetrations() {
    let actions: ActionMap = ActionMap::default();
    let idle_input: InputState = InputState::new();
    let mut world: World3D = World3D::create_open_world_city();
    let count: usize = world.traffic_vehicle_count();
    assert_eq!(count, 8);
    let mut offroad_slots: Vec<(usize, usize, Vec3)> = Vec::new();
    for slot in 0..count {
        if world.traffic_vehicle_is_free_roam(slot) == Some(true) {
            let obj_idx: usize = world.traffic_vehicle_object_index(slot).unwrap();
            let pos: Vec3 = world.get_objects()[obj_idx].get_transform().get_position();
            let (_, road_u): (f32, f32) = World3D::loop_lateral_offset(pos.get_x(), pos.get_z());
            assert!(
                road_u.abs() > CITY_LOOP_ROAD_HALF_WIDTH,
                "off-road NPC slot {slot} must spawn outside asphalt road (|u|={:.2})",
                road_u.abs()
            );
            offroad_slots.push((slot, obj_idx, pos));
        }
    }
    assert!(offroad_slots.len() >= 4);
    for _ in 0..180_usize {
        world.step_simulation(1.0 / 60.0, &idle_input, &actions);
        for &(_, obj_idx, _) in offroad_slots.iter() {
            let mesh_id: usize = world.get_objects()[obj_idx].get_mesh_id();
            let local_b: AxisAlignedBox3D = world.get_mesh_library()[mesh_id]
                .get_levels()
                .first()
                .unwrap()
                .get_bounds();
            let obb: OrientedBox3D = world.get_objects()[obj_idx]
                .get_transform()
                .to_oriented_box(local_b);
            assert!(
                world
                    .mesh_oriented_box_collision(obb, Some(obj_idx))
                    .is_none(),
                "off-road NPC object {obj_idx} penetrated static geometry or another vehicle"
            );
        }
    }
    for &(slot, obj_idx, start_pos) in offroad_slots.iter() {
        let end_pos: Vec3 = world.get_objects()[obj_idx].get_transform().get_position();
        let traveled: f32 = end_pos.sub(start_pos).length();
        let (_, end_u): (f32, f32) = World3D::loop_lateral_offset(end_pos.get_x(), end_pos.get_z());
        assert!(
            traveled > 12.0,
            "off-road NPC slot {slot} must drive freely across open plazas (traveled {traveled:.2}m)"
        );
        assert!(
            end_u.abs() > CITY_LOOP_ROAD_HALF_WIDTH,
            "off-road NPC slot {slot} must remain outside asphalt road (|u|={:.2})",
            end_u.abs()
        );
        assert_eq!(world.get_objects()[obj_idx].get_teleport_epoch(), 0);
    }
}

#[test]
fn game3d_gpu_scene_pass_emits_niagara_particles_and_reverse_framing_clears_hud() {
    let actions: ActionMap = ActionMap::default();
    let (mut world, mesh_buf, mesh_ranges): (World3D, Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        World3D::create_open_world_city_with_gpu_cache();
    let particle_mesh_idx: usize = world.get_mesh_library().len();
    assert_eq!(mesh_ranges.len(), particle_mesh_idx + 1);
    let (particle_vert_start, particle_vert_count): (u32, u32) = mesh_ranges[particle_mesh_idx];
    assert_eq!(particle_vert_count, 6);
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let mut snapshots: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(init_snap);
    let mut pass: GpuWorld3dScenePass = GpuWorld3dScenePass::default();
    let wid: WindowId = WindowId::new(1);
    let mut boost_input: InputState = InputState::new();
    boost_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    boost_input.set_virtual_boost(true);
    for _ in 0..24_usize {
        world.step_simulation(1.0 / 60.0, &boost_input, &actions);
    }
    assert!(world.get_niagara().get_active_count() > 0);
    snapshots.commit(World3DSnapshot::capture(
        &world,
        24,
        false,
        Vec::new(),
        Vec::new(),
    ));
    world.build_gpu_scene_pass_into(
        &snapshots,
        1.0,
        (1280, 720),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
        &mut pass,
    );
    let particle_batch: Option<GpuWorld3dMeshRange> = pass
        .get_alpha_draw_batches()
        .iter()
        .copied()
        .find(|batch: &GpuWorld3dMeshRange| {
            batch.get_vertex_start() == particle_vert_start
                && batch.get_vertex_count() == particle_vert_count
        });
    assert!(
        particle_batch.is_some_and(|batch: GpuWorld3dMeshRange| batch.get_instance_count() > 0),
        "boost must emit visible GPU Niagara particle instances"
    );
    let mut drift_input: InputState = InputState::new();
    drift_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    drift_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    drift_input.set_virtual_drift(true);
    for _ in 0..24_usize {
        world.step_simulation(1.0 / 60.0, &drift_input, &actions);
    }
    snapshots.commit(World3DSnapshot::capture(
        &world,
        48,
        false,
        Vec::new(),
        Vec::new(),
    ));
    world.build_gpu_scene_pass_into(
        &snapshots,
        1.0,
        (1280, 720),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
        &mut pass,
    );
    let drift_batch: Option<GpuWorld3dMeshRange> = pass
        .get_alpha_draw_batches()
        .iter()
        .copied()
        .find(|batch: &GpuWorld3dMeshRange| {
            batch.get_vertex_start() == particle_vert_start
                && batch.get_vertex_count() == particle_vert_count
        });
    assert!(
        drift_batch.is_some_and(|batch: GpuWorld3dMeshRange| batch.get_instance_count() > 0),
        "drift must emit visible GPU Niagara smoke instances"
    );
    assert!(world.reset_player_vehicle());
    assert!(world.player_speed_mps() < 0.01);
    assert_eq!(world.get_niagara().get_active_count(), 0);
    let mut rev_input: InputState = InputState::new();
    rev_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('s'), Modifiers::default(), false),
    ));
    for _ in 0..45_usize {
        world.step_simulation(1.0 / 60.0, &rev_input, &actions);
    }
    assert!(
        world.player_forward_speed_mps() < -1.0,
        "holding S must yield negative signed forward velocity"
    );
    let car_idx: usize = world.vehicle_index().expect("player car");
    let car_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    let cam_dist: f32 = world.get_camera().get_position().sub(car_pos).length();
    assert!(
        cam_dist > 10.2,
        "reverse chase camera must stay pulled back clear of HUD (dist={cam_dist:.2}m)"
    );
    for switch_case in 0..2_usize {
        if switch_case == 0 {
            let _: bool = world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra);
            if (world.get_world_revision() & 1) == 0 {
                world.bump_world_revision();
            }
        } else {
            assert!(world.reset_player_vehicle());
            if (world.get_world_revision() & 1) != 0 {
                world.bump_world_revision();
            }
        }
        world.get_mut_niagara().clear();
        for _ in 0..24_usize {
            world.step_simulation(1.0 / 60.0, &boost_input, &actions);
        }
        assert!(
            world.get_niagara().get_active_count() > 0,
            "boost must emit Niagara particles regardless of world_revision parity (case={switch_case}, rev={})",
            world.get_world_revision()
        );
        snapshots.commit(World3DSnapshot::capture(
            &world,
            100 + (switch_case as u64) * 50,
            false,
            Vec::new(),
            Vec::new(),
        ));
        world.build_gpu_scene_pass_into(
            &snapshots,
            1.0,
            (1280, 720),
            &quality,
            (&mesh_buf, mesh_ranges.as_slice()),
            &mut pass,
        );
        let parity_boost_batch: Option<GpuWorld3dMeshRange> = pass
            .get_alpha_draw_batches()
            .iter()
            .copied()
            .find(|batch: &GpuWorld3dMeshRange| {
                batch.get_vertex_start() == particle_vert_start
                    && batch.get_vertex_count() == particle_vert_count
            });
        assert!(
            parity_boost_batch
                .is_some_and(|batch: GpuWorld3dMeshRange| batch.get_instance_count() > 0),
            "boost must emit GPU particle instances on odd/even world_revision (case={switch_case})"
        );
        world.get_mut_niagara().clear();
        for _ in 0..24_usize {
            world.step_simulation(1.0 / 60.0, &drift_input, &actions);
        }
        assert!(
            world.get_niagara().get_active_count() > 0,
            "drift must emit Niagara smoke regardless of world_revision parity (case={switch_case}, rev={})",
            world.get_world_revision()
        );
        snapshots.commit(World3DSnapshot::capture(
            &world,
            125 + (switch_case as u64) * 50,
            false,
            Vec::new(),
            Vec::new(),
        ));
        world.build_gpu_scene_pass_into(
            &snapshots,
            1.0,
            (1280, 720),
            &quality,
            (&mesh_buf, mesh_ranges.as_slice()),
            &mut pass,
        );
        let parity_drift_batch: Option<GpuWorld3dMeshRange> = pass
            .get_alpha_draw_batches()
            .iter()
            .copied()
            .find(|batch: &GpuWorld3dMeshRange| {
                batch.get_vertex_start() == particle_vert_start
                    && batch.get_vertex_count() == particle_vert_count
            });
        assert!(
            parity_drift_batch
                .is_some_and(|batch: GpuWorld3dMeshRange| batch.get_instance_count() > 0),
            "drift must emit GPU smoke instances on odd/even world_revision (case={switch_case})"
        );
    }
}

#[test]
fn game_engine3d_zero_static_prop_overlap_and_solid_prop_colliders() {
    let mut world: World3D = World3D::create_open_world_city();
    let objects: &[SceneObject3D] = world.get_objects().as_slice();
    let mut static_solid_indices: Vec<usize> = Vec::new();
    for (obj_idx, obj) in objects.iter().enumerate() {
        let name: &str = obj.get_name().as_str();
        let is_surface: bool = name == "city_ground"
            || name == CITY_OCEAN_MESH_NAME
            || name.starts_with("eco_river_water_")
            || name.starts_with("eco_bridge_deck_");
        let is_attached_dynamic_fx: bool = name.starts_with("player_wheel_")
            || name.starts_with("npc_wheel_")
            || name.starts_with("exhaust_flame_");
        let is_interactive_prop: bool = name.starts_with("lamp_pole_")
            || name.starts_with("lamp_head_")
            || name.starts_with(ECO_PREFIX_TRASH_BIN)
            || name.starts_with(ECO_PREFIX_HYDRANT)
            || name.starts_with(ECO_PREFIX_PROMENADE_LAMP)
            || name.starts_with(ECO_PREFIX_BOLLARD)
            || name.starts_with(ECO_PREFIX_BENCH)
            || name.starts_with(ECO_PREFIX_ROAD_SIGN)
            || name.starts_with(ECO_PREFIX_FLOWERBED)
            || name.starts_with(ECO_PREFIX_SHRUB)
            || name.starts_with(ECO_PREFIX_REED)
            || name.starts_with(ECO_PREFIX_GRASS);
        let is_surface_or_stud: bool = is_surface
            || name.starts_with("stripe_")
            || is_attached_dynamic_fx
            || is_interactive_prop;
        if is_surface_or_stud {
            assert!(
                !obj.get_solid_collider(),
                "non-blocking surface or attached fx `{name}` must not have solid_collider"
            );
            if is_attached_dynamic_fx || is_interactive_prop {
                assert!(
                    obj.get_is_dynamic(),
                    "attached visual sub-object `{name}` must be dynamic"
                );
            }
        } else {
            assert!(
                obj.get_solid_collider(),
                "physical scene object `{name}` must have solid_collider enabled"
            );
            if !obj.get_is_dynamic() {
                static_solid_indices.push(obj_idx);
            }
        }
    }
    assert!(static_solid_indices.len() >= 80);
    let mut overlaps_found: Vec<String> = Vec::new();
    for first_pos in 0..static_solid_indices.len() {
        let idx_a: usize = static_solid_indices[first_pos];
        let obj_a: &SceneObject3D = &objects[idx_a];
        let name_a: &str = obj_a.get_name().as_str();
        let box_a: AxisAlignedBox3D = obj_a.get_world_bounds();
        let min_a: Vec3 = box_a.get_min();
        let max_a: Vec3 = box_a.get_max();
        for &idx_b in static_solid_indices[(first_pos + 1)..].iter() {
            let obj_b: &SceneObject3D = &objects[idx_b];
            let name_b: &str = obj_b.get_name().as_str();
            if name_a.starts_with(CITY_SEAWALL_MESH_NAME)
                && name_b.starts_with(CITY_SEAWALL_MESH_NAME)
            {
                continue;
            }
            let box_b: AxisAlignedBox3D = obj_b.get_world_bounds();
            let min_b: Vec3 = box_b.get_min();
            let max_b: Vec3 = box_b.get_max();
            let ox: f32 = max_a.get_x().min(max_b.get_x()) - min_a.get_x().max(min_b.get_x());
            let oy: f32 = max_a.get_y().min(max_b.get_y()) - min_a.get_y().max(min_b.get_y());
            let oz: f32 = max_a.get_z().min(max_b.get_z()) - min_a.get_z().max(min_b.get_z());
            let overlaps: bool = ox > 0.001 && oy > 0.001 && oz > 0.001;
            if overlaps {
                overlaps_found.push(format!("`{name_a}` & `{name_b}` ({ox:.3}x{oy:.3}x{oz:.3})"));
            }
        }
    }
    assert!(
        overlaps_found.is_empty(),
        "static objects clip into each other: {}",
        overlaps_found.join(", ")
    );
    let test_idx: usize = static_solid_indices[0];
    assert!(world.set_object_collidable(test_idx, false));
    assert!(!world.get_objects()[test_idx].get_solid_collider());
    assert!(world.set_object_collidable(test_idx, true));
    assert!(world.get_objects()[test_idx].get_solid_collider());
    assert!(!world.set_object_collidable(usize::MAX, false));
}

#[test]
fn game_engine3d_player_car_collides_with_lamp_poles_arch_pillars_palms_and_skyline() {
    let targets: [(&str, f32, f32, f32); 3] = [
        ("arch_pillar_0_0", -6.5, -36.0, FRAC_PI_2),
        ("palm_3_0", -6.5, 124.0, FRAC_PI_2),
        ("skyline_silhouette_4", -35.0, 40.0, FRAC_PI_2),
    ];
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let actions: ActionMap = ActionMap::default();
    for (target_name, start_x, start_z, yaw_rad) in targets.into_iter() {
        let mut world: World3D = World3D::create_open_world_city();
        let car_idx: usize = world.vehicle_index().unwrap();
        let target_idx: usize = world
            .get_objects()
            .iter()
            .position(|obj: &SceneObject3D| obj.get_name().as_str() == target_name)
            .unwrap();
        let target_pos_x: f32 = world.get_objects()[target_idx]
            .get_transform()
            .get_position()
            .get_x();
        let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
        let car_local_bounds: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
            .get_levels()
            .first()
            .unwrap()
            .get_bounds();
        let start_tr: Transform3D =
            Transform3D::new(Vec3::new(start_x, 0.0, start_z), yaw_rad, Vec3::splat(1.1));
        let start_bounds: AxisAlignedBox3D = start_tr.transform_bounds(car_local_bounds);
        world.get_mut_objects()[car_idx].set_transform(start_tr);
        world.get_mut_objects()[car_idx].set_world_bounds(start_bounds);
        for _ in 0..40_usize {
            world.step_simulation(0.05, &forward_input, &actions);
        }
        let final_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
        let car_box: OrientedBox3D = world.get_objects()[car_idx]
            .get_transform()
            .to_oriented_box(car_local_bounds);
        assert!(
            world
                .mesh_oriented_box_collision(car_box, Some(car_idx))
                .is_none(),
            "player car clipped inside `{target_name}`"
        );
        assert!(
            final_pos.get_x() < start_x - 0.2,
            "player car should advance toward `{target_name}` before colliding (car_x={})",
            final_pos.get_x()
        );
        assert!(
            final_pos.get_x() > target_pos_x + 1.5,
            "player car passed through `{target_name}` (car_x={} <= target_pos_x+1.5={})",
            final_pos.get_x(),
            target_pos_x + 1.5
        );
    }
}

fn assert_sculpted_vehicle_mesh_invariants(
    mesh: &Mesh3D,
    label: &str,
    min_tris: usize,
    max_tris: usize,
) {
    assert!(mesh.get_is_closed(), "{label} must be marked closed");
    let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
    let tris: &[[u32; 3]] = mesh.get_indices().as_slice();
    let tri_mats: &[u16] = mesh.get_tri_materials().as_slice();
    assert!(
        tris.len() >= min_tris && tris.len() <= max_tris,
        "{label} triangle count {} outside budget [{min_tris}, {max_tris}]",
        tris.len()
    );
    assert_eq!(
        tri_mats.len(),
        tris.len(),
        "{label} tri_materials length must match triangle count"
    );
    assert!(
        mesh.get_sub_materials().len() >= 8,
        "{label} must define rich multi-material PBR sub-materials"
    );
    for (v_idx, vert) in verts.iter().enumerate() {
        let p: Vec3 = vert.get_position();
        let n: Vec3 = vert.get_normal();
        let uv: [f32; 2] = vert.get_uv0();
        assert!(
            p.get_x().is_finite() && p.get_y().is_finite() && p.get_z().is_finite(),
            "{label} vertex {v_idx} position must be finite"
        );
        assert!(
            n.get_x().is_finite() && n.get_y().is_finite() && n.get_z().is_finite(),
            "{label} vertex {v_idx} normal must be finite"
        );
        let n_len: f32 = n.length();
        assert!(
            (0.98..=1.02).contains(&n_len),
            "{label} vertex {v_idx} normal length {n_len} must be unit"
        );
        assert!(
            uv[0].is_finite()
                && uv[1].is_finite()
                && (0.0..=1.0).contains(&uv[0])
                && (0.0..=1.0).contains(&uv[1]),
            "{label} vertex {v_idx} UV [{}, {}] must stay within [0, 1]",
            uv[0],
            uv[1]
        );
    }
    let mut smooth_tris: usize = 0;
    let mut aligned_tris: usize = 0;
    for (t_idx, tri) in tris.iter().enumerate() {
        let i0: usize = tri[0] as usize;
        let i1: usize = tri[1] as usize;
        let i2: usize = tri[2] as usize;
        assert!(
            i0 < verts.len() && i1 < verts.len() && i2 < verts.len(),
            "{label} triangle {t_idx} index out of bounds"
        );
        assert!(
            i0 != i1 && i1 != i2 && i2 != i0,
            "{label} triangle {t_idx} has duplicate vertex indices"
        );
        let p0: Vec3 = verts[i0].get_position();
        let p1: Vec3 = verts[i1].get_position();
        let p2: Vec3 = verts[i2].get_position();
        let cross: Vec3 = p1.sub(p0).cross(p2.sub(p0));
        assert!(
            cross.length_sq() > 1.0e-12,
            "{label} triangle {t_idx} is degenerate (area_sq={})",
            cross.length_sq()
        );
        let face_n: Vec3 = cross.normalize();
        let n0: Vec3 = verts[i0].get_normal();
        let n1: Vec3 = verts[i1].get_normal();
        let n2: Vec3 = verts[i2].get_normal();
        let avg_n: Vec3 = n0.add(n1).add(n2);
        if avg_n.length_sq() > 1.0e-8 && face_n.dot(avg_n.normalize()) > 0.0 {
            aligned_tris += 1;
        }
        if n0.dot(n1) < 0.9999 || n1.dot(n2) < 0.9999 || n2.dot(n0) < 0.9999 {
            smooth_tris += 1;
        }
    }
    let smooth_ratio: f32 = (smooth_tris as f32) / (tris.len() as f32);
    let align_ratio: f32 = (aligned_tris as f32) / (tris.len() as f32);
    let bounds: AxisAlignedBox3D = mesh.get_bounds();
    println!(
        "[vehicle_metrics] {label}: verts={} tris={} smooth={:.1}% outward={:.1}% size=({:.2}x{:.2}x{:.2}) min_y={:.4}",
        verts.len(),
        tris.len(),
        smooth_ratio * 100.0,
        align_ratio * 100.0,
        bounds.get_max().get_x() - bounds.get_min().get_x(),
        bounds.get_max().get_y() - bounds.get_min().get_y(),
        bounds.get_max().get_z() - bounds.get_min().get_z(),
        bounds.get_min().get_y(),
    );
    assert!(
        smooth_ratio >= 0.70,
        "{label} must use smooth curved vertex normals, got ratio {smooth_ratio:.3}"
    );
    assert!(
        align_ratio >= 0.99,
        "{label} outward CCW normal alignment ratio {align_ratio:.4} must be >= 0.99"
    );
    assert!(
        bounds.get_min().get_y().abs() <= 0.02,
        "{label} tires must rest cleanly on y=0, got min_y={}",
        bounds.get_min().get_y()
    );
}

#[test]
fn game3d_continuous_shift_boost_ten_seconds_zero_cutoff_zero_stutter() {
    let actions: ActionMap = ActionMap::default();
    let mut world: World3D = World3D::default();
    let ground_mesh: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::ground_plane(
        "boost_test_ground",
        2_400.0,
        2_400.0,
        8,
        PbrMaterial::default(),
    )));
    let _: usize = world.spawn_object(
        "boost_ground",
        ground_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, -500.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let car_mesh: usize = world.register_mesh(MeshLodChain::single_level(Mesh3D::aventador_svj(
        "boost_test_car_mesh",
        PbrMaterial::default(),
    )));
    let car_idx: usize = world.spawn_object(
        "player_gt_car",
        car_mesh,
        Transform3D::new(Vec3::new(0.0, 0.0, 400.0), 0.0, Vec3::splat(1.1)),
        PbrMaterial::default(),
        true,
    );
    let _: bool = world.set_object_dynamic(car_idx, true);
    world.set_player_vehicle_index(Some(car_idx));
    let mut boost_input: InputState = InputState::new();
    boost_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    let mut dropout_ticks: usize = 0;
    let mut min_cruise_speed: f32 = f32::INFINITY;
    let mut max_speed_drop: f32 = 0.0;
    let mut prev_speed: f32 = 0.0;
    let mut min_charge: f32 = 1.0;
    for tick in 0..600_usize {
        world.step_simulation(1.0 / 60.0, &boost_input, &actions);
        let speed: f32 = world.player_speed_mps();
        if !world.player_boost_active() {
            dropout_ticks += 1;
        }
        min_charge = min_charge.min(world.player_boost_charge());
        if tick >= 180 {
            min_cruise_speed = min_cruise_speed.min(speed);
            if prev_speed > speed {
                max_speed_drop = max_speed_drop.max(prev_speed - speed);
            }
        }
        prev_speed = speed;
    }
    assert_eq!(
        dropout_ticks, 0,
        "holding Shift for 10s must have ZERO boost cutoffs"
    );
    assert!(
        min_cruise_speed >= 47.5,
        "sustained boost speed must hold >= 47.5 m/s across 10s (min={min_cruise_speed:.2})"
    );
    assert!(
        max_speed_drop < 0.05,
        "continuous Shift boost must have zero stutter speed drops (max_drop={max_speed_drop:.4})"
    );
    assert!(
        min_charge >= 0.80,
        "continuous Shift boost gauge must stay smoothly high >= 0.80 (min={min_charge:.3})"
    );
    assert!(world.player_boost_spool() > 0.95);
    let mut normal_w: InputState = InputState::new();
    normal_w.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let mut release_max_step_drop: f32 = 0.0;
    let mut last_v: f32 = world.player_speed_mps();
    for _ in 0..180_usize {
        world.step_simulation(1.0 / 60.0, &normal_w, &actions);
        let cur_v: f32 = world.player_speed_mps();
        if last_v > cur_v {
            release_max_step_drop = release_max_step_drop.max(last_v - cur_v);
        }
        last_v = cur_v;
    }
    assert!(
        release_max_step_drop < 0.35,
        "releasing Shift must decelerate smoothly via natural aero drag (max_step_drop={release_max_step_drop:.3})"
    );
    assert!(
        (31.5..46.0).contains(&last_v),
        "releasing Shift with W held must glide smoothly toward normal top speed (got {last_v:.2})"
    );
}

#[test]
fn game_engine3d_sculpted_supercars_and_npc_fleet_geometry_and_smooth_normals() {
    let lambo: Mesh3D = Mesh3D::lamborghini_revuelto(
        "sculpt_lambo",
        World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12),
    );
    let mustang: Mesh3D = Mesh3D::mustang_s650(
        "sculpt_mustang",
        World3D::hero_vehicle_material(HeroVehicleStyle::ShelbyCobra),
    );
    let sedan: Mesh3D = Mesh3D::npc_sedan(
        "sculpt_sedan",
        PbrMaterial::pbr(Color::hex(0x38BDF8), 0.72, 0.14, 0.56),
    );
    let coupe: Mesh3D = Mesh3D::npc_coupe(
        "sculpt_coupe",
        PbrMaterial::pbr(Color::hex(0x22C55E), 0.72, 0.14, 0.56),
    );
    let suv: Mesh3D = Mesh3D::npc_suv(
        "sculpt_suv",
        PbrMaterial::pbr(Color::hex(0xF59E0B), 0.65, 0.18, 0.48),
    );
    assert_sculpted_vehicle_mesh_invariants(&lambo, "lamborghini_revuelto", 2500, 9000);
    assert_sculpted_vehicle_mesh_invariants(&mustang, "mustang_s650", 2500, 9000);
    assert_sculpted_vehicle_mesh_invariants(&sedan, "npc_sedan", 1000, 5000);
    assert_sculpted_vehicle_mesh_invariants(&coupe, "npc_coupe", 1000, 5000);
    assert_sculpted_vehicle_mesh_invariants(&suv, "npc_suv", 1000, 5000);
    assert_ne!(lambo.get_indices().len(), mustang.get_indices().len());
    let lb: AxisAlignedBox3D = lambo.get_bounds();
    let mb: AxisAlignedBox3D = mustang.get_bounds();
    let sb: AxisAlignedBox3D = sedan.get_bounds();
    let cb: AxisAlignedBox3D = coupe.get_bounds();
    let ub: AxisAlignedBox3D = suv.get_bounds();
    let lambo_len: f32 = lb.get_max().get_z() - lb.get_min().get_z();
    let lambo_wid: f32 = lb.get_max().get_x() - lb.get_min().get_x();
    let lambo_hgt: f32 = lb.get_max().get_y() - lb.get_min().get_y();
    let mustang_len: f32 = mb.get_max().get_z() - mb.get_min().get_z();
    let mustang_wid: f32 = mb.get_max().get_x() - mb.get_min().get_x();
    let mustang_hgt: f32 = mb.get_max().get_y() - mb.get_min().get_y();
    assert!((4.80..=5.10).contains(&lambo_len), "lambo_len={lambo_len}");
    assert!((1.96..=2.24).contains(&lambo_wid), "lambo_wid={lambo_wid}");
    assert!((1.12..=1.26).contains(&lambo_hgt), "lambo_hgt={lambo_hgt}");
    assert!(
        (4.68..=4.96).contains(&mustang_len),
        "mustang_len={mustang_len}"
    );
    assert!(
        (1.82..=2.16).contains(&mustang_wid),
        "mustang_wid={mustang_wid}"
    );
    assert!(
        (1.33..=1.46).contains(&mustang_hgt),
        "mustang_hgt={mustang_hgt}"
    );
    assert!(
        mustang_hgt > lambo_hgt + 0.12,
        "mustang fastback height ({mustang_hgt}) must exceed low-slung lamborghini wedge ({lambo_hgt})"
    );
    assert!(
        ub.get_max().get_y() > sb.get_max().get_y() + 0.20,
        "npc SUV must be taller than npc sedan"
    );
    assert!(
        sb.get_max().get_y() > cb.get_max().get_y() + 0.08,
        "npc sedan must be taller than npc coupe"
    );
    let mut lambo_nose_max_y: f32 = 0.0;
    for vert in lambo.get_vertices().iter() {
        let p: Vec3 = vert.get_position();
        if p.get_z() < -2.15 && p.get_y() > lambo_nose_max_y {
            lambo_nose_max_y = p.get_y();
        }
    }
    assert!(
        lambo_nose_max_y > 0.25 && lambo_nose_max_y < 0.65,
        "lamborghini pointed nose height ({lambo_nose_max_y}) must stay low aerodynamic wedge"
    );
    let dispatched: Mesh3D = VehicleWheelLayout3D::build_sculpted_vehicle(
        SculptedVehicleKind::MustangS650,
        "",
        PbrMaterial::default(),
    );
    assert_eq!(dispatched.get_indices().len(), mustang.get_indices().len());
}

#[test]
fn game_engine3d_sculpted_supercars_exhaust_tips_and_wheel_clearance() {
    let lambo: Mesh3D = Mesh3D::aventador_svj(
        "exhaust_lambo",
        World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12),
    );
    let mustang: Mesh3D = Mesh3D::shelby_cobra(
        "exhaust_mustang",
        World3D::hero_vehicle_material(HeroVehicleStyle::ShelbyCobra),
    );
    let lambo_tips: [Vec3; 2] = lamborghini_exhaust_tips_local();
    assert!((lambo_tips[0].get_x() + 0.20).abs() < 0.005);
    assert!((lambo_tips[1].get_x() - 0.20).abs() < 0.005);
    assert!((lambo_tips[0].get_y() - 0.56).abs() < 0.005);
    assert!((lambo_tips[0].get_z() - 2.44).abs() < 0.005);
    for tip in lambo_tips.into_iter() {
        let nearest_sq: f32 = lambo
            .get_vertices()
            .iter()
            .map(|v: &Vertex3D| v.get_position().sub(tip).length_sq())
            .fold(f32::INFINITY, f32::min);
        assert!(
            nearest_sq.sqrt() <= 0.11,
            "lamborghini mesh must contain sculpted exhaust geometry at {tip:?} (nearest={})",
            nearest_sq.sqrt()
        );
    }
    let mustang_tips: [Vec3; 4] = mustang_s650_exhaust_tips_local();
    let expected_x: [f32; 4] = [-0.64, -0.46, 0.46, 0.64];
    for (idx, tip) in mustang_tips.into_iter().enumerate() {
        assert!((tip.get_x() - expected_x[idx]).abs() < 0.005);
        assert!((tip.get_y() - 0.31).abs() < 0.005);
        assert!((tip.get_z() - 2.42).abs() < 0.005);
        let nearest_sq: f32 = mustang
            .get_vertices()
            .iter()
            .map(|v: &Vertex3D| v.get_position().sub(tip).length_sq())
            .fold(f32::INFINITY, f32::min);
        assert!(
            nearest_sq.sqrt() <= 0.08,
            "mustang mesh must contain sculpted quad exhaust geometry at {tip:?} (nearest={})",
            nearest_sq.sqrt()
        );
    }
    for (label, mesh, front_z, rear_z, tire_r) in [
        ("lambo", &lambo, -1.39_f32, 1.39_f32, 0.35_f32),
        ("mustang", &mustang, -1.36_f32, 1.36_f32, 0.355_f32),
    ] {
        let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        let mut tire_min_y: f32 = f32::INFINITY;
        let mut body_clipped_tire: usize = 0;
        for (tri_idx, tri) in mesh.get_indices().iter().enumerate() {
            let slot: u16 = mesh.get_tri_materials()[tri_idx];
            if slot == 2 {
                for &vi in tri.iter() {
                    let y: f32 = verts[vi as usize].get_position().get_y();
                    if y < tire_min_y {
                        tire_min_y = y;
                    }
                }
            } else if slot == 0 {
                let c: Vec3 = verts[tri[0] as usize]
                    .get_position()
                    .add(verts[tri[1] as usize].get_position())
                    .add(verts[tri[2] as usize].get_position())
                    .scale(1.0 / 3.0);
                for axle_z in [front_z, rear_z] {
                    let dz: f32 = c.get_z() - axle_z;
                    let dy: f32 = c.get_y() - tire_r;
                    let rad_dist: f32 = (dz * dz + dy * dy).sqrt();
                    if c.get_x().abs() > 0.72 && rad_dist < tire_r * 0.88 {
                        body_clipped_tire += 1;
                    }
                }
            }
        }
        assert!(
            tire_min_y.abs() <= 0.015,
            "{label} tire tread must contact y=0 cleanly (tire_min_y={tire_min_y})"
        );
        assert_eq!(
            body_clipped_tire, 0,
            "{label} painted body shell clipped inside carved wheel wells ({body_clipped_tire} tris)"
        );
    }
}

#[test]
fn game_engine3d_wheelless_chassis_standalone_wheels_and_wheel_layouts() {
    let paint: PbrMaterial = World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12);
    let cases: [(&str, Mesh3D, Mesh3D, VehicleWheelLayout3D); 5] = [
        (
            "lamborghini",
            build_lamborghini_chassis_mesh("lambo_chassis", paint),
            build_lamborghini_wheel_mesh("lambo_wheel"),
            lamborghini_wheel_layout(),
        ),
        (
            "mustang_s650",
            build_mustang_s650_chassis_mesh("mustang_chassis", paint),
            build_mustang_s650_wheel_mesh("mustang_wheel"),
            mustang_s650_wheel_layout(),
        ),
        (
            "npc_sedan",
            build_npc_chassis_mesh(SculptedVehicleKind::NpcSedan, "sedan_chassis", paint),
            build_npc_wheel_mesh(SculptedVehicleKind::NpcSedan, "sedan_wheel"),
            npc_wheel_layout(SculptedVehicleKind::NpcSedan),
        ),
        (
            "npc_coupe",
            build_npc_chassis_mesh(SculptedVehicleKind::NpcCoupe, "coupe_chassis", paint),
            build_npc_wheel_mesh(SculptedVehicleKind::NpcCoupe, "coupe_wheel"),
            npc_wheel_layout(SculptedVehicleKind::NpcCoupe),
        ),
        (
            "npc_suv",
            build_npc_chassis_mesh(SculptedVehicleKind::NpcSuv, "suv_chassis", paint),
            build_npc_wheel_mesh(SculptedVehicleKind::NpcSuv, "suv_wheel"),
            npc_wheel_layout(SculptedVehicleKind::NpcSuv),
        ),
    ];
    for (label, chassis, wheel, layout) in cases.iter() {
        assert!(chassis.get_is_closed(), "{label} chassis must be closed");
        assert!(wheel.get_is_closed(), "{label} wheel must be closed");
        let tire_tris_on_chassis: usize = chassis
            .get_tri_materials()
            .iter()
            .filter(|slot: &&u16| **slot == 2)
            .count();
        assert_eq!(
            tire_tris_on_chassis, 0,
            "{label} wheel-less chassis must contain zero baked tire triangles"
        );
        let r: f32 = layout.get_wheel_radius_m();
        assert!(r > 0.25 && r < 0.50, "{label} wheel radius {r} invalid");
        for hub in [
            layout.get_front_left(),
            layout.get_front_right(),
            layout.get_rear_left(),
            layout.get_rear_right(),
        ] {
            assert!(
                (hub.get_y() - r).abs() < 0.002,
                "{label} hub Y ({}) must match wheel_radius_m ({r})",
                hub.get_y()
            );
        }
        assert!(layout.get_front_left().get_x() < 0.0 && layout.get_front_left().get_z() < 0.0);
        assert!(layout.get_front_right().get_x() > 0.0 && layout.get_front_right().get_z() < 0.0);
        assert!(layout.get_rear_left().get_x() < 0.0 && layout.get_rear_left().get_z() > 0.0);
        assert!(layout.get_rear_right().get_x() > 0.0 && layout.get_rear_right().get_z() > 0.0);
        let wb: AxisAlignedBox3D = wheel.get_bounds();
        assert!(
            (wb.get_max().get_y() - r).abs() <= 0.015 && (wb.get_min().get_y() + r).abs() <= 0.015,
            "{label} standalone wheel must be centered vertically at 0 with radius {r} (bounds={wb:?})"
        );
        assert!(
            (wb.get_max().get_z() - r).abs() <= 0.015 && (wb.get_min().get_z() + r).abs() <= 0.015,
            "{label} standalone wheel must be centered longitudinally at 0 with radius {r} (bounds={wb:?})"
        );
        assert!(
            (wb.get_max().get_x() + wb.get_min().get_x()).abs() <= 0.01,
            "{label} standalone wheel must be centered laterally along X axle (bounds={wb:?})"
        );
        assert!(
            wheel.get_indices().len() >= 250 && wheel.get_indices().len() <= 2200,
            "{label} standalone wheel tri count {} out of expected range",
            wheel.get_indices().len()
        );
        assert!(
            wheel.get_sub_materials().len() >= 5,
            "{label} standalone wheel must have 5 contrasting sub-materials"
        );
        let zero_slot_tris: usize = wheel
            .get_tri_materials()
            .iter()
            .filter(|slot: &&u16| **slot == 0)
            .count();
        assert_eq!(
            zero_slot_tris, 0,
            "{label} standalone wheel should bind all triangles to dedicated wheel sub-materials"
        );
    }
}

#[test]
fn game3d_photorealistic_volumetric_exhaust_pipes_backfire_and_glow_light() {
    assert_eq!(
        World3D::hero_exhaust_tips_local(HeroVehicleStyle::AventadorV12).len(),
        2
    );
    assert_eq!(
        World3D::hero_exhaust_tips_local(HeroVehicleStyle::ShelbyCobra).len(),
        4
    );
    assert_eq!(
        World3D::hero_exhaust_tips_local(HeroVehicleStyle::AventadorV12),
        &LAMBORGHINI_EXHAUST_TIPS_LOCAL
    );
    assert_eq!(
        World3D::hero_exhaust_tips_local(HeroVehicleStyle::ShelbyCobra),
        &MUSTANG_S650_EXHAUST_TIPS_LOCAL
    );
    let actions: ActionMap = ActionMap::default();
    let mut world: World3D = World3D::create_open_world_city();
    let idle_input: InputState = InputState::new();
    for _ in 0..24_usize {
        world.step_simulation(1.0 / 60.0, &idle_input, &actions);
    }
    assert_eq!(world.active_exhaust_flame_count(), 0);
    assert_eq!(world.exhaust_glow_light_intensity(), 0.0);
    assert!(
        world.get_niagara().get_active_count() > 0,
        "idle supercar must emit subtle warm translucent exhaust vapor"
    );
    let mut boost_input: InputState = InputState::new();
    boost_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    for _ in 0..45_usize {
        world.step_simulation(1.0 / 60.0, &boost_input, &actions);
    }
    assert_eq!(
        world.active_exhaust_flame_count(),
        6,
        "Lamborghini twin pipes must render 2x3=6 layered volumetric flame cones"
    );
    assert!(
        world.exhaust_glow_light_intensity() > 2.5,
        "boost afterburner must power dynamic rear exhaust glow light (got {:.2})",
        world.exhaust_glow_light_intensity()
    );
    assert!(
        world.get_niagara().get_active_count() >= 12,
        "boost afterburner must emit multi-stage sparks, embers, and shimmer smoke"
    );
    let car_idx: usize = world.vehicle_index().unwrap();
    let car_tr: Transform3D = world.get_objects()[car_idx].get_transform();
    let lambo_tip0_world: Vec3 = car_tr.transform_point(Vec3::new(
        LAMBORGHINI_EXHAUST_TIPS_LOCAL[0][0],
        LAMBORGHINI_EXHAUST_TIPS_LOCAL[0][1],
        LAMBORGHINI_EXHAUST_TIPS_LOCAL[0][2],
    ));
    let flame0_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name().as_str() == "exhaust_flame_0")
        .unwrap();
    let flame0_pos: Vec3 = world.get_objects()[flame0_idx]
        .get_transform()
        .get_position();
    assert!(
        flame0_pos.sub(lambo_tip0_world).length() < 0.02,
        "volumetric flame cone must lock with zero gap onto Lamborghini pipe tip"
    );
    assert!(world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra));
    for _ in 0..8_usize {
        world.step_simulation(1.0 / 60.0, &boost_input, &actions);
    }
    assert_eq!(
        world.active_exhaust_flame_count(),
        12,
        "Mustang S650 quad outboard pipes must render 4x3=12 layered volumetric flame cones"
    );
    let mut saw_backfire: bool = false;
    for _ in 0..10_usize {
        world.step_simulation(1.0 / 60.0, &idle_input, &actions);
        if world.player_backfire_active() {
            saw_backfire = true;
        }
    }
    assert!(
        saw_backfire,
        "releasing Shift and throttle at high speed must trigger crisp exhaust backfire burst"
    );
}

#[test]
fn game3d_npc_thirty_second_soak_zero_head_on_deadlocks_zero_wall_stuck() {
    let mut world: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let idle_input: InputState = InputState::new();
    let car_idx: usize = world.vehicle_index().unwrap();
    assert!(world.teleport_object(
        car_idx,
        Transform3D::new(Vec3::new(-98.0, 0.0, -98.0), 0.0, Vec3::splat(1.1)),
    ));
    let npc0_obj: usize = world.traffic_vehicle_object_index(0).unwrap();
    let npc2_obj: usize = world.traffic_vehicle_object_index(2).unwrap();
    let npc4_obj: usize = world.traffic_vehicle_object_index(4).unwrap();
    let npc5_obj: usize = world.traffic_vehicle_object_index(5).unwrap();
    let place_npc: fn(&mut World3D, usize, Vec3, f32) =
        |w: &mut World3D, obj_i: usize, pos: Vec3, yaw: f32| {
            let mesh_i: usize = w.get_objects()[obj_i].get_mesh_id();
            let lb: AxisAlignedBox3D = w.get_mesh_library()[mesh_i]
                .get_levels()
                .first()
                .unwrap()
                .get_bounds();
            let tr: Transform3D = Transform3D::new(pos, yaw, Vec3::splat(1.04));
            let wb: AxisAlignedBox3D = tr.transform_bounds(lb);
            if let Some(o) = w.get_mut_objects().get_mut(obj_i) {
                o.set_transform(tr);
                o.set_world_bounds(wb);
            }
        };
    place_npc(&mut world, npc0_obj, Vec3::new(-5.6, 0.0, -52.0), PI);
    place_npc(&mut world, npc2_obj, Vec3::new(-5.6, 0.0, -24.0), 0.0);
    let tower_pos: Vec3 = world
        .get_objects()
        .iter()
        .find(|o: &&SceneObject3D| o.get_name().as_str() == "landmark_tower_4")
        .unwrap()
        .get_transform()
        .get_position();
    place_npc(
        &mut world,
        npc4_obj,
        Vec3::new(tower_pos.get_x() - 12.2, 0.0, tower_pos.get_z()),
        -FRAC_PI_2,
    );
    place_npc(
        &mut world,
        npc5_obj,
        Vec3::new(tower_pos.get_x() + 12.2, 0.0, tower_pos.get_z()),
        FRAC_PI_2,
    );
    let npc_count: usize = world.traffic_vehicle_count();
    assert_eq!(npc_count, 8);
    let mut prev_pos: Vec<Vec3> = Vec::with_capacity(npc_count);
    let mut window_anchor: Vec<Vec3> = Vec::with_capacity(npc_count);
    let mut total_travel: Vec<f32> = vec![0.0; npc_count];
    for slot in 0..npc_count {
        let oi: usize = world.traffic_vehicle_object_index(slot).unwrap();
        let p: Vec3 = world.get_objects()[oi].get_transform().get_position();
        prev_pos.push(p);
        window_anchor.push(p);
    }
    let mut head_on_passed: bool = false;
    let mut stuck_windows: usize = 0;
    for tick in 0..1_800_usize {
        world.step_simulation(1.0 / 60.0, &idle_input, &actions);
        let z0: f32 = world.get_objects()[npc0_obj]
            .get_transform()
            .get_position()
            .get_z();
        let z2: f32 = world.get_objects()[npc2_obj]
            .get_transform()
            .get_position()
            .get_z();
        if z0 > z2 + 4.0 {
            head_on_passed = true;
        }
        for slot in 0..npc_count {
            let oi: usize = world.traffic_vehicle_object_index(slot).unwrap();
            let obj: &SceneObject3D = &world.get_objects()[oi];
            assert_eq!(
                obj.get_teleport_epoch(),
                0,
                "NPC slot {slot} must never teleport during 30s soak"
            );
            let p: Vec3 = obj.get_transform().get_position();
            let step_d: f32 = Vec3::new(
                p.get_x() - prev_pos[slot].get_x(),
                0.0,
                p.get_z() - prev_pos[slot].get_z(),
            )
            .length();
            assert!(
                step_d < 2.0,
                "NPC slot {slot} jumped discontinuously ({step_d:.2}m) at tick {tick}"
            );
            total_travel[slot] += step_d;
            prev_pos[slot] = p;
            if tick % 360 == 359 {
                let net_disp: f32 = Vec3::new(
                    p.get_x() - window_anchor[slot].get_x(),
                    0.0,
                    p.get_z() - window_anchor[slot].get_z(),
                )
                .length();
                if net_disp < 3.5 {
                    stuck_windows += 1;
                }
                window_anchor[slot] = p;
            }
        }
    }
    assert!(
        head_on_passed,
        "head-on oncoming NPC pair must pass each other cleanly with zero mutual deadlock"
    );
    assert_eq!(
        stuck_windows, 0,
        "all 8 NPCs must remain continuously unstuck across every 6s window of the 30s soak"
    );
    for (slot, &dist) in total_travel.iter().enumerate() {
        assert!(
            dist >= 80.0,
            "NPC slot {slot} must travel >= 80m during 30s soak (traveled {dist:.1}m)"
        );
    }
}

#[test]
fn game3d_rotating_and_steering_wheels_player_and_npcs() {
    let mut world: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let car_idx: usize = world.vehicle_index().unwrap();
    let p_wheels: [Option<usize>; 4] = world.player_wheel_object_indices();
    for (w_i, slot) in p_wheels.into_iter().enumerate() {
        assert!(slot.is_some(), "player wheel {w_i} must be mounted");
    }
    let start_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    let mut drive_fwd: InputState = InputState::new();
    drive_fwd.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..60_usize {
        world.step_simulation(1.0 / 60.0, &drive_fwd, &actions);
    }
    let end_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    let dist_fwd: f32 = start_pos.sub(end_pos).length();
    let spin_after_fwd: f32 = world.player_wheel_spin_rad();
    let expected_spin: f32 = -(dist_fwd / (0.35 * 1.1));
    assert!(
        spin_after_fwd < -10.0,
        "driving forward must spin player wheels negatively so top rolls forward (got {spin_after_fwd:.2})"
    );
    assert!(
        (spin_after_fwd - expected_spin).abs() < expected_spin.abs() * 0.12 + 1.5,
        "wheel spin ({spin_after_fwd:.2}) must match physical -distance/radius ({expected_spin:.2})"
    );
    for slot in 0..world.traffic_vehicle_count() {
        let npc_spin: f32 = world.traffic_vehicle_wheel_spin_rad(slot).unwrap();
        assert!(
            npc_spin.abs() > 2.0,
            "NPC slot {slot} wheels must spin continuously as it drives (got {npc_spin:.2})"
        );
        let npc_wheels: [Option<usize>; 4] =
            world.traffic_vehicle_wheel_object_indices(slot).unwrap();
        assert!(npc_wheels.into_iter().all(|w: Option<usize>| w.is_some()));
    }
    let mut steer_left: InputState = drive_fwd;
    steer_left.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
    ));
    for _ in 0..20_usize {
        world.step_simulation(1.0 / 60.0, &steer_left, &actions);
    }
    let left_steer: f32 = world.player_front_steer_rad();
    assert!(
        left_steer > 0.25,
        "steering left must visibly angle front wheels left (got {left_steer:.3})"
    );
    let fl_tr: Transform3D = world.get_objects()[p_wheels[0].unwrap()].get_transform();
    let rl_tr: Transform3D = world.get_objects()[p_wheels[2].unwrap()].get_transform();
    let fl_axle: Vec3 = fl_tr.get_rotation().rotate_vec3(Vec3::new(1.0, 0.0, 0.0));
    let rl_axle: Vec3 = rl_tr.get_rotation().rotate_vec3(Vec3::new(1.0, 0.0, 0.0));
    assert!(
        fl_axle.get_y().abs() < 1e-4 && rl_axle.get_y().abs() < 1e-4,
        "wheel spin axles must stay strictly horizontal with zero wobble"
    );
    assert!(
        fl_axle.dot(rl_axle) < 0.98,
        "front wheel steering axle must visibly diverge from straight rear wheel axle (dot={:.4})",
        fl_axle.dot(rl_axle)
    );
    let mut steer_right: InputState = drive_fwd;
    steer_right.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    for _ in 0..24_usize {
        world.step_simulation(1.0 / 60.0, &steer_right, &actions);
    }
    assert!(
        world.player_front_steer_rad() < -0.25,
        "steering right must visibly angle front wheels right (got {:.3})",
        world.player_front_steer_rad()
    );
    assert!(world.reset_player_vehicle());
    let mut rev_input: InputState = InputState::new();
    rev_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('s'), Modifiers::default(), false),
    ));
    for _ in 0..50_usize {
        world.step_simulation(1.0 / 60.0, &rev_input, &actions);
    }
    assert!(
        world.player_wheel_spin_rad() > 5.0,
        "reversing must spin wheels in positive reverse direction (got {:.2})",
        world.player_wheel_spin_rad()
    );
    let before_wheel_mesh: usize = world.get_objects()[p_wheels[0].unwrap()].get_mesh_id();
    assert!(world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra));
    let after_wheel_mesh: usize = world.get_objects()[p_wheels[0].unwrap()].get_mesh_id();
    assert_ne!(
        before_wheel_mesh, after_wheel_mesh,
        "switching supercar must swap mounted rotating wheel meshes too"
    );
}

#[test]
fn game3d_car_and_city_cameras_plus_time_and_weather_state_machine() {
    let mut world: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let idle: InputState = InputState::new();
    assert_eq!(world.active_camera_mode(), CameraMode3D::Chase);
    let expected_car_cycle: [CameraMode3D; 5] = [
        CameraMode3D::Hood,
        CameraMode3D::Cockpit,
        CameraMode3D::Orbit,
        CameraMode3D::Aerial,
        CameraMode3D::Chase,
    ];
    let mut prev_eye: Vec3 = world.get_camera().get_position();
    for expected in expected_car_cycle {
        let actual: CameraMode3D = world.cycle_car_camera_mode();
        assert_eq!(actual, expected);
        for _ in 0..4_usize {
            world.step_simulation(1.0 / 60.0, &idle, &actions);
        }
        let eye: Vec3 = world.get_camera().get_position();
        assert!(eye.sub(prev_eye).length() > 0.25);
        prev_eye = eye;
    }
    let expected_city_cycle: [CameraMode3D; 5] = [
        CameraMode3D::CitySkylinePanorama,
        CameraMode3D::CityRiverfrontBridge,
        CameraMode3D::CityDowntownIntersection,
        CameraMode3D::CityAerialDroneOrbit,
        CameraMode3D::Chase,
    ];
    for expected in expected_city_cycle {
        let actual: CameraMode3D = world.cycle_city_camera_mode();
        assert_eq!(actual, expected);
        for _ in 0..4_usize {
            world.step_simulation(1.0 / 60.0, &idle, &actions);
        }
        let eye: Vec3 = world.get_camera().get_position();
        assert!(eye.sub(prev_eye).length() > 1.0);
        prev_eye = eye;
    }
    let initial_tod: TimeOfDayPreset3D = world.time_of_day_preset();
    assert_eq!(initial_tod, TimeOfDayPreset3D::GoldenSunset);
    let next_midnight: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    assert_eq!(next_midnight, TimeOfDayPreset3D::NeonMidnight);
    let midnight_headlight: f32 = world.get_spot_lights()[0].get_intensity();
    let next_sunrise: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    assert_eq!(next_sunrise, TimeOfDayPreset3D::MorningSunrise);
    let next_noon: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    assert_eq!(next_noon, TimeOfDayPreset3D::BrightNoon);
    let noon_headlight: f32 = world.get_spot_lights()[0].get_intensity();
    assert!(
        midnight_headlight > noon_headlight * 3.0,
        "Neon Midnight headlights ({midnight_headlight:.2}) must blaze brighter than Bright Noon ({noon_headlight:.2})"
    );
    assert_eq!(
        world.cycle_time_of_day_preset(),
        TimeOfDayPreset3D::GoldenSunset
    );
    assert_eq!(world.weather_preset(), WeatherPreset3D::ClearSunny);
    assert!(!world.is_wet_asphalt());
    let fog_clear: f32 = world.effective_fog_density(true);
    assert_eq!(world.cycle_weather_preset(), WeatherPreset3D::PartlyCloudy);
    let fog_cloudy: f32 = world.effective_fog_density(true);
    assert_eq!(world.cycle_weather_preset(), WeatherPreset3D::MistyFog);
    let fog_mist: f32 = world.effective_fog_density(true);
    assert!(world.is_wet_asphalt());
    assert_eq!(world.cycle_weather_preset(), WeatherPreset3D::Rainstorm);
    let fog_rain: f32 = world.effective_fog_density(true);
    assert!(world.is_wet_asphalt());
    assert!(fog_clear < fog_cloudy && fog_cloudy < fog_rain && fog_rain < fog_mist);
    for _ in 0..12_usize {
        world.step_simulation(1.0 / 60.0, &idle, &actions);
    }
    assert!(
        world.get_niagara().get_active_count() >= 8,
        "Rainstorm weather must continuously emit live diagonal rain streaks"
    );
    assert_eq!(world.cycle_weather_preset(), WeatherPreset3D::ClearSunny);
}

#[test]
fn game_engine3d_city_eco_perimeter_furniture_river_and_botanical_inventory() {
    let world: World3D = World3D::create_open_world_city();
    let eco: &CityEcosystemState3D = world.get_city_ecosystem();
    assert!(eco.get_populated());
    let summary: CityEcosystemSummary3D = eco.get_summary();
    assert!(
        summary.get_perimeter_building_count() >= 55,
        "expected >=55 dense perimeter skyline buildings, got {}",
        summary.get_perimeter_building_count()
    );
    assert!(
        summary.get_coastal_hill_count() >= 8,
        "expected >=8 rolling coastal horizon hills, got {}",
        summary.get_coastal_hill_count()
    );
    assert!(
        summary.get_traffic_light_count() >= 7,
        "expected >=7 animated traffic lights, got {}",
        summary.get_traffic_light_count()
    );
    assert_eq!(summary.get_directional_gantry_count(), 3);
    assert!(
        summary.get_roadside_sign_count() >= 14,
        "expected >=14 roadside traffic/wayfinding signs, got {}",
        summary.get_roadside_sign_count()
    );
    assert!(
        summary.get_street_furniture_count() >= 55,
        "expected >=55 urban street furniture pieces, got {}",
        summary.get_street_furniture_count()
    );
    assert!(
        summary.get_cumulus_cloud_count() >= 18,
        "expected >=18 volumetric cumulus clouds, got {}",
        summary.get_cumulus_cloud_count()
    );
    assert!(
        summary.get_flocking_bird_count() >= 14,
        "expected >=14 BoidsFlockSolver birds, got {}",
        summary.get_flocking_bird_count()
    );
    assert!(
        summary.get_river_structure_count() >= 25,
        "expected >=25 river bridges and embankments, got {}",
        summary.get_river_structure_count()
    );
    assert!(
        summary.get_river_water_ribbon_count() >= 10,
        "expected >=10 river water surface ribbons, got {}",
        summary.get_river_water_ribbon_count()
    );
    assert!(
        summary.get_distinct_tree_species_count() >= 6,
        "expected >=6 distinct tree species, got {}",
        summary.get_distinct_tree_species_count()
    );
    assert!(
        summary.get_tree_count() >= 45,
        "expected >=45 multi-species trees, got {}",
        summary.get_tree_count()
    );
    assert!(
        summary.get_shrub_and_hedge_count() >= 18,
        "expected >=18 shrubs and boxwood hedges, got {}",
        summary.get_shrub_and_hedge_count()
    );
    assert!(
        summary.get_flowerbed_count() >= 10,
        "expected >=10 flowerbeds, got {}",
        summary.get_flowerbed_count()
    );
    assert!(
        summary.get_ground_flora_and_boulder_count() >= 30,
        "expected >=30 reeds, river boulders, and grass clumps, got {}",
        summary.get_ground_flora_and_boulder_count()
    );
    let mut min_perim_x: f32 = f32::INFINITY;
    let mut max_perim_x: f32 = f32::NEG_INFINITY;
    let mut min_perim_z: f32 = f32::INFINITY;
    let mut max_perim_z: f32 = f32::NEG_INFINITY;
    let mut oak_n: usize = 0;
    let mut cypress_n: usize = 0;
    let mut willow_n: usize = 0;
    let mut cherry_n: usize = 0;
    let mut pine_n: usize = 0;
    let mut palm_n: usize = 0;
    let mut bin_n: usize = 0;
    let mut bench_n: usize = 0;
    let mut bollard_n: usize = 0;
    let mut hydrant_n: usize = 0;
    let mut shelter_n: usize = 0;
    for obj in world.get_objects().iter() {
        let name: &str = obj.get_name().as_str();
        let pos: Vec3 = obj.get_transform().get_position();
        if name.starts_with("eco_perimeter_bldg_") {
            min_perim_x = min_perim_x.min(pos.get_x());
            max_perim_x = max_perim_x.max(pos.get_x());
            min_perim_z = min_perim_z.min(pos.get_z());
            max_perim_z = max_perim_z.max(pos.get_z());
        } else if name.starts_with("eco_tree_oak_") {
            oak_n += 1;
        } else if name.starts_with("eco_tree_cypress_") {
            cypress_n += 1;
        } else if name.starts_with("eco_tree_willow_") {
            willow_n += 1;
        } else if name.starts_with("eco_tree_cherry_") {
            cherry_n += 1;
        } else if name.starts_with("eco_tree_pine_") {
            pine_n += 1;
        } else if name.starts_with("palm_") {
            palm_n += 1;
        } else if name.starts_with("eco_trash_bin_") {
            bin_n += 1;
        } else if name.starts_with("eco_park_bench_") {
            bench_n += 1;
        } else if name.starts_with("eco_bollard_") {
            bollard_n += 1;
        } else if name.starts_with("eco_fire_hydrant_") {
            hydrant_n += 1;
        } else if name.starts_with("eco_bus_shelter_") {
            shelter_n += 1;
        }
    }
    assert!(min_perim_x <= -135.0);
    assert!(max_perim_x >= 110.0);
    assert!(min_perim_z <= -285.0);
    assert!(max_perim_z >= 285.0);
    assert!(
        oak_n >= 8
            && cypress_n >= 8
            && willow_n >= 8
            && cherry_n >= 6
            && pine_n >= 8
            && palm_n >= 6,
        "species counts: oak={oak_n}, cypress={cypress_n}, willow={willow_n}, cherry={cherry_n}, pine={pine_n}, palm={palm_n}"
    );
    assert!(
        bin_n >= 10 && bench_n >= 10 && bollard_n >= 10 && hydrant_n >= 6 && shelter_n >= 4,
        "furniture counts: bin={bin_n}, bench={bench_n}, bollard={bollard_n}, hydrant={hydrant_n}, shelter={shelter_n}"
    );
}

#[test]
fn game_engine3d_city_eco_live_animation_traffic_clouds_birds_reeds_and_river() {
    let mut world: World3D = World3D::create_open_world_city();
    let first_signal: TrafficSignalUnit3D = world.get_city_ecosystem().get_traffic_signals()[0];
    let first_cloud_idx: usize = world.get_city_ecosystem().get_clouds()[0].get_object_index();
    let first_bird: FlockingBirdInstance3D = world.get_city_ecosystem().get_birds()[0];
    let first_reed_idx: usize =
        world.get_city_ecosystem().get_wind_sway_props()[0].get_object_index();
    let init_cloud_pos: Vec3 = world.get_objects()[first_cloud_idx]
        .get_transform()
        .get_position();
    let init_bird_pos: Vec3 = world.get_objects()[first_bird.get_body_obj_idx()]
        .get_transform()
        .get_position();
    let init_reed_pos: Vec3 = world.get_objects()[first_reed_idx]
        .get_transform()
        .get_position();
    let init_reed_rot: Quat = world.get_objects()[first_reed_idx]
        .get_transform()
        .get_rotation();
    let mut saw_green: bool = false;
    let mut saw_amber: bool = false;
    let mut saw_red: bool = false;
    let mut min_wing_dot: f32 = 1.0;
    let mut max_wing_dot: f32 = -1.0;
    let mut reed_rot_delta: f32 = 0.0;
    let mut sim_t: f32 = 0.0;
    for _ in 0..85_usize {
        sim_t += 0.2;
        step_city_ecosystem(&mut world, 0.05, sim_t);
        let phase: TrafficLightPhase3D =
            world.get_city_ecosystem().get_traffic_signals()[0].get_active_phase();
        let red_em: f32 = world.get_objects()[first_signal.get_red_obj_idx()]
            .get_material()
            .get_emissive()
            .length();
        let amber_em: f32 = world.get_objects()[first_signal.get_amber_obj_idx()]
            .get_material()
            .get_emissive()
            .length();
        let green_em: f32 = world.get_objects()[first_signal.get_green_obj_idx()]
            .get_material()
            .get_emissive()
            .length();
        match phase {
            TrafficLightPhase3D::Green => {
                saw_green = true;
                assert!(green_em > 1.0 && red_em < 0.05 && amber_em < 0.05);
            }
            TrafficLightPhase3D::Amber => {
                saw_amber = true;
                assert!(amber_em > 1.0 && red_em < 0.05 && green_em < 0.05);
            }
            TrafficLightPhase3D::Red => {
                saw_red = true;
                assert!(red_em > 1.0 && amber_em < 0.05 && green_em < 0.05);
            }
        }
        let body_q: Quat = world.get_objects()[first_bird.get_body_obj_idx()]
            .get_transform()
            .get_rotation();
        let wing_l_q: Quat = world.get_objects()[first_bird.get_left_wing_obj_idx()]
            .get_transform()
            .get_rotation();
        let body_up: Vec3 = body_q.rotate_vec3(Vec3::new(0.0, 1.0, 0.0));
        let wing_dir: Vec3 = wing_l_q.rotate_vec3(Vec3::new(-1.0, 0.0, 0.0));
        let flap_proj: f32 = wing_dir.dot(body_up);
        min_wing_dot = min_wing_dot.min(flap_proj);
        max_wing_dot = max_wing_dot.max(flap_proj);
        let reed_q: Quat = world.get_objects()[first_reed_idx]
            .get_transform()
            .get_rotation();
        let reed_diff: f32 = (reed_q.get_x() - init_reed_rot.get_x()).abs()
            + (reed_q.get_z() - init_reed_rot.get_z()).abs();
        reed_rot_delta = reed_rot_delta.max(reed_diff);
    }
    assert!(saw_green && saw_amber && saw_red);
    assert!(
        max_wing_dot - min_wing_dot > 0.35,
        "bird wings must actively flap across ticks (span={:.3})",
        max_wing_dot - min_wing_dot
    );
    assert!(reed_rot_delta > 0.02);
    let end_cloud_pos: Vec3 = world.get_objects()[first_cloud_idx]
        .get_transform()
        .get_position();
    assert!(end_cloud_pos.sub(init_cloud_pos).length() > 4.0);
    assert!(
        end_cloud_pos.get_x() >= CITY_GROUND_X_MIN && end_cloud_pos.get_x() <= CITY_GROUND_X_MAX
    );
    let end_bird_pos: Vec3 = world.get_objects()[first_bird.get_body_obj_idx()]
        .get_transform()
        .get_position();
    assert!(end_bird_pos.sub(init_bird_pos).length() > 8.0);
    assert!(end_bird_pos.get_y() >= 20.0 && end_bird_pos.get_y() <= 48.0);
    let end_reed_pos: Vec3 = world.get_objects()[first_reed_idx]
        .get_transform()
        .get_position();
    assert!(end_reed_pos.sub(init_reed_pos).length() < 1.0e-4);
}

#[test]
fn game_engine3d_city_eco_solid_colliders_on_furniture_bridges_and_perimeter_buildings() {
    let world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_local_bounds: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    for &bz in RIVER_ROAD_BRIDGE_Z.iter() {
        let rcx: f32 = river_center_x(bz);
        for step in -2..=2_i32 {
            let probe_x: f32 = rcx + (step as f32) * 3.2;
            let bridge_tr: Transform3D =
                Transform3D::new(Vec3::new(probe_x, 0.0, bz), FRAC_PI_2, Vec3::splat(1.1));
            let bridge_obb: OrientedBox3D = bridge_tr.to_oriented_box(car_local_bounds);
            assert!(
                world
                    .mesh_oriented_box_collision(bridge_obb, Some(car_idx))
                    .is_none(),
                "road bridge deck at z={bz} must stay drivable and obstacle-free at x={probe_x:.2}"
            );
        }
    }
    let prefixes: [&str; 3] = [
        "eco_bus_shelter_",
        "eco_river_bridge_0_0",
        "eco_perimeter_bldg_0",
    ];
    for prefix in prefixes.iter() {
        let obj_idx: usize = world
            .get_objects()
            .iter()
            .position(|obj: &SceneObject3D| obj.get_name().starts_with(prefix))
            .unwrap();
        let obj: &SceneObject3D = &world.get_objects()[obj_idx];
        assert!(obj.get_solid_collider());
        let bounds: AxisAlignedBox3D = obj.get_world_bounds();
        let center: Vec3 = bounds.get_min().add(bounds.get_max()).scale(0.5);
        let probe_tr: Transform3D = Transform3D::new(
            Vec3::new(center.get_x(), 0.25, center.get_z()),
            0.0,
            Vec3::splat(1.1),
        );
        let hit: Option<MeshCollisionHit3D> = world
            .mesh_oriented_box_collision(probe_tr.to_oriented_box(car_local_bounds), Some(car_idx));
        assert!(
            hit.is_some(),
            "solid collider `{}` must block overlapping vehicle OBB",
            obj.get_name()
        );
    }
}

#[test]
fn game_engine3d_pbr_six_backend_surface_materials_and_sky_clouds_parity() {
    let modes: [(SurfaceDetailMode, u8); 5] = [
        (SurfaceDetailMode::MasonryBrick, 4),
        (SurfaceDetailMode::StoneCobble, 5),
        (SurfaceDetailMode::OrganicFoliage, 6),
        (SurfaceDetailMode::VolumetricCloud, 7),
        (SurfaceDetailMode::RiverWater, 8),
    ];
    for &(mode, tag) in modes.iter() {
        assert_eq!(surface_detail_to_u8(mode), tag);
        assert_eq!(u8_to_surface_detail(tag), mode);
    }
    let glsl_shared: &str = include_str!("../../src/platform/backend/const.rs");
    for &(label, alias_src) in [
        ("WebGL2", include_str!("../../src/platform/web/fn.rs")),
        ("LinuxGLES3", include_str!("../../src/platform/linux/fn.rs")),
        (
            "AndroidGLES3",
            include_str!("../../src/platform/android/const.rs"),
        ),
    ]
    .iter()
    {
        assert!(
            alias_src.contains("GLSL_ES3_SCENE_3D_MESH_FRAG"),
            "{label} must bind canonical GLSL_ES3_SCENE_3D_MESH_FRAG"
        );
    }
    let backend_shaders: [(&str, &str); 3] = [
        ("Metal", include_str!("../../src/render/gpu/const.rs")),
        ("GlslEs300Shared", glsl_shared),
        (
            "WindowsD3D11",
            include_str!("../../src/platform/windows/const.rs"),
        ),
    ];
    for &(label, src) in backend_shaders.iter() {
        assert!(
            src.contains("d_river") && src.contains("bridge_deck"),
            "{label} mesh shader missing winding river & bridge deck PBR logic"
        );
        assert!(
            src.contains("detail_mode > 7.5") && src.contains("detail_mode > 6.5"),
            "{label} mesh shader missing VolumetricCloud & RiverWater PBR modes"
        );
        assert!(
            src.contains("detail_mode > 4.5") && src.contains("detail_mode > 5.5"),
            "{label} mesh shader missing StoneCobble & OrganicFoliage PBR modes"
        );
        assert!(
            src.contains("detail_mode > 3.5"),
            "{label} mesh shader missing MasonryBrick PBR mode"
        );
        assert!(
            src.contains("slab_joint") && src.contains("curb_joint"),
            "{label} mesh shader missing procedural sidewalk paving slab & granite curb PBR"
        );
        assert!(
            src.contains("cloud_top") && src.contains("cloud_shadow"),
            "{label} sky shader missing volumetric cumulus & cirrus cloud layers"
        );
    }
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let rgba: &[u8] = renderer.render_world_rgba(&mut world, 240, 135, &quality);
    assert_eq!(rgba.len(), 240 * 135 * 4);
    let first_r: u8 = rgba[0];
    let first_g: u8 = rgba[1];
    let first_b: u8 = rgba[2];
    let mut distinct_pixels: usize = 0;
    for chunk in rgba.as_chunks::<4>().0 {
        if chunk[0] != first_r || chunk[1] != first_g || chunk[2] != first_b {
            distinct_pixels += 1;
        }
    }
    assert!(distinct_pixels > 5000);
}

#[test]
fn game3d_v057_integrated_wheelless_chassis_rotating_wheels_and_weather_city_eco() {
    let lambo_tips: [Vec3; 2] = lamborghini_exhaust_tips_local();
    for (idx, tip) in lambo_tips.iter().enumerate() {
        assert_eq!(
            [tip.get_x(), tip.get_y(), tip.get_z()],
            LAMBORGHINI_EXHAUST_TIPS_LOCAL[idx]
        );
    }
    let mustang_tips: [Vec3; 4] = mustang_s650_exhaust_tips_local();
    for (idx, tip) in mustang_tips.iter().enumerate() {
        assert_eq!(
            [tip.get_x(), tip.get_y(), tip.get_z()],
            MUSTANG_S650_EXHAUST_TIPS_LOCAL[idx]
        );
    }
    let mut world: World3D = World3D::create_open_world_city();
    let full_lambo: Mesh3D = Mesh3D::lamborghini_revuelto(
        "cmp_full_lambo",
        World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12),
    );
    let full_mustang: Mesh3D = Mesh3D::mustang_s650(
        "cmp_full_mustang",
        World3D::hero_vehicle_material(HeroVehicleStyle::ShelbyCobra),
    );
    let car_idx: usize = world.vehicle_index().expect("player vehicle");
    let lambo_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let lambo_mesh: &Mesh3D = &world.get_mesh_library()[lambo_mesh_id].get_levels()[0];
    assert!(
        lambo_mesh.get_indices().len() < full_lambo.get_indices().len(),
        "open-world player Lamborghini must use wheel-less chassis"
    );
    assert!(
        lambo_mesh.get_bounds().get_min().get_y() > 0.04,
        "wheel-less Lamborghini chassis must clear ground for standalone wheels"
    );
    let p_wheels: [Option<usize>; 4] = world.player_wheel_object_indices();
    for (w_i, slot) in p_wheels.into_iter().enumerate() {
        let w_obj: &SceneObject3D = &world.get_objects()[slot.expect("player wheel")];
        let min_y: f32 = w_obj.get_world_bounds().get_min().get_y();
        assert!(
            min_y.abs() <= 0.03,
            "player Lamborghini wheel {w_i} must rest cleanly on ground (min_y={min_y:.4})"
        );
    }
    assert!(world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra));
    let mustang_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let mustang_mesh: &Mesh3D = &world.get_mesh_library()[mustang_mesh_id].get_levels()[0];
    assert!(
        mustang_mesh.get_indices().len() < full_mustang.get_indices().len(),
        "switched open-world Mustang S650 must use wheel-less chassis"
    );
    for (w_i, slot) in p_wheels.into_iter().enumerate() {
        let w_obj: &SceneObject3D = &world.get_objects()[slot.expect("mustang wheel")];
        let min_y: f32 = w_obj.get_world_bounds().get_min().get_y();
        assert!(
            min_y.abs() <= 0.03,
            "player Mustang S650 wheel {w_i} must rest cleanly on ground (min_y={min_y:.4})"
        );
    }
    for npc_slot in 0..world.traffic_vehicle_count() {
        let npc_obj_idx: usize = world.traffic_vehicle_object_index(npc_slot).unwrap();
        let npc_mesh_id: usize = world.get_objects()[npc_obj_idx].get_mesh_id();
        let npc_mesh: &Mesh3D = &world.get_mesh_library()[npc_mesh_id].get_levels()[0];
        assert!(
            npc_mesh.get_bounds().get_min().get_y() > 0.04,
            "NPC {npc_slot} must use wheel-less sculpted chassis"
        );
        let npc_wheels: [Option<usize>; 4] = world
            .traffic_vehicle_wheel_object_indices(npc_slot)
            .unwrap();
        for (w_i, w_opt) in npc_wheels.into_iter().enumerate() {
            let w_obj: &SceneObject3D = &world.get_objects()[w_opt.expect("npc wheel")];
            let min_y: f32 = w_obj.get_world_bounds().get_min().get_y();
            assert!(
                min_y.abs() <= 0.03,
                "NPC {npc_slot} wheel {w_i} must rest cleanly on ground (min_y={min_y:.4})"
            );
        }
    }
    let cloud_obj_idx: usize = world.get_city_ecosystem().get_clouds()[0].get_object_index();
    let river_obj_idx: usize = world.get_city_ecosystem().get_river_water_objects()[0];
    let sunset_cloud_col: Vec3 = world.get_objects()[cloud_obj_idx]
        .get_material()
        .get_base_color();
    let sunset_river_col: Vec3 = world.get_objects()[river_obj_idx]
        .get_material()
        .get_base_color();
    assert_eq!(
        world.get_objects()[cloud_obj_idx]
            .get_material()
            .get_surface_detail(),
        SurfaceDetailMode::VolumetricCloud
    );
    assert_eq!(
        world.get_objects()[river_obj_idx]
            .get_material()
            .get_surface_detail(),
        SurfaceDetailMode::RiverWater
    );
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let midnight_cloud_col: Vec3 = world.get_objects()[cloud_obj_idx]
        .get_material()
        .get_base_color();
    assert!(
        sunset_cloud_col.sub(midnight_cloud_col).length() > 0.25,
        "cycling T (TimeOfDay) must smoothly tint city_eco clouds"
    );
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let noon_cloud_col: Vec3 = world.get_objects()[cloud_obj_idx]
        .get_material()
        .get_base_color();
    let _: WeatherPreset3D = world.cycle_weather_preset();
    let _: WeatherPreset3D = world.cycle_weather_preset();
    let _: WeatherPreset3D = world.cycle_weather_preset();
    let storm_cloud_col: Vec3 = world.get_objects()[cloud_obj_idx]
        .get_material()
        .get_base_color();
    let storm_river_col: Vec3 = world.get_objects()[river_obj_idx]
        .get_material()
        .get_base_color();
    assert!(
        noon_cloud_col.sub(storm_cloud_col).length() > 0.30,
        "cycling Y (Weather) to Rainstorm must darken city_eco storm clouds"
    );
    assert!(
        sunset_river_col.sub(storm_river_col).length() > 0.08,
        "cycling T/Y must smoothly modulate city_eco river water tint"
    );
    assert_eq!(
        world.get_objects()[cloud_obj_idx]
            .get_material()
            .get_surface_detail(),
        SurfaceDetailMode::VolumetricCloud
    );
    assert_eq!(
        world.get_objects()[river_obj_idx]
            .get_material()
            .get_surface_detail(),
        SurfaceDetailMode::RiverWater
    );
}

#[test]
fn game_engine3d_volumetric_drift_smoke_alpha_billboards_and_clouds() {
    let mut world: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..45usize {
        world.step_simulation(1.0 / 60.0, &input, &actions);
    }
    input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    input.set_virtual_drift(true);
    for _ in 0..36usize {
        world.step_simulation(1.0 / 60.0, &input, &actions);
    }
    assert!(
        world.get_niagara().get_active_count() > 0,
        "drifting at speed must emit volumetric Niagara drift smoke particles"
    );
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(1);
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let snapshots: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(init_snap);
    let pass: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &snapshots,
        1.0,
        (1280, 720),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
    );
    assert!(
        !pass.get_alpha_draw_batches().is_empty(),
        "translucent alpha_draw_batches must contain smoke billboards, volumetric clouds, or river water"
    );
    let mut saw_smoke_quad: bool = false;
    for batch in pass.get_alpha_draw_batches().iter() {
        let inst_start: usize = batch.get_instance_start() as usize;
        let inst_end: usize = inst_start + (batch.get_instance_count() as usize);
        for inst in pass.get_instances()[inst_start..inst_end].iter() {
            let mode: f32 = inst.get_model()[15];
            if (8.5..9.5).contains(&mode) {
                saw_smoke_quad = true;
                assert_eq!(
                    batch.get_vertex_count(),
                    6,
                    "drift smoke must render as 6-vertex volumetric billboard quads, never 24-vertex octahedrons"
                );
            }
        }
    }
    assert!(
        saw_smoke_quad,
        "GPU alpha pass must contain volumetric smoke billboard instances (detail_mode == 9.0)"
    );
    let glsl_shared: &str = include_str!("../../src/platform/backend/const.rs");
    for &(label, alias_src) in [
        ("WebGL2", include_str!("../../src/platform/web/fn.rs")),
        ("LinuxGLES3", include_str!("../../src/platform/linux/fn.rs")),
        (
            "AndroidGLES3",
            include_str!("../../src/platform/android/const.rs"),
        ),
    ]
    .iter()
    {
        assert!(
            alias_src.contains("GLSL_ES3_SCENE_3D_SKY_FRAG")
                && alias_src.contains("GLSL_ES3_SCENE_3D_MESH_FRAG"),
            "{label} must bind canonical GLSL ES 3.00 3D sky and mesh shaders"
        );
    }
    let backend_shaders: [(&str, &str); 3] = [
        ("Metal", include_str!("../../src/render/gpu/const.rs")),
        ("GlslEs300Shared", glsl_shared),
        (
            "WindowsD3D11",
            include_str!("../../src/platform/windows/const.rs"),
        ),
    ];
    for &(label, src) in backend_shaders.iter() {
        assert!(
            src.contains("detail_mode > 8.5")
                && src.contains("detail_mode > 9.5")
                && src.contains("silver_hg")
                && src.contains("riv_depth")
                && src.contains("out_alpha"),
            "{label} shader missing volumetric smoke billboard, Beer-powder sky cloud, or river depth alpha parity"
        );
    }
}

#[test]
fn game_engine3d_carved_3d_river_depth_and_drivable_vehicle_entry_exit() {
    let mut world: World3D = World3D::create_open_world_city();
    let sample_north: f32 = 36.0;
    let center_east: f32 = river_center_x(sample_north);
    assert!(
        river_bed_height(center_east, sample_north) <= -2.15,
        "carved riverbed center must have real vertical depth <= -2.15m"
    );
    assert!(
        city_terrain_height(center_east, sample_north) < RIVER_WATER_SURFACE_ELEV - 1.5,
        "river water channel must have >= 1.5m water depth below waterline"
    );
    for &bridge_north in RIVER_ROAD_BRIDGE_Z.iter() {
        let bridge_east: f32 = river_center_x(bridge_north);
        assert!(
            city_terrain_height(bridge_east, bridge_north).abs() < 1.0e-4,
            "road bridge deck at z={bridge_north} must remain flat at y = 0.0"
        );
    }
    let ground_idx: usize = world
        .get_objects()
        .iter()
        .position(|obj: &SceneObject3D| obj.get_name() == "city_ground")
        .unwrap();
    let ground_mesh_id: usize = world.get_objects()[ground_idx].get_mesh_id();
    let ground_mesh: &Mesh3D = world.get_mesh_library()[ground_mesh_id]
        .get_levels()
        .first()
        .unwrap();
    let mut min_ground_elev: f32 = f32::INFINITY;
    for vert in ground_mesh.get_vertices().iter() {
        min_ground_elev = min_ground_elev.min(vert.get_position().get_y());
    }
    assert!(
        min_ground_elev <= -2.0,
        "city_ground 3D mesh must physically carve riverbed below -2.0m, got {min_ground_elev:.3}"
    );
    let car_idx: usize = world.vehicle_index().unwrap();
    let start_east: f32 = center_east + 12.6;
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_bounds: AxisAlignedBox3D = world.get_mesh_library()[car_mesh_id]
        .get_levels()
        .first()
        .unwrap()
        .get_bounds();
    let start_tr: Transform3D = Transform3D::new(
        Vec3::new(start_east, 0.0, sample_north),
        FRAC_PI_2,
        Vec3::splat(1.1),
    );
    {
        let obj_mut: &mut SceneObject3D = &mut world.get_mut_objects()[car_idx];
        obj_mut.set_transform(start_tr);
        obj_mut.set_world_bounds(start_tr.transform_bounds(car_bounds));
    }
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let mut min_car_elev: f32 = f32::INFINITY;
    let mut peak_water_fold: f32 = 0.0;
    let mut saw_on_water: bool = false;
    let mut saw_water_splash: bool = false;
    let mut min_cam_elev: f32 = f32::INFINITY;
    for _ in 0..240usize {
        world.step_simulation(1.0 / 60.0, &input, &actions);
        let pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
        min_car_elev = min_car_elev.min(pos.get_y());
        peak_water_fold = peak_water_fold.max(world.player_water_fold_progress());
        if world.player_on_water() {
            saw_on_water = true;
            if world.get_niagara().get_active_count() > 0 {
                saw_water_splash = true;
            }
        }
        min_cam_elev = min_cam_elev.min(world.get_camera().get_position().get_y());
    }
    let end_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    assert!(
        saw_on_water,
        "driving across carved river must engage buoyant amphibious hydroplane mode"
    );
    assert!(
        min_car_elev >= RIVER_WATER_SURFACE_ELEV - 0.14,
        "amphibious vehicle must float on water without clipping underwater (min_car_elev={min_car_elev:.3})"
    );
    assert!(
        peak_water_fold > 0.70,
        "amphibious vehicle must fold all four wheels horizontally on water (peak_water_fold={peak_water_fold:.3})"
    );
    assert!(
        saw_water_splash,
        "hydroplaning over river water must emit wake splash spray particles"
    );
    assert!(
        end_pos.get_x() < center_east - 11.2 && end_pos.get_y() >= -0.08,
        "vehicle must transition smoothly back onto dry land (end_pos={end_pos:?}, center_east={center_east:.2})"
    );
    assert!(
        min_cam_elev >= RIVER_WATER_SURFACE_ELEV + 0.90,
        "chase camera must stay above waterline while hydroplaning across river (min_cam_elev={min_cam_elev:.3})"
    );
    let ocean_tr: Transform3D = Transform3D::new(
        Vec3::new(165.0, RIVER_WATER_SURFACE_ELEV + 0.06, -266.0),
        -FRAC_PI_2,
        Vec3::splat(1.1),
    );
    assert!(world.teleport_object(car_idx, ocean_tr));
    for _ in 0..45usize {
        world.step_simulation(1.0 / 60.0, &input, &actions);
    }
    let ocean_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
    assert!(world.player_on_water());
    assert!(world.player_water_fold_progress() > 0.85);
    assert!(ocean_pos.get_y() >= RIVER_WATER_SURFACE_ELEV - 0.12);
}

#[test]
fn game_engine3d_interactive_props_knock_lamps_bins_hydrants_and_crush_flora() {
    let mut world: World3D = World3D::create_open_world_city();
    assert!(world.interactive_prop_count() >= 100);
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let prop_prefixes: [&str; 5] = [
        "lamp_pole_2",
        "eco_trash_bin_0",
        "eco_fire_hydrant_0",
        "eco_flowerbed_0",
        "eco_grass_clump_0",
    ];
    for target_name in prop_prefixes.into_iter() {
        let target_idx: usize = world
            .get_objects()
            .iter()
            .position(|obj: &SceneObject3D| obj.get_name().as_str() == target_name)
            .unwrap();
        let target_pos: Vec3 = world.get_objects()[target_idx]
            .get_transform()
            .get_position();
        let before_tr: Transform3D = world.get_objects()[target_idx].get_transform();
        let approach_tr: Transform3D = Transform3D::new(
            Vec3::new(target_pos.get_x(), 0.0, target_pos.get_z() + 4.8),
            0.0,
            Vec3::splat(1.1),
        );
        assert!(world.teleport_object(car_idx, approach_tr));
        for _ in 0..45usize {
            world.step_simulation(1.0 / 60.0, &forward_input, &actions);
        }
        let after_tr: Transform3D = world.get_objects()[target_idx].get_transform();
        assert_ne!(
            before_tr, after_tr,
            "interactive prop `{target_name}` must react physically when struck or run over"
        );
    }
    assert!(world.disturbed_interactive_prop_count() >= 5);
}

#[test]
fn game_engine3d_knocked_props_collide_with_buildings_and_never_clip_static_obstacles() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let mut best_pair: Option<(usize, Vec3, Vec3)> = None;
    let mut best_dist_sq: f32 = f32::INFINITY;
    for prop in world.get_city_ecosystem().get_interactive_props().iter() {
        if prop.is_crushable_flora() {
            continue;
        }
        let p_pos: Vec3 = prop.get_position();
        for obj in world.get_objects().iter() {
            if !obj.get_solid_collider() || obj.get_is_dynamic() {
                continue;
            }
            let name: &str = obj.get_name().as_str();
            if !(name.starts_with("tower_")
                || name.starts_with("landmark_tower_")
                || name.starts_with("skyline_")
                || name.starts_with("eco_perimeter_bldg_"))
            {
                continue;
            }
            let b_center: Vec3 = obj.get_world_bounds().center();
            let dx: f32 = b_center.get_x() - p_pos.get_x();
            let dz: f32 = b_center.get_z() - p_pos.get_z();
            let d2: f32 = dx * dx + dz * dz;
            if d2 > 16.0 && d2 < best_dist_sq {
                best_dist_sq = d2;
                best_pair = Some((prop.get_object_index(), p_pos, b_center));
            }
        }
    }
    let (prop_obj_idx, prop_pos, bldg_center): (usize, Vec3, Vec3) = best_pair.unwrap();
    let to_bldg_x: f32 = bldg_center.get_x() - prop_pos.get_x();
    let to_bldg_z: f32 = bldg_center.get_z() - prop_pos.get_z();
    let to_bldg_len: f32 = to_bldg_x.hypot(to_bldg_z).max(1.0e-4);
    let dir_x: f32 = to_bldg_x / to_bldg_len;
    let dir_z: f32 = to_bldg_z / to_bldg_len;
    let approach_yaw: f32 = (-dir_x).atan2(-dir_z);
    let car_start: Vec3 = Vec3::new(
        prop_pos.get_x() - dir_x * 6.5,
        0.0,
        prop_pos.get_z() - dir_z * 6.5,
    );
    assert!(world.teleport_object(
        car_idx,
        Transform3D::new(car_start, approach_yaw, Vec3::splat(1.1))
    ));
    let prop_mesh_id: usize = world.get_objects()[prop_obj_idx].get_mesh_id();
    let prop_local: AxisAlignedBox3D =
        world.get_mesh_library()[prop_mesh_id].get_levels()[0].get_bounds();
    let mut moved: bool = false;
    for step_idx in 0..160usize {
        world.step_simulation(1.0 / 60.0, &forward_input, &actions);
        let obj: &SceneObject3D = &world.get_objects()[prop_obj_idx];
        let cur_tr: Transform3D = obj.get_transform();
        if cur_tr.get_position().sub(prop_pos).length_sq() > 0.04 {
            moved = true;
        }
        if moved {
            let prop_obb: OrientedBox3D = cur_tr.to_oriented_box(prop_local);
            if let Some(hit) = world.mesh_oriented_box_collision(prop_obb, Some(prop_obj_idx)) {
                let hit_obj: &SceneObject3D = &world.get_objects()[hit.get_object_index()];
                if !hit_obj.get_is_dynamic() {
                    assert!(
                        hit.get_penetration() <= 0.05,
                        "step {step_idx}: knocked prop clipped into static obstacle `{}` (pen={:.4}m)",
                        hit_obj.get_name(),
                        hit.get_penetration()
                    );
                }
            }
        }
    }
    assert!(
        moved,
        "prop aimed toward building must be knocked by player vehicle"
    );
}

#[test]
fn game_engine3d_knocked_props_never_sink_below_ground_and_settle_flat_with_realistic_physics() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let idle_input: InputState = InputState::new();
    let targets: [(&str, Option<&str>, bool); 4] = [
        ("lamp_pole_2", Some("lamp_head_2"), true),
        ("eco_trash_bin_0", None, false),
        ("eco_fire_hydrant_0", None, false),
        ("eco_park_bench_0", None, false),
    ];
    for (target_name, attached_opt, expect_tip_horizontal) in targets.into_iter() {
        let target_idx: usize = world
            .get_objects()
            .iter()
            .position(|obj: &SceneObject3D| obj.get_name().as_str() == target_name)
            .unwrap();
        let attached_idx_opt: Option<usize> = attached_opt.map(|att_name: &str| {
            world
                .get_objects()
                .iter()
                .position(|obj: &SceneObject3D| obj.get_name().as_str() == att_name)
                .unwrap()
        });
        let target_pos: Vec3 = world.get_objects()[target_idx]
            .get_transform()
            .get_position();
        let approach_tr: Transform3D = Transform3D::new(
            Vec3::new(target_pos.get_x(), 0.0, target_pos.get_z() + 5.2),
            0.0,
            Vec3::splat(1.1),
        );
        assert!(world.teleport_object(car_idx, approach_tr));
        let target_mesh_id: usize = world.get_objects()[target_idx].get_mesh_id();
        let target_local: AxisAlignedBox3D =
            world.get_mesh_library()[target_mesh_id].get_levels()[0].get_bounds();
        let attached_local_opt: Option<AxisAlignedBox3D> = attached_idx_opt.map(|a_idx: usize| {
            let a_mesh: usize = world.get_objects()[a_idx].get_mesh_id();
            world.get_mesh_library()[a_mesh].get_levels()[0].get_bounds()
        });
        for step_idx in 0..320usize {
            let cur_in: &InputState = if step_idx < 36 {
                &forward_input
            } else {
                &idle_input
            };
            world.step_simulation(1.0 / 60.0, cur_in, &actions);
            let tr: Transform3D = world.get_objects()[target_idx].get_transform();
            let obb: OrientedBox3D = tr.to_oriented_box(target_local);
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
                        assert!(
                            corner.get_y() >= floor_y - 0.045,
                            "step {step_idx}: `{target_name}` corner sank below ground ({:.3} < {:.3})",
                            corner.get_y(),
                            floor_y
                        );
                    }
                }
            }
            if let (Some(att_idx), Some(att_local)) = (attached_idx_opt, attached_local_opt) {
                let att_tr: Transform3D = world.get_objects()[att_idx].get_transform();
                let att_obb: OrientedBox3D = att_tr.to_oriented_box(att_local);
                let att_axes: [Vec3; 3] = att_obb.get_axes();
                let att_half: Vec3 = att_obb.get_half_extents();
                let att_center: Vec3 = att_obb.get_center();
                for sx in [-1.0_f32, 1.0_f32] {
                    for sy in [-1.0_f32, 1.0_f32] {
                        for sz in [-1.0_f32, 1.0_f32] {
                            let corner: Vec3 = att_center
                                .add(att_axes[0].scale(sx * att_half.get_x()))
                                .add(att_axes[1].scale(sy * att_half.get_y()))
                                .add(att_axes[2].scale(sz * att_half.get_z()));
                            let floor_y: f32 = city_terrain_height(corner.get_x(), corner.get_z());
                            assert!(
                                corner.get_y() >= floor_y - 0.045,
                                "step {step_idx}: attached head of `{target_name}` sank below ground ({:.3} < {:.3})",
                                corner.get_y(),
                                floor_y
                            );
                        }
                    }
                }
            }
        }
        let prop_entry: &InteractiveProp3D = world
            .get_city_ecosystem()
            .get_interactive_props()
            .iter()
            .find(|p: &&InteractiveProp3D| p.get_object_index() == target_idx)
            .unwrap();
        assert!(prop_entry.get_knocked(), "`{target_name}` must be knocked");
        let q: Quat = prop_entry.get_rotation();
        let q_len: f32 = (q.get_x() * q.get_x()
            + q.get_y() * q.get_y()
            + q.get_z() * q.get_z()
            + q.get_w() * q.get_w())
        .sqrt();
        assert!(
            (q_len - 1.0).abs() < 1.0e-3,
            "`{target_name}` quaternion drifted from unit length: {q_len}"
        );
        if expect_tip_horizontal {
            let world_up: Vec3 = q.rotate_vec3(Vec3::new(0.0, 1.0, 0.0));
            assert!(
                world_up.get_y().abs() < 0.30,
                "tall `{target_name}` must topple flat onto the ground instead of freezing upright/tilted (up.y={:.3})",
                world_up.get_y()
            );
        }
    }
}

#[test]
fn game_engine3d_interactive_props_use_real_vehicle_obb_and_proportional_impulse() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let mut chosen: Option<(usize, Vec3, f32)> = None;
    for (idx, obj) in world.get_objects().iter().enumerate() {
        if !obj.get_name().starts_with("eco_trash_bin_") {
            continue;
        }
        let bpos: Vec3 = obj.get_transform().get_position();
        for &dir_z in &[1.0_f32, -1.0_f32] {
            let z_lo: f32 = bpos.get_z().min(bpos.get_z() + dir_z * 17.5);
            let z_hi: f32 = bpos.get_z().max(bpos.get_z() + dir_z * 17.5);
            let blocked: bool = world.get_objects().iter().enumerate().any(
                |(other_idx, other_obj): (usize, &SceneObject3D)| {
                    if other_idx == idx
                        || other_idx == car_idx
                        || other_obj.get_is_dynamic()
                        || !other_obj.get_solid_collider()
                        || other_obj.get_name().as_str() == "city_ground"
                    {
                        return false;
                    }
                    let ob: AxisAlignedBox3D = other_obj.get_world_bounds();
                    ob.get_max().get_y() > 0.08
                        && ob.get_max().get_x() >= bpos.get_x() - 1.65
                        && ob.get_min().get_x() <= bpos.get_x() + 1.65
                        && ob.get_max().get_z() >= z_lo
                        && ob.get_min().get_z() <= z_hi
                },
            );
            if !blocked {
                chosen = Some((idx, bpos, dir_z));
                break;
            }
        }
        if chosen.is_some() {
            break;
        }
    }
    let (bin_idx, bin_pos, approach_dir_z): (usize, Vec3, f32) =
        chosen.expect("expected at least one trash bin with an unobstructed 17.5m runway");
    let approach_yaw: f32 = if approach_dir_z > 0.0 { 0.0 } else { PI };
    let side_pass_tr: Transform3D = Transform3D::new(
        Vec3::new(
            bin_pos.get_x() - 1.85,
            0.0,
            bin_pos.get_z() + approach_dir_z * 4.0,
        ),
        approach_yaw,
        Vec3::splat(1.1),
    );
    assert!(world.teleport_object(car_idx, side_pass_tr));
    for _ in 0..36usize {
        world.step_simulation(1.0 / 60.0, &forward_input, &actions);
    }
    let bin_prop_after_pass: &InteractiveProp3D = world
        .get_city_ecosystem()
        .get_interactive_props()
        .iter()
        .find(|p: &&InteractiveProp3D| p.get_object_index() == bin_idx)
        .unwrap();
    assert!(
        !bin_prop_after_pass.get_knocked(),
        "driving 1.85m laterally beside trash bin must not phantom-trigger knock via oversized sphere"
    );
    let mut slow_world: World3D = World3D::create_open_world_city();
    let slow_car: usize = slow_world.vehicle_index().unwrap();
    let slow_tr: Transform3D = Transform3D::new(
        Vec3::new(
            bin_pos.get_x(),
            0.0,
            bin_pos.get_z() + approach_dir_z * 3.25,
        ),
        approach_yaw,
        Vec3::splat(1.1),
    );
    assert!(slow_world.teleport_object(slow_car, slow_tr));
    let mut slow_peak_speed: f32 = 0.0;
    let mut slow_peak_up: f32 = 0.0;
    for step_idx in 0..24usize {
        let in_state: &InputState = if step_idx < 7 {
            &forward_input
        } else {
            &InputState::new()
        };
        slow_world.step_simulation(1.0 / 60.0, in_state, &actions);
        let p: &InteractiveProp3D = slow_world
            .get_city_ecosystem()
            .get_interactive_props()
            .iter()
            .find(|item: &&InteractiveProp3D| item.get_object_index() == bin_idx)
            .unwrap();
        slow_peak_speed = slow_peak_speed.max(p.get_velocity().length());
        slow_peak_up = slow_peak_up.max(p.get_velocity().get_y());
    }
    let mut fast_world: World3D = World3D::create_open_world_city();
    let fast_car: usize = fast_world.vehicle_index().unwrap();
    let fast_tr: Transform3D = Transform3D::new(
        Vec3::new(
            bin_pos.get_x(),
            0.0,
            bin_pos.get_z() + approach_dir_z * 14.0,
        ),
        approach_yaw,
        Vec3::splat(1.1),
    );
    assert!(fast_world.teleport_object(fast_car, fast_tr));
    let mut fast_peak_speed: f32 = 0.0;
    for _ in 0..75usize {
        fast_world.step_simulation(1.0 / 60.0, &forward_input, &actions);
        let p: &InteractiveProp3D = fast_world
            .get_city_ecosystem()
            .get_interactive_props()
            .iter()
            .find(|item: &&InteractiveProp3D| item.get_object_index() == bin_idx)
            .unwrap();
        fast_peak_speed = fast_peak_speed.max(p.get_velocity().length());
    }
    assert!(
        slow_peak_up < 2.2,
        "gentle low-speed tap must not catapult prop skyward (peak vy={slow_peak_up:.2})"
    );
    assert!(
        fast_peak_speed > slow_peak_speed * 2.0 && fast_peak_speed > 8.0,
        "high-speed crash must impart proportionally stronger impulse (fast={fast_peak_speed:.2}, slow={slow_peak_speed:.2})"
    );
}

#[test]
fn game_engine3d_knocked_props_collide_with_other_props_without_interpenetration() {
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut forward_input: InputState = InputState::new();
    forward_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let idle_input: InputState = InputState::new();
    let rigid_props: Vec<(usize, Vec3)> = world
        .get_city_ecosystem()
        .get_interactive_props()
        .iter()
        .filter(|p: &&InteractiveProp3D| !p.is_crushable_flora())
        .map(|p: &InteractiveProp3D| (p.get_object_index(), p.get_position()))
        .collect();
    let mut close_pair: Option<(usize, Vec3, usize, Vec3)> = None;
    let mut min_d2: f32 = f32::INFINITY;
    for i in 0..rigid_props.len() {
        let (idx_a, pos_a): (usize, Vec3) = rigid_props[i];
        for &(idx_b, pos_b) in rigid_props.iter().skip(i + 1) {
            let d2: f32 = pos_a.sub(pos_b).length_sq();
            if d2 > 0.25 && d2 < min_d2 {
                min_d2 = d2;
                close_pair = Some((idx_a, pos_a, idx_b, pos_b));
            }
        }
    }
    let (idx_a, pos_a, idx_b, pos_b): (usize, Vec3, usize, Vec3) = close_pair.unwrap();
    let dx: f32 = pos_b.get_x() - pos_a.get_x();
    let dz: f32 = pos_b.get_z() - pos_a.get_z();
    let len: f32 = dx.hypot(dz).max(1.0e-4);
    let dir_x: f32 = dx / len;
    let dir_z: f32 = dz / len;
    let yaw: f32 = (-dir_x).atan2(-dir_z);
    let car_start: Vec3 = Vec3::new(
        pos_a.get_x() - dir_x * 6.0,
        0.0,
        pos_a.get_z() - dir_z * 6.0,
    );
    assert!(world.teleport_object(car_idx, Transform3D::new(car_start, yaw, Vec3::splat(1.1))));
    let mesh_a: usize = world.get_objects()[idx_a].get_mesh_id();
    let mesh_b: usize = world.get_objects()[idx_b].get_mesh_id();
    let local_a: AxisAlignedBox3D = world.get_mesh_library()[mesh_a].get_levels()[0].get_bounds();
    let local_b: AxisAlignedBox3D = world.get_mesh_library()[mesh_b].get_levels()[0].get_bounds();
    for step_idx in 0..180usize {
        let cur_in: &InputState = if step_idx < 30 {
            &forward_input
        } else {
            &idle_input
        };
        world.step_simulation(1.0 / 60.0, cur_in, &actions);
    }
    let obb_a: OrientedBox3D = world.get_objects()[idx_a]
        .get_transform()
        .to_oriented_box(local_a);
    let obb_b: OrientedBox3D = world.get_objects()[idx_b]
        .get_transform()
        .to_oriented_box(local_b);
    if let Some((_, pen, _)) = obb_a.intersect_oriented_box_xz(&obb_b) {
        assert!(
            pen <= 0.05,
            "adjacent knocked props must not interpenetrate (pen={pen:.4}m)"
        );
    }
}

#[test]
fn game_engine3d_cockpit_camera_has_unobstructed_forward_view_and_interior_for_both_supercars() {
    let mut world: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let idle_input: InputState = InputState::new();
    let car_idx: usize = world.vehicle_index().unwrap();
    world.set_camera_mode(CameraMode3D::Cockpit.as_u8());
    for style in [
        HeroVehicleStyle::AventadorV12,
        HeroVehicleStyle::ShelbyCobra,
    ] {
        let _: bool = world.set_hero_vehicle_style(style);
        world.step_simulation(1.0 / 60.0, &idle_input, &actions);
        let cam: Camera3D = world.get_camera();
        assert!(
            cam.get_near() <= 0.10,
            "cockpit camera near clip must stay <= 0.10m for {style:?}, got {}",
            cam.get_near()
        );
        let (ov_obj_idx, cockpit_mesh_id): (usize, usize) =
            world.active_cockpit_mesh_override().unwrap();
        assert_eq!(ov_obj_idx, car_idx);
        let cockpit_mesh: &Mesh3D = world.get_mesh_library()[cockpit_mesh_id]
            .get_levels()
            .first()
            .unwrap();
        let car_mat: Mat4 = world.get_objects()[car_idx].get_transform().to_mat4();
        let eye: Vec3 = cam.get_position();
        let fwd: Vec3 = cam.forward();
        let right: Vec3 = cam.right();
        let up: Vec3 = right.cross(fwd).normalize();
        let verts: &[Vertex3D] = cockpit_mesh.get_vertices().as_slice();
        let tris: &[[u32; 3]] = cockpit_mesh.get_indices().as_slice();
        for &(ox, oy) in [
            (0.0_f32, 0.0_f32),
            (-0.18, 0.0),
            (0.18, 0.0),
            (0.0, 0.12),
            (-0.14, 0.08),
            (0.14, 0.08),
        ]
        .iter()
        {
            let ray_dir: Vec3 = fwd.add(right.scale(ox)).add(up.scale(oy)).normalize();
            let mut blocked_dist: Option<f32> = None;
            for &[i0, i1, i2] in tris.iter() {
                let v0: Vec3 = car_mat.mul_point3(verts[i0 as usize].get_position());
                let v1: Vec3 = car_mat.mul_point3(verts[i1 as usize].get_position());
                let v2: Vec3 = car_mat.mul_point3(verts[i2 as usize].get_position());
                let e1: Vec3 = v1.sub(v0);
                let e2: Vec3 = v2.sub(v0);
                let pvec: Vec3 = ray_dir.cross(e2);
                let det: f32 = e1.dot(pvec);
                if det.abs() < 1.0e-6 {
                    continue;
                }
                let inv_det: f32 = 1.0 / det;
                let tvec: Vec3 = eye.sub(v0);
                let u_val: f32 = tvec.dot(pvec) * inv_det;
                if !(0.0..=1.0).contains(&u_val) {
                    continue;
                }
                let qvec: Vec3 = tvec.cross(e1);
                let v_val: f32 = ray_dir.dot(qvec) * inv_det;
                if v_val < 0.0 || u_val + v_val > 1.0 {
                    continue;
                }
                let t_hit: f32 = e2.dot(qvec) * inv_det;
                if t_hit > 0.02 && t_hit < 3.5 {
                    blocked_dist = Some(blocked_dist.map_or(t_hit, |d: f32| d.min(t_hit)));
                }
            }
            assert!(
                blocked_dist.is_none(),
                "cockpit forward view ray ({ox:.2}, {oy:.2}) for {style:?} must be 100% unobstructed, blocked at {:?}m",
                blocked_dist
            );
        }
        let mut renderer: Renderer3D = Renderer3D::default();
        let quality: RenderQualityConfig = RenderQualityConfig::default();
        let pixels: Vec<u8> = renderer
            .render_world_rgba(&mut world, 160, 90, &quality)
            .to_vec();
        let mut bright_sky_or_road: usize = 0;
        for row in 15..55usize {
            for col in 30..130usize {
                let px: usize = (row * 160 + col) * 4;
                let luma: u32 =
                    u32::from(pixels[px]) + u32::from(pixels[px + 1]) + u32::from(pixels[px + 2]);
                if luma > 90 {
                    bright_sky_or_road += 1;
                }
            }
        }
        assert!(
            bright_sky_or_road > 1200,
            "cockpit center viewport for {style:?} must show open sky and road, only {bright_sky_or_road} visible pixels"
        );
    }
}

#[test]
fn game_engine3d_realistic_procedural_modeling_fidelity_for_trees_furniture_and_vehicles() {
    let world: World3D = World3D::create_open_world_city();
    let find_mesh_counts = move |obj_prefix: &str| -> (usize, usize) {
        let obj: &SceneObject3D = world
            .get_objects()
            .iter()
            .find(|item: &&SceneObject3D| item.get_name().starts_with(obj_prefix))
            .unwrap();
        let mesh: &Mesh3D = world.get_mesh_library()[obj.get_mesh_id()]
            .get_levels()
            .first()
            .unwrap();
        (mesh.get_vertices().len(), mesh.get_indices().len())
    };
    let (bench_verts, bench_tris): (usize, usize) = find_mesh_counts("eco_park_bench_");
    assert!(
        bench_verts >= 350 && bench_tris >= 450,
        "realistic multi-slat cast-iron park bench expected >=350v/>=450t, got ({bench_verts}, {bench_tris})"
    );
    let (bin_verts, bin_tris): (usize, usize) = find_mesh_counts("eco_trash_bin_");
    assert!(
        bin_verts >= 350 && bin_tris >= 450,
        "realistic slatted hooded trash bin expected >=350v/>=450t, got ({bin_verts}, {bin_tris})"
    );
    for &(prefix, min_verts, min_tris) in [
        ("eco_tree_oak_", 450usize, 600usize),
        ("eco_tree_cypress_", 450, 600),
        ("eco_tree_willow_", 450, 600),
        ("eco_tree_cherry_", 450, 600),
        ("eco_tree_pine_", 450, 600),
        ("palm_", 450, 600),
        ("eco_shrub_", 250, 350),
        ("eco_boxwood_hedge_", 250, 350),
        ("eco_flowerbed_", 250, 350),
        ("eco_river_reed_", 250, 350),
        ("eco_river_boulder_", 160, 240),
        ("eco_grass_clump_", 180, 240),
    ]
    .iter()
    {
        let (vert_count, tri_count): (usize, usize) = find_mesh_counts(prefix);
        assert!(
            vert_count >= min_verts && tri_count >= min_tris,
            "realistic asset `{prefix}` expected >=({min_verts}v, {min_tris}t), got ({vert_count}v, {tri_count}t)"
        );
    }
    let paint: PbrMaterial = PbrMaterial::pbr(Color::hex(0xEF4444), 0.85, 0.14, 0.80);
    let lambo: Mesh3D = Mesh3D::lamborghini_revuelto("lambo_hd", paint);
    let mustang: Mesh3D = Mesh3D::mustang_s650("mustang_hd", paint);
    let sedan: Mesh3D = Mesh3D::npc_sedan("sedan_hd", paint);
    let coupe: Mesh3D = Mesh3D::npc_coupe("coupe_hd", paint);
    let suv: Mesh3D = Mesh3D::npc_suv("suv_hd", paint);
    assert!(lambo.get_indices().len() >= 5500);
    assert!(mustang.get_indices().len() >= 5500);
    assert!(sedan.get_indices().len() >= 3000);
    assert!(coupe.get_indices().len() >= 3000);
    assert!(suv.get_indices().len() >= 3000);
}

#[test]
fn game_engine3d_spatial_grid_lod1_and_template_prewarm_preserve_closeup_lod0_and_speed() {
    World3D::prewarm_open_world_city_template_async();
    let (mut world, first_mesh_buf, first_mesh_ranges): (
        World3D,
        Arc<GpuWorld3dMeshBuffer>,
        Vec<(u32, u32)>,
    ) = World3D::create_open_world_city_with_gpu_cache();
    let (_second_world, second_mesh_buf, second_mesh_ranges): (
        World3D,
        Arc<GpuWorld3dMeshBuffer>,
        Vec<(u32, u32)>,
    ) = World3D::create_open_world_city_with_gpu_cache();
    assert!(
        Arc::ptr_eq(&first_mesh_buf, &second_mesh_buf),
        "cached open-world GPU mesh buffer must share Arc allocation in O(1)"
    );
    assert_eq!(first_mesh_ranges, second_mesh_ranges);
    let lod1_ranges: &[(u32, u32)] = first_mesh_buf.get_lod1_ranges().as_slice();
    let mut populated_lod1_count: usize = 0;
    for (mesh_id, &(_, lod1_verts)) in lod1_ranges.iter().enumerate() {
        if lod1_verts > 0 {
            let lod0_verts: u32 = first_mesh_ranges[mesh_id].1;
            assert!(
                lod1_verts < lod0_verts,
                "mesh_id={mesh_id} LOD1 vertex count ({lod1_verts}) must be strictly smaller than LOD0 ({lod0_verts})"
            );
            populated_lod1_count += 1;
        }
    }
    assert!(
        populated_lod1_count >= 8,
        "expected >= 8 sculpted LOD1 prototypes for distant GPU & BVH speedup, got {populated_lod1_count}"
    );
    let oak_obj: &SceneObject3D = world
        .get_objects()
        .iter()
        .find(|item: &&SceneObject3D| item.get_name().starts_with("eco_tree_oak_"))
        .unwrap();
    let oak_mesh_id: usize = oak_obj.get_mesh_id();
    let oak_center: Vec3 = oak_obj.get_world_bounds().center();
    let oak_probe: OrientedBox3D = Transform3D::new(oak_center, 0.0, Vec3::splat(1.0))
        .to_oriented_box(AxisAlignedBox3D::new(
            Vec3::new(-1.2, -1.2, -1.2),
            Vec3::new(1.2, 1.2, 1.2),
        ));
    assert!(
        world.mesh_oriented_box_collision(oak_probe, None).is_some(),
        "StaticColliderGrid3D must detect collision against sculpted oak tree"
    );
    let open_road_probe: OrientedBox3D =
        Transform3D::new(Vec3::new(0.0, 0.85, 0.0), 0.0, Vec3::splat(1.0)).to_oriented_box(
            AxisAlignedBox3D::new(Vec3::new(-0.9, -0.5, -1.8), Vec3::new(0.9, 0.5, 1.8)),
        );
    let player_idx: Option<usize> = world.vehicle_index();
    assert!(
        world
            .mesh_oriented_box_collision(open_road_probe, player_idx)
            .is_none(),
        "StaticColliderGrid3D must report zero false collisions on clear central avenue"
    );
    let oak_lod0_range: (u32, u32) = first_mesh_ranges[oak_mesh_id];
    let closeup_cam_pos: Vec3 = oak_center.add(Vec3::new(0.0, 2.0, 14.0));
    world.get_mut_camera().set_position(closeup_cam_pos);
    world.get_mut_camera().look_at(oak_center);
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let snap: World3DSnapshot = World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let snapshots: DoubleBufferedSnapshot<World3DSnapshot> = DoubleBufferedSnapshot::new(snap);
    let mut scene_pass: Box<GpuWorld3dScenePass> = take_recycled_world3d_scene_pass();
    world.build_gpu_scene_pass_into(
        &snapshots,
        1.0,
        (1280, 720),
        &quality,
        (&first_mesh_buf, first_mesh_ranges.as_slice()),
        &mut scene_pass,
    );
    let has_closeup_lod0: bool =
        scene_pass
            .get_draw_batches()
            .iter()
            .any(|batch: &GpuWorld3dMeshRange| {
                batch.get_vertex_start() == oak_lod0_range.0
                    && batch.get_vertex_count() == oak_lod0_range.1
                    && batch.get_instance_count() > 0
            });
    assert!(
        has_closeup_lod0,
        "close-up sculpted oak tree must render with full lossless LOD0 geometry"
    );
    world
        .get_mut_camera()
        .set_position(Vec3::new(0.0, 12.0, -210.0));
    world.get_mut_camera().look_at(Vec3::new(-40.0, 4.0, 80.0));
    let overview_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 1, true, Vec::new(), Vec::new());
    let overview_snaps: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(overview_snap);
    world.build_gpu_scene_pass_into(
        &overview_snaps,
        1.0,
        (1280, 720),
        &quality,
        (&first_mesh_buf, first_mesh_ranges.as_slice()),
        &mut scene_pass,
    );
    let has_distant_lod1: bool =
        scene_pass
            .get_draw_batches()
            .iter()
            .any(|batch: &GpuWorld3dMeshRange| {
                lod1_ranges
                    .iter()
                    .any(|&(lod1_start, lod1_count): &(u32, u32)| {
                        lod1_count > 0
                            && batch.get_vertex_start() == lod1_start
                            && batch.get_vertex_count() == lod1_count
                            && batch.get_instance_count() > 0
                    })
            });
    assert!(
        has_distant_lod1,
        "distant background trees/props beyond threshold must route to sculpted LOD1 batches"
    );
}

#[test]
fn deferred_game_scene_zero_hitch_first_frame_and_sync_hydration() {
    struct CountingTestScene {
        tag: u32,
        fixed_steps: Rc<Cell<u32>>,
        updates: Rc<Cell<u32>>,
        renders: Rc<Cell<u32>>,
    }
    impl GameScene for CountingTestScene {
        fn fixed_update(&mut self, _dt: f32, _input: &InputState) {
            self.fixed_steps.set(self.fixed_steps.get() + 1);
        }
        fn update(&mut self, _dt: f32, _input: &InputState) {
            self.updates.set(self.updates.get() + 1);
        }
        fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
            self.renders.set(self.renders.get() + 1);
            ctx.clear(Color::hex(0x102030));
        }
    }
    let built_count: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let built_ref: Arc<AtomicUsize> = Arc::clone(&built_count);
    let fixed_steps: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let updates: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let renders: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fs_ref: Rc<Cell<u32>> = Rc::clone(&fixed_steps);
    let up_ref: Rc<Cell<u32>> = Rc::clone(&updates);
    let rn_ref: Rc<Cell<u32>> = Rc::clone(&renders);
    let observed_states: Rc<RefCell<Vec<DeferredSceneState>>> = Rc::new(RefCell::new(Vec::new()));
    let states_ref: Rc<RefCell<Vec<DeferredSceneState>>> = Rc::clone(&observed_states);
    let mut cfg: DeferredSceneConfig = DeferredSceneConfig::new("Loading test arena...");
    let _: &mut DeferredSceneConfig = cfg.set_entry_defer_frames(1).set_background_loading(false);
    let mut deferred: DeferredGameScene<CountingTestScene, u32> = DeferredGameScene::new(
        cfg,
        move || -> u32 {
            let _: usize = built_ref.fetch_add(1, Ordering::SeqCst);
            42
        },
        move |payload: u32| -> CountingTestScene {
            CountingTestScene {
                tag: payload,
                fixed_steps: fs_ref,
                updates: up_ref,
                renders: rn_ref,
            }
        },
    )
    .with_on_state_change(move |st: DeferredSceneState| {
        states_ref.borrow_mut().push(st);
    });
    assert_eq!(deferred.state(), DeferredSceneState::Deferred);
    assert!(!deferred.is_ready());
    assert!(deferred.inner().is_none());
    assert_eq!(built_count.load(Ordering::SeqCst), 0);
    let input: InputState = InputState::new();
    deferred.fixed_update(1.0 / 60.0, &input);
    deferred.update(1.0 / 60.0, &input);
    assert_eq!(built_count.load(Ordering::SeqCst), 0);
    assert_eq!(fixed_steps.get(), 0);
    assert_eq!(updates.get(), 0);
    let mut frame0_dl: DisplayList = DisplayList::default();
    let mut frame0_ctx: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 640.0, 360.0), &mut frame0_dl);
    deferred.render(0.0, &mut frame0_ctx);
    assert_eq!(built_count.load(Ordering::SeqCst), 0);
    assert_eq!(renders.get(), 0);
    assert!(
        !frame0_dl.get_commands().is_empty(),
        "frame 0 deferred placeholder must emit visible backdrop and loading banner commands"
    );
    deferred.fixed_update(1.0 / 60.0, &input);
    assert!(deferred.is_ready());
    assert_eq!(deferred.state(), DeferredSceneState::Ready);
    assert_eq!(built_count.load(Ordering::SeqCst), 1);
    assert_eq!(
        deferred.inner().map(|s: &CountingTestScene| s.tag),
        Some(42)
    );
    assert_eq!(fixed_steps.get(), 1);
    deferred.update(1.0 / 60.0, &input);
    assert_eq!(updates.get(), 1);
    let mut frame1_dl: DisplayList = DisplayList::default();
    let mut frame1_ctx: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 640.0, 360.0), &mut frame1_dl);
    deferred.render(0.5, &mut frame1_ctx);
    assert_eq!(renders.get(), 1);
    assert!(
        observed_states
            .borrow()
            .contains(&DeferredSceneState::Deferred)
    );
    assert_eq!(
        observed_states.borrow().last().copied(),
        Some(DeferredSceneState::Ready)
    );
}

#[test]
fn deferred_game_scene_background_worker_fast_cache_and_custom_placeholder() {
    struct PayloadScene {
        value: usize,
    }
    impl GameScene for PayloadScene {
        fn fixed_update(&mut self, _dt: f32, _input: &InputState) {
            self.value = self.value.saturating_add(1);
        }
        fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
            ctx.clear(Color::hex(0x0F172A));
        }
    }
    let bg_builds: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let bg_builds_ref: Arc<AtomicUsize> = Arc::clone(&bg_builds);
    let custom_draws: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let custom_draws_ref: Rc<Cell<u32>> = Rc::clone(&custom_draws);
    let bg_flag: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let mut bg_scene: DeferredGameScene<PayloadScene, usize> = DeferredGameScene::new(
        {
            let mut item_val: DeferredSceneConfig =
                DeferredSceneConfig::new("Loading async scene...");
            let _: &mut DeferredSceneConfig = item_val.set_entry_defer_frames(1);
            let _: &mut DeferredSceneConfig = item_val.set_background_loading(true);
            item_val
        },
        move || -> usize {
            let _: usize = bg_builds_ref.fetch_add(1, Ordering::SeqCst);
            77
        },
        |val: usize| -> PayloadScene { PayloadScene { value: val } },
    )
    .with_bg_enabled_flag(Rc::clone(&bg_flag))
    .with_loading_renderer(
        move |ctx: &mut GameRenderContext<'_>, _st: DeferredSceneState| {
            custom_draws_ref.set(custom_draws_ref.get() + 1);
            ctx.clear(Color::hex(0x111827));
        },
    );
    let input: InputState = InputState::new();
    let mut dl: DisplayList = DisplayList::default();
    {
        let mut rctx: GameRenderContext<'_> =
            GameRenderContext::new(Rect::new(0.0, 0.0, 320.0, 180.0), &mut dl);
        bg_scene.render(0.0, &mut rctx);
    }
    assert_eq!(custom_draws.get(), 1);
    for _ in 0..200usize {
        if bg_scene.is_ready() {
            break;
        }
        bg_scene.fixed_update(1.0 / 60.0, &input);
        thread::sleep(Duration::from_millis(1));
    }
    assert!(bg_scene.is_ready());
    assert_eq!(bg_builds.load(Ordering::SeqCst), 1);
    assert!(
        bg_scene
            .inner()
            .is_some_and(|s: &PayloadScene| s.value >= 77)
    );
    assert!(bg_scene.inner_mut().is_some());
    let fast_builds: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let fast_builds_ref: Arc<AtomicUsize> = Arc::clone(&fast_builds);
    let mut fast_scene: DeferredGameScene<PayloadScene, usize> = DeferredGameScene::new(
        {
            let mut item_val: DeferredSceneConfig =
                DeferredSceneConfig::new("Loading cached scene...");
            let _: &mut DeferredSceneConfig = item_val.set_entry_defer_frames(1);
            let _: &mut DeferredSceneConfig = item_val.set_background_loading(true);
            item_val
        },
        move || -> usize {
            let _: usize = fast_builds_ref.fetch_add(1, Ordering::SeqCst);
            99
        },
        |val: usize| -> PayloadScene { PayloadScene { value: val } },
    )
    .with_fast_ready_check(|| -> bool { true });
    let mut dl_fast: DisplayList = DisplayList::default();
    {
        let mut rctx: GameRenderContext<'_> =
            GameRenderContext::new(Rect::new(0.0, 0.0, 320.0, 180.0), &mut dl_fast);
        fast_scene.render(0.0, &mut rctx);
    }
    assert!(
        !fast_scene.is_ready(),
        "fast-cached scene must still honor frame 0 deferral to keep route transitions hitch-free"
    );
    fast_scene.fixed_update(1.0 / 60.0, &input);
    assert!(fast_scene.is_ready());
    assert_eq!(fast_builds.load(Ordering::SeqCst), 1);
    let mut force_scene: DeferredGameScene<PayloadScene, PayloadScene> =
        DeferredGameScene::from_scene_builder(
            {
                let mut item_val: DeferredSceneConfig = DeferredSceneConfig::default();
                let _: &mut DeferredSceneConfig = item_val.set_entry_defer_frames(2);
                item_val
            },
            || -> PayloadScene { PayloadScene { value: 5 } },
        );
    assert!(force_scene.hydrate_now());
    assert!(force_scene.is_ready());
    assert!(force_scene.hydrate_now());
    assert_eq!(force_scene.inner().map(|s: &PayloadScene| s.value), Some(5));
}

#[test]
fn game_engine_host_freeze_and_resume_clean_zero_hitch_reentry() {
    struct StepCounterScene {
        steps: Rc<Cell<u32>>,
        saw_key_w: Rc<Cell<bool>>,
    }
    impl GameScene for StepCounterScene {
        fn fixed_update(&mut self, _dt: f32, input: &InputState) {
            self.steps.set(self.steps.get() + 1);
            if input.is_key_down(KeyCode::Character('w')) {
                self.saw_key_w.set(true);
            }
        }
        fn render(&mut self, _alpha: f32, ctx: &mut GameRenderContext<'_>) {
            ctx.clear(Color::hex(0x000000));
        }
    }
    let steps: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let saw_w: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let host: GameEngineHost = GameEngineHost::new(
        StepCounterScene {
            steps: Rc::clone(&steps),
            saw_key_w: Rc::clone(&saw_w),
        },
        1.0 / 60.0,
    )
    .with_resume_defer_frames(DEFAULT_DEFERRED_RESUME_FRAMES);
    assert_eq!(host.step(1.0 / 60.0), 1);
    assert_eq!(steps.get(), 1);
    host.press_key(KeyCode::Character('w'));
    host.freeze();
    assert!(host.is_paused());
    assert_eq!(host.step(1.0 / 60.0), 0);
    assert_eq!(host.step_ns(16_666_667), 0);
    assert_eq!(host.step_decoupled_ns(16_666_667).get_fixed_steps_run(), 0);
    assert_eq!(steps.get(), 1);
    host.resume_clean();
    assert!(!host.is_paused());
    assert_eq!(host.pending_resume_defer_frames(), 1);
    assert!(host.is_resume_defer_active());
    assert_eq!(
        host.step(1.0 / 60.0),
        0,
        "first frame after resume_clean must defer simulation so cached frame blits hitch-free"
    );
    assert_eq!(host.pending_resume_defer_frames(), 0);
    assert!(host.is_resume_defer_active());
    assert_eq!(steps.get(), 1);
    assert_eq!(host.step(1.0 / 60.0), 1);
    assert!(!host.is_resume_defer_active());
    assert_eq!(steps.get(), 2);
    host.freeze();
    assert!(!host.is_resume_defer_active());
    assert!(
        !saw_w.get(),
        "resume_clean must clear stale key states latched prior to route freeze"
    );
    let immediate_steps: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let immediate_host: GameEngineHost = GameEngineHost::new(
        StepCounterScene {
            steps: Rc::clone(&immediate_steps),
            saw_key_w: Rc::new(Cell::new(false)),
        },
        1.0 / 60.0,
    );
    immediate_host.freeze();
    immediate_host.resume_clean();
    assert_eq!(immediate_host.pending_resume_defer_frames(), 0);
    assert_eq!(immediate_host.step(1.0 / 60.0), 1);
    assert_eq!(immediate_steps.get(), 1);
}

#[test]
fn render_particles_interpolated_tracks_subtick_alpha_smoothly() {
    let mut particles: ParticleSystem = ParticleSystem::with_capacity(8);
    let mut cfg: ParticleEmitterConfig = ParticleEmitterConfig::default();
    cfg.set_base_angle(0.0)
        .set_spread_rad(0.0)
        .set_min_speed(120.0)
        .set_max_speed(120.0)
        .set_min_life(1.0)
        .set_max_life(1.0)
        .set_drag(0.0)
        .set_start_size(4.0)
        .set_end_size(8.0)
        .set_start_color(Color::rgba(255, 255, 255, 255))
        .set_end_color(Color::rgba(255, 255, 255, 255));
    particles.emit_burst(Point::new(100.0, 60.0), 1, cfg);
    let fixed_dt: f32 = 1.0 / 60.0;
    let _: usize = particles.update(fixed_dt);
    let mut cam: Camera2D = Camera2D::default();
    cam.set_position(Point::new(100.0, 60.0)).set_zoom(1.0);
    let bounds: Rect = Rect::new(0.0, 0.0, 400.0, 200.0);
    let mut centers: [f32; 3] = [0.0; 3];
    for (idx, alpha) in [0.0f32, 0.5f32, 1.0f32].into_iter().enumerate() {
        let mut dl: DisplayList = DisplayList::default();
        let mut ctx: GameRenderContext<'_> = GameRenderContext::new(bounds, &mut dl);
        let drawn: usize = ctx.render_particles_interpolated(&particles, &cam, alpha, fixed_dt);
        assert_eq!(drawn, 1);
        let cx: f32 = dl
            .get_commands()
            .iter()
            .find_map(|cmd: &DrawCommand| match cmd {
                DrawCommand::Circle { center, .. } => Some(center.get_x()),
                _ => None,
            })
            .expect("interpolated particle circle");
        centers[idx] = cx;
    }
    assert!(centers[0] < centers[1] && centers[1] < centers[2]);
    let expected_mid: f32 = (centers[0] + centers[2]) * 0.5;
    assert!((centers[1] - expected_mid).abs() < 0.05);
    assert!((centers[2] - centers[0] - 2.0).abs() < 0.05);
}

#[test]
fn renderer3d_interpolated_tsr_into_pool_blends_camera_and_restores_world() {
    let mut world: World3D = World3D::default();
    let mesh_id: usize = world.register_mesh(MeshLodChain::single_level(Mesh3D::box_mesh(
        "TestCube",
        1.8,
        1.8,
        1.8,
        false,
        PbrMaterial::default(),
    )));
    let start_tr: Transform3D = Transform3D::new(Vec3::new(0.0, 0.0, -4.0), 0.0, Vec3::splat(1.0));
    let obj_idx: usize =
        world.spawn_object("DynCube", mesh_id, start_tr, PbrMaterial::default(), false);
    world.get_mut_objects()[obj_idx].set_is_dynamic(true);
    let mut cam0: Camera3D = Camera3D::default();
    cam0.set_position(Vec3::new(-1.2, 0.4, 2.0));
    world.set_camera(cam0);
    let mut snaps: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(World3DSnapshot::capture(&world, 0, false, vec![], vec![]));
    let mut cam1: Camera3D = cam0;
    cam1.set_position(Vec3::new(1.2, 0.4, 2.0));
    world.set_camera(cam1);
    let moved_tr: Transform3D = Transform3D::new(Vec3::new(1.6, 0.0, -4.0), 0.5, Vec3::splat(1.0));
    world.get_mut_objects()[obj_idx].set_transform(moved_tr);
    let next_snap: World3DSnapshot = World3DSnapshot::capture(&world, 1, false, vec![], vec![]);
    snaps.commit(next_snap);
    let mut quality: RenderQualityConfig = RenderQualityConfig::default();
    quality
        .set_anti_aliasing(AntiAliasingMode::Tsr)
        .set_resolution_scale(0.67);
    let mut renderer: Renderer3D = Renderer3D::default();
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
    let lease_mid: PooledFrameLease = renderer
        .render_world_interpolated_tsr_into_pool(
            &mut world,
            &snaps,
            0.5,
            (64, 48),
            &quality,
            (&pool, 1),
        )
        .expect("mid TSR lease");
    assert_eq!(world.get_camera(), cam1);
    assert_eq!(world.get_objects()[obj_idx].get_transform(), moved_tr);
    let mid_pixels: Vec<u8> = lease_mid.as_slice().to_vec();
    lease_mid.submit_in_flight();
    let _: usize = pool.retire_fence(1);
    let lease_end: PooledFrameLease = renderer
        .render_world_interpolated_tsr_into_pool(
            &mut world,
            &snaps,
            1.0,
            (64, 48),
            &quality,
            (&pool, 2),
        )
        .expect("end TSR lease");
    assert_ne!(mid_pixels.as_slice(), lease_end.as_slice());
    lease_end.submit_in_flight();
    let _: usize = pool.retire_fence(2);
}

#[test]
fn world3d_gpu_scene_pass_interpolates_active_perspective_and_orthographic_scene_cameras() {
    let mut world: World3D = World3D::default();
    let mesh_id: usize = world.register_mesh(MeshLodChain::single_level(Mesh3D::box_mesh(
        "cube",
        1.0,
        1.0,
        1.0,
        false,
        PbrMaterial::default(),
    )));
    let _: usize = world.spawn_object(
        "cube",
        mesh_id,
        Transform3D::default(),
        PbrMaterial::default(),
        false,
    );
    let mut cam0: Camera3D = Camera3D::default();
    cam0.set_position(Vec3::new(0.0, 2.0, 8.0));
    let mut cam1: Camera3D = cam0;
    cam1.set_position(Vec3::new(4.0, 2.0, 8.0));
    world.set_camera(cam0);
    let persp_cam: SceneCamera3D = SceneCamera3D {
        name: "persp".to_string(),
        node_id: None,
        position: Vec3::new(0.0, 2.0, 8.0),
        rotation: Quat::default(),
        projection: GltfCameraProjection::Perspective {
            yfov_rad: 60.0_f32.to_radians(),
            aspect_ratio: None,
            znear: 0.1,
            zfar: Some(100.0),
        },
    };
    let ortho_cam: SceneCamera3D = SceneCamera3D {
        name: "ortho".to_string(),
        node_id: None,
        position: Vec3::new(0.0, 2.0, 8.0),
        rotation: Quat::default(),
        projection: GltfCameraProjection::Orthographic {
            xmag: 4.0,
            ymag: 4.0,
            znear: 0.1,
            zfar: 100.0,
        },
    };
    world.get_mut_scene_cameras().push(persp_cam);
    world.get_mut_scene_cameras().push(ortho_cam);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(1);
    let quality: RenderQualityConfig = RenderQualityConfig::default();

    let static_snaps: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(World3DSnapshot::capture(&world, 0, false, vec![], vec![]));

    let mut moving_snaps: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(World3DSnapshot::capture(&world, 0, false, vec![], vec![]));
    world.set_camera(cam1);
    moving_snaps.commit(World3DSnapshot::capture(&world, 1, false, vec![], vec![]));

    assert!(world.set_active_scene_camera(Some(0)));
    let pass_persp_static: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &static_snaps,
        0.5,
        (128, 96),
        &quality,
        (&mesh_buf, &mesh_ranges),
    );
    let pass_persp_moving: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &moving_snaps,
        0.5,
        (128, 96),
        &quality,
        (&mesh_buf, &mesh_ranges),
    );
    assert_ne!(
        pass_persp_static.get_view_proj(),
        pass_persp_moving.get_view_proj()
    );

    assert!(world.set_active_scene_camera(Some(1)));
    let pass_ortho_static: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &static_snaps,
        0.5,
        (128, 96),
        &quality,
        (&mesh_buf, &mesh_ranges),
    );
    let pass_ortho_moving: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &moving_snaps,
        0.5,
        (128, 96),
        &quality,
        (&mesh_buf, &mesh_ranges),
    );
    assert_ne!(
        pass_ortho_static.get_view_proj(),
        pass_ortho_moving.get_view_proj()
    );
}

#[test]
fn game_engine3d_river_bends_and_estuaries_have_continuous_water_coverage_and_no_ground_poking() {
    let world: World3D = World3D::create_open_world_city();
    let mut water_tris: Vec<[Vec3; 3]> = Vec::new();
    for &obj_idx in world.get_city_ecosystem().get_river_water_objects().iter() {
        let obj: &SceneObject3D = &world.get_objects()[obj_idx];
        let tr: Transform3D = obj.get_transform();
        let mesh: &Mesh3D = &world.get_mesh_library()[obj.get_mesh_id()].get_levels()[0];
        let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        for &[i0, i1, i2] in mesh.get_indices().iter() {
            let p0: Vec3 = tr.transform_point(verts[i0 as usize].get_position());
            let p1: Vec3 = tr.transform_point(verts[i1 as usize].get_position());
            let p2: Vec3 = tr.transform_point(verts[i2 as usize].get_position());
            let cross_y: f32 = p1.sub(p0).cross(p2.sub(p0)).get_y();
            assert!(
                cross_y > 1.0e-5,
                "every river water triangle must be upward-facing (+Y winding), got cross_y={cross_y:.6}"
            );
            water_tris.push([p0, p1, p2]);
        }
    }
    fn point_in_tri_xz(px: f32, pz: f32, tri: &[Vec3; 3]) -> bool {
        let (ax, az): (f32, f32) = (tri[0].get_x(), tri[0].get_z());
        let (bx, bz): (f32, f32) = (tri[1].get_x(), tri[1].get_z());
        let (cx, cz): (f32, f32) = (tri[2].get_x(), tri[2].get_z());
        let e0: f32 = (bx - ax) * (pz - az) - (bz - az) * (px - ax);
        let e1: f32 = (cx - bx) * (pz - bz) - (cz - bz) * (px - bx);
        let e2: f32 = (ax - cx) * (pz - cz) - (az - cz) * (px - cx);
        let eps: f32 = 1.0e-3;
        (e0 >= -eps && e1 >= -eps && e2 >= -eps) || (e0 <= eps && e1 <= eps && e2 <= eps)
    }
    let mut bend_probes: Vec<(f32, f32)> = Vec::new();
    for &(jx, jz) in &[
        (RIVER_JUNCTION_NORTH_X, RIVER_JUNCTION_NORTH_Z),
        (RIVER_JUNCTION_SOUTH_X, RIVER_JUNCTION_SOUTH_Z),
    ] {
        for dx_i in -14..=18_i32 {
            for dz_i in -14..=14_i32 {
                let wx: f32 = jx + (dx_i as f32) * 0.9;
                let wz: f32 = jz + (dz_i as f32) * 0.9;
                if river_channel_distance(wx, wz) <= RIVER_WATER_HALF_WIDTH_M - 0.15 {
                    bend_probes.push((wx, wz));
                }
            }
        }
    }
    assert!(bend_probes.len() >= 200);
    for &(wx, wz) in bend_probes.iter() {
        let hit_count: usize = water_tris
            .iter()
            .filter(|tri: &&[Vec3; 3]| point_in_tri_xz(wx, wz, tri))
            .count();
        assert!(
            hit_count >= 1,
            "missing river water coverage at bend point ({wx:.2}, {wz:.2}), d_river={:.2}",
            river_channel_distance(wx, wz)
        );
    }
    for &sign_z in &[-1.0_f32, 1.0_f32] {
        let prev_d: f32 = river_channel_distance(RIVER_JUNCTION_NORTH_X, sign_z * 273.5);
        let next_d: f32 = river_channel_distance(RIVER_JUNCTION_NORTH_X, sign_z * 274.5);
        assert!(
            (next_d - prev_d).abs() < 1.25,
            "river_channel_distance must be continuous across |z|=274 (prev={prev_d:.2}, next={next_d:.2})"
        );
        let signed_est: f32 = river_signed_distance(
            40.0,
            sign_z * RIVER_ESTUARY_ABS_Z + 4.5 * (40.0_f32 * 0.032).sin(),
        );
        assert!(
            signed_est < -8.0,
            "river_signed_distance must treat both north and south estuary centerlines as deep open water (sign={sign_z}, sd={signed_est:.2})"
        );
    }
    let ground_obj: &SceneObject3D = world
        .get_objects()
        .iter()
        .find(|obj: &&SceneObject3D| obj.get_name().as_str() == "city_ground")
        .unwrap();
    let ground_tr: Transform3D = ground_obj.get_transform();
    let ground_mesh: &Mesh3D = &world.get_mesh_library()[ground_obj.get_mesh_id()].get_levels()[0];
    let g_verts: &[Vertex3D] = ground_mesh.get_vertices().as_slice();
    let mut ground_tris: Vec<[Vec3; 3]> = Vec::with_capacity(ground_mesh.get_indices().len());
    for &[i0, i1, i2] in ground_mesh.get_indices().iter() {
        ground_tris.push([
            ground_tr.transform_point(g_verts[i0 as usize].get_position()),
            ground_tr.transform_point(g_verts[i1 as usize].get_position()),
            ground_tr.transform_point(g_verts[i2 as usize].get_position()),
        ]);
    }
    fn sample_ground_mesh_y(ground_tris: &[[Vec3; 3]], wx: f32, wz: f32) -> Option<f32> {
        for tri in ground_tris.iter() {
            if !point_in_tri_xz(wx, wz, tri) {
                continue;
            }
            let (ax, az): (f32, f32) = (tri[0].get_x(), tri[0].get_z());
            let (bx, bz): (f32, f32) = (tri[1].get_x(), tri[1].get_z());
            let (cx, cz): (f32, f32) = (tri[2].get_x(), tri[2].get_z());
            let denom: f32 = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
            if denom.abs() < 1.0e-7 {
                continue;
            }
            let w0: f32 = ((bz - cz) * (wx - cx) + (cx - bx) * (wz - cz)) / denom;
            let w1: f32 = ((cz - az) * (wx - cx) + (ax - cx) * (wz - cz)) / denom;
            let w2: f32 = 1.0 - w0 - w1;
            return Some(w0 * tri[0].get_y() + w1 * tri[1].get_y() + w2 * tri[2].get_y());
        }
        None
    }
    for z_step in -260..=260_i32 {
        if z_step % 8 != 0 {
            continue;
        }
        let wz: f32 = z_step as f32;
        let wx: f32 = river_center_x(wz);
        let gy: f32 = sample_ground_mesh_y(&ground_tris, wx, wz).unwrap();
        assert!(
            gy < RIVER_WATER_SURFACE_ELEV - 0.5,
            "city_ground mesh chord must not poke through main river water at ({wx:.2}, {wz:.2}): gy={gy:.3}"
        );
    }
    for &sign_z in &[-1.0_f32, 1.0_f32] {
        for x_step in -76..=152_i32 {
            if x_step % 8 != 0 {
                continue;
            }
            let wx: f32 = x_step as f32;
            let wz: f32 = sign_z * RIVER_ESTUARY_ABS_Z + 4.5 * (wx * 0.032).sin();
            let gy: f32 = sample_ground_mesh_y(&ground_tris, wx, wz).unwrap();
            assert!(
                gy < RIVER_WATER_SURFACE_ELEV - 0.08,
                "city_ground mesh chord must stay below estuary water at ({wx:.2}, {wz:.2}): gy={gy:.3}"
            );
        }
    }
}

#[test]
fn game_engine3d_drivable_mountains_realistic_trees_clouds_and_granite_crags() {
    assert_eq!(mountain_terrain_height(0.0, 0.0), 0.0);
    assert_eq!(mountain_terrain_height(-92.0, 0.0), 0.0);
    assert_eq!(mountain_terrain_height(200.0, 0.0), 0.0);
    let mut peak_west: f32 = 0.0;
    let mut peak_ns: f32 = 0.0;
    let mut max_slope: f32 = 0.0;
    let mut x_cur: f32 = -372.0;
    while x_cur <= -148.0 {
        let mut z_cur: f32 = -440.0;
        while z_cur <= 440.0 {
            let h: f32 = mountain_terrain_height(x_cur, z_cur);
            peak_west = peak_west.max(h);
            let dhx: f32 = (mountain_terrain_height(x_cur + 1.0, z_cur)
                - mountain_terrain_height(x_cur - 1.0, z_cur))
                * 0.5;
            let dhz: f32 = (mountain_terrain_height(x_cur, z_cur + 1.0)
                - mountain_terrain_height(x_cur, z_cur - 1.0))
                * 0.5;
            max_slope = max_slope.max(dhx.hypot(dhz));
            z_cur += 12.0;
        }
        x_cur += 12.0;
    }
    for &z_head in &[-420.0_f32, 420.0_f32] {
        for x_i in -120..=80_i32 {
            if x_i % 20 == 0 {
                peak_ns = peak_ns.max(mountain_terrain_height(x_i as f32, z_head));
            }
        }
    }
    assert!(
        peak_west >= 46.0,
        "western mountain range must reach >=46m summit height, got {peak_west:.2}"
    );
    assert!(
        peak_ns >= 30.0,
        "north/south headland mountains must reach >=30m height, got {peak_ns:.2}"
    );
    assert!(
        max_slope <= 0.44,
        "mountain slopes must stay smoothly climbable (<=24 deg), got max_slope={max_slope:.3}"
    );
    let mut world: World3D = World3D::create_open_world_city();
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut drive_input: InputState = InputState::new();
    drive_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let pass_start: Transform3D =
        Transform3D::new(Vec3::new(-118.0, 0.0, 0.0), FRAC_PI_2, Vec3::splat(1.1));
    assert!(world.teleport_object(car_idx, pass_start));
    let mut peak_car_y: f32 = 0.0;
    let mut saw_positive_pitch: bool = false;
    for _ in 0..320usize {
        world.step_simulation(1.0 / 60.0, &drive_input, &actions);
        let car_tr: Transform3D = world.get_objects()[car_idx].get_transform();
        let car_pos: Vec3 = car_tr.get_position();
        peak_car_y = peak_car_y.max(car_pos.get_y());
        let fwd_world: Vec3 = car_tr.get_rotation().rotate_vec3(Vec3::new(0.0, 0.0, -1.0));
        if fwd_world.get_y() > 0.08 {
            saw_positive_pitch = true;
        }
        let cam_pos: Vec3 = world.get_camera().get_position();
        let cam_ground: f32 = city_terrain_height(cam_pos.get_x(), cam_pos.get_z());
        assert!(
            cam_pos.get_y() >= cam_ground + 0.8,
            "chase camera must never clip below mountain terrain (cam_y={:.2}, ground_y={:.2})",
            cam_pos.get_y(),
            cam_ground
        );
    }
    assert!(
        peak_car_y >= 15.0 && saw_positive_pitch,
        "car must drive through open west pass and climb mountain slopes (peak_y={peak_car_y:.2}, pitch_ok={saw_positive_pitch})"
    );
    let mut cloud_min_y: f32 = f32::INFINITY;
    let mut crag_count: usize = 0;
    let mut boulder_count: usize = 0;
    let mut palm_foliage_count: usize = 0;
    for obj in world.get_objects().iter() {
        let name: &str = obj.get_name().as_str();
        if name.starts_with("eco_cloud_") {
            cloud_min_y = cloud_min_y.min(obj.get_transform().get_position().get_y());
        } else if name.starts_with("eco_coastal_hill_") {
            crag_count += 1;
            assert_eq!(
                obj.get_material().get_surface_detail(),
                SurfaceDetailMode::None,
                "mountain granite crags must not use OrganicFoliage wind sway"
            );
        } else if name.starts_with("eco_river_boulder_") {
            boulder_count += 1;
            assert_eq!(
                obj.get_material().get_surface_detail(),
                SurfaceDetailMode::None,
                "river boulders must not use StoneCobble brick grid detail"
            );
        } else if name.starts_with("palm_") {
            assert_eq!(
                obj.get_material().get_surface_detail(),
                SurfaceDetailMode::OrganicFoliage,
                "coastal palms must enable OrganicFoliage frond sway"
            );
            palm_foliage_count += 1;
        }
    }
    assert!(
        cloud_min_y >= 145.0,
        "clouds must sit at realistic altitude >=145m, got {cloud_min_y:.1}"
    );
    assert!(
        crag_count >= 8 && boulder_count >= 8 && palm_foliage_count >= 6,
        "expected >=8 crags, >=8 boulders, >=6 palms, got crags={crag_count}, boulders={boulder_count}, palms={palm_foliage_count}"
    );
    assert!(
        MSL_GPU_SCENE_SHADER
            .contains("is_leaf = (v.color_submat.w < 0.5) || (v.color_submat.w > 2.5)")
    );
    assert!(
        MSL_GPU_SCENE_SHADER.contains("in.detail_mode > 6.5 && in.detail_mode < 7.5 && !is_front")
    );
    let glsl_src: &str = include_str!("../../src/platform/backend/const.rs");
    assert!(glsl_src.contains("v_detail_mode > 6.5 && v_detail_mode < 7.5 && !gl_FrontFacing"));
    let hlsl_src: &str = include_str!("../../src/platform/windows/const.rs");
    assert!(hlsl_src.contains("detail_mode > 6.5 && detail_mode < 7.5 && !is_front"));
}

#[test]
fn game_engine3d_srgb_to_linear_color_decoding_eliminates_double_gamma() {
    let black: Vec3 = Vec3::from_color(Color::rgb(0, 0, 0));
    let white: Vec3 = Vec3::from_color(Color::rgb(255, 255, 255));
    let mid_gray: Vec3 = Vec3::from_color(Color::rgb(128, 128, 128));
    let dark_charcoal: Vec3 = Vec3::from_color(Color::hex(0x282A2D));
    assert!(
        black.get_x().abs() < 1.0e-6
            && black.get_y().abs() < 1.0e-6
            && black.get_z().abs() < 1.0e-6
    );
    assert!(
        (white.get_x() - 1.0).abs() < 1.0e-5
            && (white.get_y() - 1.0).abs() < 1.0e-5
            && (white.get_z() - 1.0).abs() < 1.0e-5
    );
    assert!(
        (mid_gray.get_x() - 0.215_86).abs() < 0.01,
        "sRGB 128 must decode to linear ~0.2159 instead of raw 0.502, got {:.4}",
        mid_gray.get_x()
    );
    assert!(
        dark_charcoal.get_x() < 0.03
            && dark_charcoal.get_y() < 0.03
            && dark_charcoal.get_z() < 0.035,
        "dark charcoal #282A2D must decode to true dark linear < 0.035, got ({:.4}, {:.4}, {:.4})",
        dark_charcoal.get_x(),
        dark_charcoal.get_y(),
        dark_charcoal.get_z()
    );
    let mut prev_lin: f32 = -1.0;
    for byte_val in 0u8..=255u8 {
        let lin: f32 = Vec3::from_color(Color::rgb(byte_val, byte_val, byte_val)).get_x();
        assert!(
            lin > prev_lin,
            "sRGB->linear LUT must be strictly monotonic at {byte_val}: {lin} <= {prev_lin}"
        );
        prev_lin = lin;
    }
}

#[test]
fn game_engine3d_racing_world_photorealistic_pbr_albedo_and_lighting_calibration() {
    let luma_of: fn(Vec3) -> f32 =
        |rgb: Vec3| -> f32 { 0.2126 * rgb.get_x() + 0.7152 * rgb.get_y() + 0.0722 * rgb.get_z() };
    let chroma_of: fn(Vec3) -> f32 = |rgb: Vec3| -> f32 {
        let hi: f32 = rgb.get_x().max(rgb.get_y()).max(rgb.get_z());
        let lo: f32 = rgb.get_x().min(rgb.get_y()).min(rgb.get_z());
        hi - lo
    };
    let mut world: World3D = World3D::create_open_world_city();
    let sunset_sun: DirectionalLight3D = world.get_sun();
    let sunset_hor: Vec3 = sunset_sun.get_sky_horizon();
    assert!(
        sunset_hor.get_x() > sunset_hor.get_y() * 1.5
            && sunset_hor.get_x() > sunset_hor.get_z() * 1.5,
        "GoldenSunset horizon must be warm sunset coral-amber (R >> G, B), got ({:.3}, {:.3}, {:.3})",
        sunset_hor.get_x(),
        sunset_hor.get_y(),
        sunset_hor.get_z()
    );
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let midnight_hor: Vec3 = world.get_sun().get_sky_horizon();
    assert!(
        midnight_hor.get_z() > midnight_hor.get_x() && midnight_hor.get_z() < 0.30,
        "Midnight horizon must be dramatic twilight indigo sky, got ({:.3}, {:.3}, {:.3})",
        midnight_hor.get_x(),
        midnight_hor.get_y(),
        midnight_hor.get_z()
    );
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let _: TimeOfDayPreset3D = world.cycle_time_of_day_preset();
    let mut checked_road: bool = false;
    let mut checked_traffic: usize = 0;
    let mut checked_foliage: usize = 0;
    let mut checked_cherry: usize = 0;
    let mut checked_buildings: usize = 0;
    let mut checked_lamps: usize = 0;
    for obj in world.get_objects().iter() {
        let name: &str = obj.get_name().as_str();
        let mat: PbrMaterial = obj.get_material();
        let rgb: Vec3 = mat.get_base_color();
        let luma: f32 = luma_of(rgb);
        if name == "city_ground" {
            checked_road = true;
            assert!(
                (0.040..=0.110).contains(&luma),
                "wet boulevard asphalt base linear luminance must match restored v0.61.0 [0.040, 0.110], got {luma:.4}"
            );
            assert!(
                mat.get_roughness() <= 0.35 && mat.get_reflectivity() >= 0.50,
                "boulevard asphalt must preserve glossy wet-puddle reflection sheen, got r={:.3} refl={:.3}",
                mat.get_roughness(),
                mat.get_reflectivity()
            );
        } else if name.starts_with("ai_traffic_") {
            checked_traffic += 1;
            assert!(
                mat.get_metallic() <= 0.60,
                "traffic car {name} must use realistic automotive clearcoat metallic <= 0.60, got {:.3}",
                mat.get_metallic()
            );
            assert!(
                (0.12..=0.24).contains(&mat.get_roughness()),
                "traffic car {name} roughness must be glossy automotive clearcoat, got {:.3}",
                mat.get_roughness()
            );
            let is_neon_cyan: bool = rgb.get_z() > 0.45 && rgb.get_y() > 0.35 && rgb.get_x() < 0.12;
            let is_neon_lime: bool = rgb.get_y() > 0.35 && rgb.get_x() < 0.08 && rgb.get_z() < 0.15;
            let is_neon_magenta: bool =
                rgb.get_x() > 0.45 && rgb.get_z() > 0.30 && rgb.get_y() < 0.15;
            assert!(
                !is_neon_cyan && !is_neon_lime && !is_neon_magenta,
                "traffic car {name} has unrealistic neon/cartoon paint ({:.3}, {:.3}, {:.3})",
                rgb.get_x(),
                rgb.get_y(),
                rgb.get_z()
            );
        } else if name.starts_with("palm_")
            || name.starts_with("waterfront_palm_")
            || name.starts_with("eco_tree_oak_")
            || name.starts_with("eco_tree_cypress_")
            || name.starts_with("eco_tree_willow_")
            || name.starts_with("eco_tree_pine_")
            || name.starts_with("eco_shrub_")
            || name.starts_with("eco_boxwood_hedge_")
            || name.starts_with("eco_grass_clump_")
        {
            checked_foliage += 1;
            assert!(
                (0.020..=0.220).contains(&luma),
                "foliage {name} linear luminance must be natural botanical [0.020, 0.220], got {luma:.4}"
            );
            assert!(
                rgb.get_y() <= 0.25 && rgb.get_y() > rgb.get_z() * 1.40,
                "foliage {name} must be natural muted chlorophyll green (not neon/mint), got ({:.4}, {:.4}, {:.4})",
                rgb.get_x(),
                rgb.get_y(),
                rgb.get_z()
            );
            assert!(
                mat.get_roughness() >= 0.55 && mat.get_metallic() <= 0.08,
                "foliage {name} must be matte dielectric, got m={:.2} r={:.2}",
                mat.get_metallic(),
                mat.get_roughness()
            );
        } else if name.starts_with("eco_tree_cherry_") {
            checked_cherry += 1;
            assert!(
                rgb.get_y() > 0.25 && chroma_of(rgb) < 0.35,
                "cherry blossom {name} must be soft natural sakura blush (not neon pink), got ({:.4}, {:.4}, {:.4})",
                rgb.get_x(),
                rgb.get_y(),
                rgb.get_z()
            );
        } else if name.starts_with("tower_")
            || name.starts_with("landmark_tower_")
            || name.starts_with("eco_perimeter_bldg_")
        {
            checked_buildings += 1;
            if mat.get_metallic() < 0.55 {
                assert!(
                    (0.05..=0.55).contains(&luma),
                    "masonry/stone building {name} linear luminance must be grounded [0.05, 0.55], got {luma:.4}"
                );
            } else {
                assert!(
                    luma <= 0.18,
                    "glass curtain-wall building {name} must have dark realistic diffuse albedo <= 0.18, got {luma:.4}"
                );
            }
        } else if name.starts_with("lamp_head_") || name.starts_with("arch_glow_") {
            checked_lamps += 1;
            assert!(
                rgb.get_x() >= rgb.get_y() * 0.90 && rgb.get_x() >= rgb.get_z() * 1.05,
                "streetlamp/arch {name} must emit natural warm roadway light (no neon cyan/pink), got ({:.3}, {:.3}, {:.3})",
                rgb.get_x(),
                rgb.get_y(),
                rgb.get_z()
            );
        }
    }
    assert!(checked_road, "must audit city_ground road material");
    assert!(checked_traffic >= 8, "must audit all AI traffic vehicles");
    assert!(
        checked_foliage >= 20,
        "must audit city trees, shrubs, and grass"
    );
    assert!(checked_cherry >= 1, "must audit cherry blossom trees");
    assert!(
        checked_buildings >= 20,
        "must audit city towers and buildings"
    );
    assert!(
        checked_lamps >= 8,
        "must audit streetlamps and overhead arches"
    );
    for style in [
        HeroVehicleStyle::AventadorV12,
        HeroVehicleStyle::ShelbyCobra,
    ] {
        let hero_mat: PbrMaterial = World3D::hero_vehicle_material(style);
        let hero_rgb: Vec3 = hero_mat.get_base_color();
        let hero_luma: f32 = luma_of(hero_rgb);
        assert!(
            (0.02..=0.35).contains(&hero_luma) && hero_rgb.get_x() < 0.85,
            "hero vehicle {style:?} paint must be photorealistic automotive finish, got ({:.3}, {:.3}, {:.3})",
            hero_rgb.get_x(),
            hero_rgb.get_y(),
            hero_rgb.get_z()
        );
        assert!(
            (0.28..=0.55).contains(&hero_mat.get_metallic())
                && (0.10..=0.20).contains(&hero_mat.get_roughness()),
            "hero vehicle {style:?} must have metallic clearcoat PBR parameters, got m={:.2} r={:.2}",
            hero_mat.get_metallic(),
            hero_mat.get_roughness()
        );
    }
    let lambo_mesh: Mesh3D = Mesh3D::lamborghini_revuelto(
        "audit_lambo",
        World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12),
    );
    let sub_mats: &[PbrMaterial] = lambo_mesh.get_sub_materials().as_slice();
    let glass_luma: f32 = luma_of(sub_mats[0].get_base_color());
    let tire_rgb: Vec3 = sub_mats[1].get_base_color();
    let tire_luma: f32 = luma_of(tire_rgb);
    let rim_rgb: Vec3 = sub_mats[2].get_base_color();
    let tail_rgb: Vec3 = sub_mats[4].get_base_color();
    assert!(
        glass_luma < 0.05 && sub_mats[0].get_roughness() <= 0.10,
        "automotive cabin glass must be dark tinted glossy, got luma={glass_luma:.4}"
    );
    assert!(
        (0.015..=0.050).contains(&tire_luma)
            && chroma_of(tire_rgb) < 0.010
            && sub_mats[1].get_roughness() >= 0.82,
        "vulcanized rubber tire must be neutral dark matte charcoal [0.015, 0.050], got luma={tire_luma:.4} rgb=({:.4},{:.4},{:.4})",
        tire_rgb.get_x(),
        tire_rgb.get_y(),
        tire_rgb.get_z()
    );
    assert!(
        sub_mats[2].get_metallic() >= 0.85
            && (0.16..=0.34).contains(&sub_mats[2].get_roughness())
            && chroma_of(rim_rgb) < 0.06,
        "forged alloy rim must be neutral brushed metallic aluminum, got m={:.2} r={:.2} rgb=({:.3},{:.3},{:.3})",
        sub_mats[2].get_metallic(),
        sub_mats[2].get_roughness(),
        rim_rgb.get_x(),
        rim_rgb.get_y(),
        rim_rgb.get_z()
    );
    assert!(
        tail_rgb.get_x() > tail_rgb.get_y() * 4.0 && tail_rgb.get_x() > tail_rgb.get_z() * 4.0,
        "taillight must be deep ruby red rather than hot pink, got ({:.3}, {:.3}, {:.3})",
        tail_rgb.get_x(),
        tail_rgb.get_y(),
        tail_rgb.get_z()
    );
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let frame: ImageBuffer = renderer.render_world(&mut world, 240, 135, &quality);
    let pixels: &[u8] = frame.get_pixels();
    let px_count: f64 =
        ((frame.get_width() as usize) * (frame.get_height() as usize)).max(1) as f64;
    let mut sum_luma: f64 = 0.0;
    let mut sum_sq: f64 = 0.0;
    for chunk in pixels.as_chunks::<4>().0 {
        let px_luma: f64 =
            0.2126 * (chunk[0] as f64) + 0.7152 * (chunk[1] as f64) + 0.0722 * (chunk[2] as f64);
        sum_luma += px_luma;
        sum_sq += px_luma * px_luma;
    }
    let mean_luma: f64 = sum_luma / px_count;
    let std_luma: f64 = (sum_sq / px_count - mean_luma * mean_luma).max(0.0).sqrt();
    assert!(
        (35.0..=195.0).contains(&mean_luma) && std_luma > 14.0,
        "rendered photorealistic racing frame must have balanced exposure and contrast (mean={mean_luma:.1}, std={std_luma:.1})"
    );
}

#[test]
fn game_engine3d_terrain_mesh_zero_seam_clipping_and_camera_anti_underground() {
    let mut world: World3D = World3D::create_open_world_city();
    let ground_obj: &SceneObject3D = world
        .get_objects()
        .iter()
        .find(|obj: &&SceneObject3D| obj.get_name().as_str() == "city_ground")
        .unwrap();
    let ground_tr: Transform3D = ground_obj.get_transform();
    let ground_mesh: &Mesh3D = &world.get_mesh_library()[ground_obj.get_mesh_id()].get_levels()[0];
    let g_verts: &[Vertex3D] = ground_mesh.get_vertices().as_slice();
    let mut ground_tris: Vec<[Vec3; 3]> = Vec::with_capacity(ground_mesh.get_indices().len());
    for &[i0, i1, i2] in ground_mesh.get_indices().iter() {
        ground_tris.push([
            ground_tr.transform_point(g_verts[i0 as usize].get_position()),
            ground_tr.transform_point(g_verts[i1 as usize].get_position()),
            ground_tr.transform_point(g_verts[i2 as usize].get_position()),
        ]);
    }
    let sample_mesh_y: fn(&[[Vec3; 3]], f32, f32) -> Option<f32> =
        |tris: &[[Vec3; 3]], wx: f32, wz: f32| -> Option<f32> {
            for tri in tris.iter() {
                let (ax, az): (f32, f32) = (tri[0].get_x(), tri[0].get_z());
                let (bx, bz): (f32, f32) = (tri[1].get_x(), tri[1].get_z());
                let (cx, cz): (f32, f32) = (tri[2].get_x(), tri[2].get_z());
                let denom: f32 = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
                if denom.abs() < 1.0e-7 {
                    continue;
                }
                let w0: f32 = ((bz - cz) * (wx - cx) + (cx - bx) * (wz - cz)) / denom;
                let w1: f32 = ((cz - az) * (wx - cx) + (ax - cx) * (wz - cz)) / denom;
                let w2: f32 = 1.0 - w0 - w1;
                if w0 >= -1.0e-4 && w1 >= -1.0e-4 && w2 >= -1.0e-4 {
                    return Some(w0 * tri[0].get_y() + w1 * tri[1].get_y() + w2 * tri[2].get_y());
                }
            }
            None
        };
    for &(wx, wz) in &[
        (-146.0_f32, 0.0_f32),
        (-147.5_f32, 120.0_f32),
        (-144.0_f32, -200.0_f32),
        (0.0_f32, -300.0_f32),
        (0.0_f32, 300.0_f32),
        (-40.0_f32, 298.0_f32),
    ] {
        let gy: f32 = sample_mesh_y(&ground_tris, wx, wz).unwrap();
        assert!(
            gy.abs() < 1.0e-4,
            "flat city near mountain seam must stay exactly flat at y=0 (wx={wx:.1}, wz={wz:.1}, gy={gy:.4})"
        );
    }
    for &(wx, wz) in &[
        (-156.0_f32, 12.0_f32),
        (-188.0_f32, -45.0_f32),
        (-245.0_f32, 80.0_f32),
        (-315.0_f32, -160.0_f32),
        (-80.0_f32, -335.0_f32),
        (-65.0_f32, 360.0_f32),
    ] {
        let mesh_y: f32 = sample_mesh_y(&ground_tris, wx, wz).unwrap();
        let grid_y: f32 = city_ground_mesh_surface_height(wx, wz);
        assert!(
            (mesh_y - grid_y).abs() < 1.0e-3,
            "city_ground_mesh_surface_height must match rendered triangle surface at ({wx:.1}, {wz:.1}): mesh={mesh_y:.4}, grid={grid_y:.4}"
        );
    }
    let car_idx: usize = world.vehicle_index().unwrap();
    let actions: ActionMap = ActionMap::default();
    let wid: WindowId = WindowId::new(1);
    let mut drive_input: InputState = InputState::new();
    drive_input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    assert!(world.teleport_object(
        car_idx,
        Transform3D::new(Vec3::new(-140.0, 0.0, 14.0), FRAC_PI_2, Vec3::splat(1.1)),
    ));
    let low_cam: Camera3D = Camera3D {
        position: Vec3::new(-185.0, 0.2, 14.0),
        yaw: -FRAC_PI_2,
        pitch: 0.0,
        fov_deg: 60.0,
        near: 0.3,
        far: 560.0,
    };
    world.set_camera(low_cam);
    for mode in [
        CameraMode3D::Chase,
        CameraMode3D::Orbit,
        CameraMode3D::CinematicDolly,
        CameraMode3D::Aerial,
    ] {
        world.set_camera_mode_enum(mode);
        for _ in 0..45usize {
            world.step_simulation(1.0 / 60.0, &drive_input, &actions);
            let car_pos: Vec3 = world.get_objects()[car_idx].get_transform().get_position();
            let car_mesh_y: f32 = city_ground_mesh_surface_height(car_pos.get_x(), car_pos.get_z());
            assert!(
                car_pos.get_y() >= car_mesh_y - 0.02,
                "car chassis must never clip below rendered terrain surface (mode={mode:?}, car_y={:.3}, mesh_y={car_mesh_y:.3})",
                car_pos.get_y()
            );
            let cam_pos: Vec3 = world.get_camera().get_position();
            let cam_floor: f32 = city_terrain_height(cam_pos.get_x(), cam_pos.get_z())
                .max(city_terrain_height(cam_pos.get_x() + 0.75, cam_pos.get_z()))
                .max(city_terrain_height(cam_pos.get_x() - 0.75, cam_pos.get_z()))
                .max(city_terrain_height(cam_pos.get_x(), cam_pos.get_z() + 0.75))
                .max(city_terrain_height(cam_pos.get_x(), cam_pos.get_z() - 0.75));
            assert!(
                cam_pos.get_y() >= cam_floor + 1.45,
                "camera must stay strictly above rendered terrain footprint after lerp (mode={mode:?}, cam_y={:.3}, floor={cam_floor:.3})",
                cam_pos.get_y()
            );
        }
    }
}

#[test]
fn game_engine3d_clear_sunlit_air_low_fog_and_coastal_water_ripple_contrast() {
    let mut world: World3D = World3D::create_open_world_city();
    let clear_fog: f32 = world.effective_fog_density(true);
    assert!(
        clear_fog <= 0.0030,
        "ClearSunny atmospheric fog density must match restored v0.61.0 (<= 0.0030), got {clear_fog:.6}"
    );
    let sunset_sun: DirectionalLight3D = world.get_sun();
    let sunset_zenith: Vec3 = sunset_sun.get_sky_zenith();
    assert!(
        sunset_zenith.get_z() > sunset_zenith.get_x() * 3.0 && sunset_zenith.get_z() >= 0.12,
        "GoldenSunset upper sky must be deep twilight cobalt-indigo, got ({:.3}, {:.3}, {:.3})",
        sunset_zenith.get_x(),
        sunset_zenith.get_y(),
        sunset_zenith.get_z()
    );
    let _: f32 = world.set_time_of_day_preset(TimeOfDayPreset3D::BrightNoon);
    let noon_sun: DirectionalLight3D = world.get_sun();
    let noon_hor: Vec3 = noon_sun.get_sky_horizon();
    assert!(
        noon_hor.get_z() > noon_hor.get_x() * 1.4 && noon_hor.get_z() >= 0.85,
        "BrightNoon horizon must be crisp light-blue daylight air, got ({:.3}, {:.3}, {:.3})",
        noon_hor.get_x(),
        noon_hor.get_y(),
        noon_hor.get_z()
    );
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let frame_noon: ImageBuffer = renderer.render_world(&mut world, 240, 135, &quality);
    let pixels: &[u8] = frame_noon.get_pixels();
    let px_count: f64 =
        ((frame_noon.get_width() as usize) * (frame_noon.get_height() as usize)).max(1) as f64;
    let mut sum_luma: f64 = 0.0;
    let mut sum_sq: f64 = 0.0;
    for chunk in pixels.as_chunks::<4>().0 {
        let luma: f64 =
            0.2126 * (chunk[0] as f64) + 0.7152 * (chunk[1] as f64) + 0.0722 * (chunk[2] as f64);
        sum_luma += luma;
        sum_sq += luma * luma;
    }
    let mean_luma: f64 = sum_luma / px_count;
    let std_luma: f64 = (sum_sq / px_count - mean_luma * mean_luma).max(0.0).sqrt();
    assert!(
        (45.0..=210.0).contains(&mean_luma) && std_luma > 22.0,
        "BrightNoon clear-air frame must have crisp contrast without murky haze washout (mean={mean_luma:.1}, std={std_luma:.1})"
    );
    let mut bay_cam: Camera3D = world.get_camera();
    bay_cam.set_position(Vec3::new(146.0, 5.0, 10.0));
    bay_cam.set_yaw(0.0);
    bay_cam.set_pitch(-0.24);
    world.set_camera(bay_cam);
    let water_t0: ImageBuffer = renderer.render_world(&mut world, 200, 112, &quality);
    world.set_world_time_secs(world.get_world_time_secs() + 1.1);
    let water_t1: ImageBuffer = renderer.render_world(&mut world, 200, 112, &quality);
    let mut diff_px: usize = 0;
    for (p0, p1) in water_t0
        .get_pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(water_t1.get_pixels().as_chunks::<4>().0.iter())
    {
        let delta: i32 = (p0[0] as i32 - p1[0] as i32).abs()
            + (p0[1] as i32 - p1[1] as i32).abs()
            + (p0[2] as i32 - p1[2] as i32).abs();
        if delta >= 4 {
            diff_px += 1;
        }
    }
    assert!(
        diff_px >= 600,
        "coastal bay water must animate crisp surface ripples over time (diff_px={diff_px})"
    );
    let bw: usize = water_t0.get_width() as usize;
    let bh: usize = water_t0.get_height() as usize;
    let bpx: &[u8] = water_t0.get_pixels();
    let mut sea_r: f64 = 0.0;
    let mut sea_g: f64 = 0.0;
    let mut sea_b: f64 = 0.0;
    let mut sea_n: usize = 0;
    for py in ((bh * 55) / 100)..((bh * 92) / 100) {
        for pxx in ((bw * 15) / 100)..((bw * 85) / 100) {
            let idx: usize = (py * bw + pxx) * 4;
            sea_r += bpx[idx] as f64;
            sea_g += bpx[idx + 1] as f64;
            sea_b += bpx[idx + 2] as f64;
            sea_n += 1;
        }
    }
    let sea_d: f64 = sea_n.max(1) as f64;
    let avg_sea_r: f64 = sea_r / sea_d;
    let avg_sea_g: f64 = sea_g / sea_d;
    let avg_sea_b: f64 = sea_b / sea_d;
    let avg_sea_luma: f64 = 0.2126 * avg_sea_r + 0.7152 * avg_sea_g + 0.0722 * avg_sea_b;
    assert!(
        avg_sea_luma > 68.0 && avg_sea_b > 95.0 && avg_sea_g > 75.0 && avg_sea_b > avg_sea_r * 1.25,
        "coastal bay sea surface must be luminous turquoise-blue rather than dark/black (luma={avg_sea_luma:.1}, rgb=({avg_sea_r:.1},{avg_sea_g:.1},{avg_sea_b:.1}))"
    );
}

#[test]
fn game_math_mesh_physics_and_renderers_survive_nan_oob_and_degenerate_inputs() {
    let inf_vec: Vec3 = Vec3::new(f32::INFINITY, 0.0, 0.0).normalize();
    let nan_vec: Vec3 = Vec3::splat(f32::NAN).normalize();
    assert!(
        inf_vec.get_x().is_finite()
            && inf_vec.get_y().is_finite()
            && inf_vec.get_z().is_finite()
            && (inf_vec.length() - 1.0).abs() < 1e-4,
        "Vec3::normalize must guard Infinity into finite unit fallback, got {:?}",
        inf_vec
    );
    assert!(
        nan_vec.get_x().is_finite()
            && nan_vec.get_y().is_finite()
            && nan_vec.get_z().is_finite()
            && (nan_vec.length() - 1.0).abs() < 1e-4,
        "Vec3::normalize must guard NaN into finite unit fallback, got {:?}",
        nan_vec
    );
    let inf_q: Quat = Quat::from_xyzw(f32::INFINITY, 0.0, 0.0, 1.0).normalize();
    let nan_q: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), f32::NAN);
    assert_eq!(inf_q, Quat::identity());
    assert_eq!(nan_q, Quat::identity());
    let deg_proj: Mat4 = Mat4::perspective(f32::NAN, 0.0, 5.0, 5.0);
    for elem in deg_proj.get_elements() {
        assert!(
            elem.is_finite(),
            "Mat4::perspective must produce finite elements"
        );
    }
    let mut bad_cam: Camera3D = Camera3D::default();
    bad_cam.set_position(Vec3::splat(f32::NAN));
    bad_cam.set_fov_deg(f32::INFINITY);
    bad_cam.set_near(10.0);
    bad_cam.set_far(2.0);
    let bad_vp: Mat4 = bad_cam.view_projection(f32::NAN);
    for elem in bad_vp.get_elements() {
        assert!(
            elem.is_finite(),
            "Camera3D::view_projection must never emit NaN/Inf"
        );
    }
    let dirty_verts: Vec<Vertex3D> = vec![
        Vertex3D::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        Vertex3D::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        Vertex3D::new(Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)),
        Vertex3D::new(Vec3::new(f32::NAN, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
    ];
    let dirty_indices: Vec<[u32; 3]> = vec![[0, 1, 2], [0, 1, 999], [500, 501, 502]];
    let safe_mesh: Mesh3D = Mesh3D::from_parts(
        String::from("dirty_test"),
        dirty_verts,
        dirty_indices,
        PbrMaterial::default(),
    );
    assert_eq!(
        safe_mesh.get_indices().len(),
        1,
        "Mesh3D::from_parts must filter out-of-bounds triangles at construction"
    );
    assert!(safe_mesh.get_bounds().get_min().get_x().is_finite());
    assert!(safe_mesh.get_bounds().get_max().get_z().is_finite());
    let mut phys3d: PhysicsWorld3D = PhysicsWorld3D::default();
    let b3d: usize = phys3d.add_body(RigidBody3D::dynamic_box(
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::splat(0.5),
        1.0,
    ));
    assert_eq!(phys3d.step(f32::NAN), 0);
    assert_eq!(phys3d.step(-0.25), 0);
    assert!(phys3d.get_bodies()[b3d].get_position().get_y().is_finite());
    assert!(phys3d.get_bodies()[b3d].get_velocity().get_y().is_finite());
    let mut world2d: GameWorld = GameWorld::default();
    let e2d: EntityId = world2d.spawn(EntityTag::Player, Point::new(40.0, 40.0));
    if let Some(ent) = world2d.get_entity_mut(e2d) {
        ent.set_velocity(Velocity2D::new(100.0, 0.0, 0.0));
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 1.0, 0.0)));
        ent.set_collider(Some(Collider2D::circle(
            10.0,
            COLLISION_LAYER_PLAYER,
            COLLISION_LAYER_ALL,
            false,
        )));
    }
    let mut phys2d: PhysicsWorld2D = PhysicsWorld2D::default();
    assert!(phys2d.step(&mut world2d, f32::NAN).is_empty());
    assert!(phys2d.step(&mut world2d, -1.0).is_empty());
    let _: Vec<CollisionEvent> = phys2d.step(&mut world2d, 100.0);
    let pos2d: Point = world2d
        .get_entity(e2d)
        .unwrap()
        .get_transform()
        .get_position();
    assert!(
        pos2d.get_x().is_finite() && pos2d.get_x() <= 70.0,
        "PhysicsWorld2D must cap huge dt spikes (got x={:.2})",
        pos2d.get_x()
    );
    let mut city: World3D = World3D::create_open_world_city();
    let car_idx: usize = city.vehicle_index().unwrap();
    let start_pos: Vec3 = city.get_objects()[car_idx].get_transform().get_position();
    let input: InputState = InputState::default();
    let actions: ActionMap = ActionMap::default();
    city.step_simulation(f32::NAN, &input, &actions);
    city.step_simulation(25.0, &input, &actions);
    let after_pos: Vec3 = city.get_objects()[car_idx].get_transform().get_position();
    assert!(
        after_pos.get_x().is_finite()
            && after_pos.get_y().is_finite()
            && after_pos.get_z().is_finite()
            && after_pos.sub(start_pos).length() < 30.0,
        "World3D::step_simulation must survive NaN and huge background-resume dt spikes"
    );
    let mut renderer3d: Renderer3D = Renderer3D::default();
    let mut bad_quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    bad_quality.set_resolution_scale(f32::NAN);
    let tiny_frame: ImageBuffer = renderer3d.render_world(&mut city, 0, 0, &bad_quality);
    assert!(tiny_frame.get_width() >= 1 && tiny_frame.get_height() >= 1);
    let mut fluid_renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut bad_snap: FluidSimSnapshot = FluidSimSnapshot::default();
    bad_snap.set_gravity_x(f32::NAN);
    bad_snap.set_gravity_y(f32::INFINITY);
    bad_snap.set_sim_time_secs(f32::NAN);
    let mut rgba_buf: Vec<u8> = Vec::new();
    let (fw, fh): (u32, u32) =
        fluid_renderer.render_snapshot_into_vec(&bad_snap, 0, 0, &mut rgba_buf);
    assert_eq!((fw, fh), (32, 32));
    assert_eq!(rgba_buf.len(), 32 * 32 * 4);
}

#[test]
fn game_engine3d_grounded_car_contact_shadow_wet_taillight_and_facade_depth() {
    let mut world: World3D = World3D::create_open_world_city();
    let _: f32 = world.set_time_of_day_preset(TimeOfDayPreset3D::BrightNoon);
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let sunny_frame: ImageBuffer = renderer.render_world(&mut world, 240, 135, &quality);
    let w: usize = sunny_frame.get_width() as usize;
    let h: usize = sunny_frame.get_height() as usize;
    let px_sunny: &[u8] = sunny_frame.get_pixels();
    let mut under_car_luma: f64 = 0.0;
    let mut under_car_n: usize = 0;
    let mut side_road_luma: f64 = 0.0;
    let mut side_road_n: usize = 0;
    for py in ((h * 68) / 100)..((h * 84) / 100) {
        for px in ((w * 42) / 100)..((w * 58) / 100) {
            let idx: usize = (py * w + px) * 4;
            let luma: f64 = 0.2126 * (px_sunny[idx] as f64)
                + 0.7152 * (px_sunny[idx + 1] as f64)
                + 0.0722 * (px_sunny[idx + 2] as f64);
            under_car_luma += luma;
            under_car_n += 1;
        }
        for px in ((w * 18) / 100)..((w * 30) / 100) {
            let idx: usize = (py * w + px) * 4;
            let luma: f64 = 0.2126 * (px_sunny[idx] as f64)
                + 0.7152 * (px_sunny[idx + 1] as f64)
                + 0.0722 * (px_sunny[idx + 2] as f64);
            side_road_luma += luma;
            side_road_n += 1;
        }
    }
    let avg_under: f64 = under_car_luma / (under_car_n.max(1) as f64);
    let avg_side: f64 = side_road_luma / (side_road_n.max(1) as f64);
    assert!(
        avg_under < avg_side,
        "grounded car contact shadow must darken the vehicle footprint relative to open adjacent asphalt (under={avg_under:.1}, side={avg_side:.1})"
    );
    let _: WeatherPreset3D = world.cycle_weather_preset();
    let _: WeatherPreset3D = world.cycle_weather_preset();
    let _: WeatherPreset3D = world.cycle_weather_preset();
    assert_eq!(world.weather_preset(), WeatherPreset3D::Rainstorm);
    let rain_frame: ImageBuffer = renderer.render_world(&mut world, 240, 135, &quality);
    let px_rain: &[u8] = rain_frame.get_pixels();
    let mut rear_red_bias: f64 = 0.0;
    let mut rear_n: usize = 0;
    for py in ((h * 76) / 100)..((h * 92) / 100) {
        for px in ((w * 42) / 100)..((w * 58) / 100) {
            let idx: usize = (py * w + px) * 4;
            rear_red_bias += (px_rain[idx] as f64) - (px_rain[idx + 2] as f64);
            rear_n += 1;
        }
    }
    let avg_rear_rb: f64 = rear_red_bias / (rear_n.max(1) as f64);
    assert!(
        avg_rear_rb > -18.0 && avg_rear_rb < 140.0,
        "wet-asphalt taillight reflection must remain physically balanced without clipping (rear R-B={avg_rear_rb:.2})"
    );
}

#[test]
fn game_engine3d_photorealistic_simulation_color_saturation_and_hue_fidelity() {
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let sunset_frame: ImageBuffer = renderer.render_world(&mut world, 320, 180, &quality);
    let w: usize = sunset_frame.get_width() as usize;
    let h: usize = sunset_frame.get_height() as usize;
    let px: &[u8] = sunset_frame.get_pixels();
    let mut sky_sat_sum: f64 = 0.0;
    let mut sky_luma_sum: f64 = 0.0;
    let mut sky_n: usize = 0;
    for py in ((h * 4) / 100)..((h * 22) / 100) {
        for pxx in ((w * 35) / 100)..((w * 65) / 100) {
            let idx: usize = (py * w + pxx) * 4;
            let r: f64 = (px[idx] as f64) / 255.0;
            let g: f64 = (px[idx + 1] as f64) / 255.0;
            let b: f64 = (px[idx + 2] as f64) / 255.0;
            let mx: f64 = r.max(g).max(b);
            let mn: f64 = r.min(g).min(b);
            sky_sat_sum += if mx > 1.0e-4 { (mx - mn) / mx } else { 0.0 };
            sky_luma_sum += (0.2126 * r + 0.7152 * g + 0.0722 * b) * 255.0;
            sky_n += 1;
        }
    }
    let sky_mean_sat: f64 = sky_sat_sum / (sky_n.max(1) as f64);
    let sky_mean_luma: f64 = sky_luma_sum / (sky_n.max(1) as f64);
    assert!(
        sky_mean_sat > 0.14 && sky_mean_luma < 228.0,
        "GoldenSunset sky must retain rich non-clipped color saturation rather than flat white washout (sat={sky_mean_sat:.3}, luma={sky_mean_luma:.1})"
    );
    let mut red_car_px: usize = 0;
    for py in ((h * 56) / 100)..((h * 88) / 100) {
        for pxx in ((w * 38) / 100)..((w * 62) / 100) {
            let idx: usize = (py * w + pxx) * 4;
            let r: f64 = px[idx] as f64;
            let g: f64 = px[idx + 1] as f64;
            let b: f64 = px[idx + 2] as f64;
            if r > 85.0 && r > g * 1.45 && r > b * 1.55 {
                red_car_px += 1;
            }
        }
    }
    assert!(
        red_car_px >= 120,
        "Aventador Rosso Corsa bodywork must render vivid crimson red without pink/gray washout (red_car_px={red_car_px})"
    );
    let mut road_luma_sum: f64 = 0.0;
    let mut road_n: usize = 0;
    for py in ((h * 70) / 100)..((h * 90) / 100) {
        for pxx in ((w * 16) / 100)..((w * 32) / 100) {
            let idx: usize = (py * w + pxx) * 4;
            road_luma_sum += 0.2126 * (px[idx] as f64)
                + 0.7152 * (px[idx + 1] as f64)
                + 0.0722 * (px[idx + 2] as f64);
            road_n += 1;
        }
    }
    let road_mean_luma: f64 = road_luma_sum / (road_n.max(1) as f64);
    assert!(
        road_mean_luma < 148.0,
        "weathered charcoal asphalt must stay grounded dark charcoal rather than washed-out gray (road_luma={road_mean_luma:.1})"
    );
    assert!(world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra));
    let _: f32 = world.set_time_of_day_preset(TimeOfDayPreset3D::BrightNoon);
    let cobra_frame: ImageBuffer = renderer.render_world(&mut world, 320, 180, &quality);
    let px_cobra: &[u8] = cobra_frame.get_pixels();
    let mut blue_car_px: usize = 0;
    for py in ((h * 56) / 100)..((h * 88) / 100) {
        for pxx in ((w * 38) / 100)..((w * 62) / 100) {
            let idx: usize = (py * w + pxx) * 4;
            let r: f64 = px_cobra[idx] as f64;
            let g: f64 = px_cobra[idx + 1] as f64;
            let b: f64 = px_cobra[idx + 2] as f64;
            if b > 75.0 && b > r * 1.35 && b > g * 1.05 {
                blue_car_px += 1;
            }
        }
    }
    assert!(
        blue_car_px >= 120,
        "Shelby Cobra Guardsman Blue bodywork must render vivid metallic sapphire blue (blue_car_px={blue_car_px})"
    );
    let mut park_cam: Camera3D = world.get_camera();
    park_cam.set_position(Vec3::new(-74.0, 5.5, 16.0));
    park_cam.set_yaw(-FRAC_PI_2);
    park_cam.set_pitch(-0.34);
    world.set_camera(park_cam);
    let park_frame: ImageBuffer = renderer.render_world(&mut world, 240, 135, &quality);
    let pw: usize = park_frame.get_width() as usize;
    let ph: usize = park_frame.get_height() as usize;
    let px_park: &[u8] = park_frame.get_pixels();
    let mut green_px: usize = 0;
    for py in ((ph * 50) / 100)..((ph * 95) / 100) {
        for pxx in ((pw * 10) / 100)..((pw * 90) / 100) {
            let idx: usize = (py * pw + pxx) * 4;
            let r: f64 = px_park[idx] as f64;
            let g: f64 = px_park[idx + 1] as f64;
            let b: f64 = px_park[idx + 2] as f64;
            if g > 48.0 && g > r * 1.12 && g > b * 1.20 {
                green_px += 1;
            }
        }
    }
    assert!(
        green_px >= 900,
        "coastal park turf and botanical foliage must render lush sunlit green rather than dead khaki/brown (green_px={green_px})"
    );
    let mut chromatic_traffic: usize = 0;
    for obj in world.get_objects().iter() {
        if obj.get_name().starts_with("ai_traffic_") {
            let rgb: Vec3 = obj.get_material().get_base_color();
            let hi: f32 = rgb.get_x().max(rgb.get_y()).max(rgb.get_z());
            let lo: f32 = rgb.get_x().min(rgb.get_y()).min(rgb.get_z());
            if hi - lo >= 0.08 {
                chromatic_traffic += 1;
            }
        }
    }
    assert!(
        chromatic_traffic >= 4,
        "AI traffic fleet must preserve realistic OEM color diversity (chromatic_traffic={chromatic_traffic})"
    );
}

#[test]
fn round1_inline_game_focus_isolation_virtual_tilt_and_parallel_soa_parity() {
    let _guard: MutexGuard<'static, ()> =
        super::super::imperative_core::r#fn::lock_idle_settle_tests();
    let host: GameEngineHost = GameEngineHost::new(
        TestBounceScene {
            x: 20.0,
            vx: 0.0,
            steps: 0,
        },
        1.0 / 60.0,
    );
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win).set_clear_color(COLOR_TRANSPARENT);
    let mut app: App =
        App::with_platform(cfg, Box::new(HeadlessPlatform::default())).expect("game app");
    app.attach_game_host(host.clone());
    let host_mount: GameEngineHost = host.clone();
    let scroll_holder: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let input_holder: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let vp_holder: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let sh_c: Rc<Cell<Option<NodeId>>> = scroll_holder.clone();
    let ih_c: Rc<Cell<Option<NodeId>>> = input_holder.clone();
    let vh_c: Rc<Cell<Option<NodeId>>> = vp_holder.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let mut inp_style: Style = Style::default();
        let _: &mut LayoutStyle = inp_style
            .get_mut_layout()
            .set_width(Length::Number(200.0))
            .set_height(Length::Number(32.0));
        let inp: NodeId = ctx.input(InputNodeState::default(), inp_style);
        ih_c.set(Some(inp));
        let mut vp_style: Style = Style::default();
        let _: &mut LayoutStyle = vp_style
            .get_mut_layout()
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(180.0));
        let vp: NodeId = host_mount.mount_viewport(vp_style);
        vh_c.set(Some(vp));
        let mut filler_style: Style = Style::default();
        let _: &mut LayoutStyle = filler_style
            .get_mut_layout()
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(900.0));
        let filler: NodeId = ctx.view(filler_style);
        let mut sc_style: Style = Style::default();
        let _: &mut LayoutStyle = sc_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(400.0))
            .set_height(Length::Number(300.0));
        let sc: NodeId = ctx.scroll_view(sc_style);
        ctx.append(sc, inp);
        ctx.append(sc, vp);
        ctx.append(sc, filler);
        sh_c.set(Some(sc));
        sc
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let scroll_id: NodeId = scroll_holder.get().expect("scroll id");
    let input_id: NodeId = input_holder.get().expect("input id");
    let vp_id: NodeId = vp_holder.get().expect("vp id");
    let wid: WindowId = app.get_window_state().get_id();
    let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
        |tree: &mut SceneTree| tree.update_focus(Some(input_id)),
        Vec::new(),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
    ));
    assert!(!host.get_input().borrow().is_key_down(KeyCode::ArrowRight));
    let vp_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let b: Rect = tree
                .get_node(vp_id)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            Point::new(b.get_x() + 40.0, b.get_y() + 40.0)
        },
        Point::new(50.0, 80.0),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(vp_center.get_x(), vp_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(vp_center.get_x(), vp_center.get_y()),
    ));
    let focused_after_click: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert_eq!(focused_after_click, Some(vp_id));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
    ));
    assert!(host.get_input().borrow().is_key_down(KeyCode::ArrowRight));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("game frame");
    let scroll_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(999.0)
        },
        999.0,
    );
    assert!(scroll_y.abs() < 0.01);
    let mut water_scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let mut drag_input: InputState = InputState::new();
    drag_input.set_virtual_stick(0.75, 0.0);
    for _ in 0..8usize {
        water_scene.fixed_update(1.0 / 60.0, &drag_input);
    }
    assert!(water_scene.stats().get_tilt_angle_deg().abs() > 1.5);
    let build_sample_tree: fn() -> SceneTree = || -> SceneTree {
        let mut sample_tree: SceneTree = SceneTree::default();
        let root_id: NodeId = sample_tree.get_root();
        let mut root_style: Style = Style::default();
        let _: &mut LayoutStyle = root_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(800.0))
            .set_height(Length::Number(600.0));
        sample_tree.set_style(root_id, root_style);
        for row_i in 0..32usize {
            let mut row_style: Style = Style::default();
            let _: &mut LayoutStyle = row_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(100.0))
                .set_height(Length::Number(16.0));
            let row_id: NodeId = sample_tree.create_node(NodeKind::View, row_style);
            sample_tree.append_child(root_id, row_id);
            for _ in 0..16usize {
                let mut cell_style: Style = Style::default();
                let _: &mut LayoutStyle = cell_style
                    .get_mut_layout()
                    .set_width(Length::Number(18.0 + (row_i % 3) as f32))
                    .set_height(Length::Number(14.0));
                let cell_id: NodeId = sample_tree.create_node(NodeKind::View, cell_style);
                sample_tree.append_child(row_id, cell_id);
            }
        }
        sample_tree
    };
    let mut par_tree: SceneTree = build_sample_tree();
    let mut ser_tree: SceneTree = build_sample_tree();
    let mut ser_engine: LayoutEngine = LayoutEngine::default();
    let mut par_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = ser_engine.compute(&mut ser_tree, Size::new(800.0, 600.0));
    let _: LayoutStats = par_engine.compute_parallel(&mut par_tree, Size::new(800.0, 600.0));
    assert_eq!(
        par_engine.layout_soa_mut().sync_from_tree(&par_tree),
        SoaSyncMode::SkippedClean
    );
    for (sn, pn) in ser_tree.get_nodes().iter().zip(par_tree.get_nodes().iter()) {
        let sb: Rect = sn.get_layout_box().get_bounds();
        let pb: Rect = pn.get_layout_box().get_bounds();
        assert!((sb.get_x() - pb.get_x()).abs() < 1.0e-3);
        assert!((sb.get_y() - pb.get_y()).abs() < 1.0e-3);
        assert!((sb.get_width() - pb.get_width()).abs() < 1.0e-3);
        assert!((sb.get_height() - pb.get_height()).abs() < 1.0e-3);
    }
    let _: bool = take_frame_needed();
}

#[test]
fn game_physics2d_particles_camera_input_tilemap_pacing_audio_safety_regressions() {
    let mut world: GameWorld = GameWorld::default();
    let e_a: EntityId = world.spawn(EntityTag::Player, Point::new(5.0, 5.0));
    if let Some(ent) = world.get_entity_mut(e_a) {
        ent.set_body(Some(RigidBody2D::dynamic(1.0, f32::NAN, 0.0)));
        ent.set_collider(Some(Collider2D::circle(
            12.0,
            COLLISION_LAYER_PLAYER,
            COLLISION_LAYER_ALL,
            false,
        )));
    }
    let e_huge: EntityId = world.spawn(EntityTag::Enemy, Point::new(0.0, 0.0));
    if let Some(ent) = world.get_entity_mut(e_huge) {
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.5, 0.0)));
        ent.set_collider(Some(Collider2D::axis_aligned_box(
            1.0e12,
            1.0e12,
            COLLISION_LAYER_ENEMY,
            COLLISION_LAYER_ALL,
            false,
        )));
    }
    let e_bad: EntityId = world.spawn(EntityTag::Enemy, Point::new(0.0, 0.0));
    if let Some(ent) = world.get_entity_mut(e_bad) {
        ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.5, 0.0)));
        ent.set_collider(Some(Collider2D::circle(
            f32::NAN,
            COLLISION_LAYER_ENEMY,
            COLLISION_LAYER_ALL,
            false,
        )));
    }
    let mut bad_cfg: PhysicsConfig = PhysicsConfig::default();
    bad_cfg.set_gravity(Point::new(f32::NAN, f32::INFINITY));
    bad_cfg.set_cell_size(f32::NAN);
    bad_cfg.set_position_correction(f32::NAN);
    bad_cfg.set_arena_bounds(Some(Rect::new(0.0, 0.0, 4.0, 4.0)));
    let mut phys: PhysicsWorld2D = PhysicsWorld2D::with_config(bad_cfg);
    let _: &[CollisionEvent] = phys.step_in_place(&mut world, 1.0 / 60.0);
    if let Some(ent) = world.get_entity(e_a) {
        let pos: Point = ent.get_transform().get_position();
        assert!(pos.get_x().is_finite() && pos.get_y().is_finite());
    }
    assert!(
        PhysicsWorld2D::raycast(
            &world,
            Point::new(f32::NAN, 0.0),
            Point::new(1.0, 0.0),
            100.0,
            COLLISION_LAYER_ALL,
        )
        .is_none()
    );
    assert!(
        PhysicsWorld2D::raycast(
            &world,
            Point::new(0.0, 0.0),
            Point::new(f32::INFINITY, 0.0),
            f32::NAN,
            COLLISION_LAYER_ALL,
        )
        .is_none()
    );
    let mut particles: ParticleSystem = ParticleSystem::with_capacity(64);
    assert!(particles.pos_x.is_empty());
    particles.emit_burst(
        Point::new(f32::NAN, 10.0),
        8,
        ParticleEmitterConfig::default(),
    );
    assert!(particles.pos_x.is_empty());
    let mut emitter: ParticleEmitterConfig = ParticleEmitterConfig::default();
    emitter.set_base_angle(f32::NAN);
    emitter.set_spread_rad(f32::INFINITY);
    emitter.set_min_speed(100.0);
    emitter.set_max_speed(20.0);
    emitter.set_min_life(0.8);
    emitter.set_max_life(0.2);
    emitter.set_drag(f32::NAN);
    particles.emit_burst(Point::new(1.0, 2.0), 4, emitter);
    assert_eq!(particles.get_active_count(), 4);
    assert_eq!(particles.update(0.0), 4);
    assert_eq!(particles.update(f32::NAN), 4);
    let mut cam: Camera2D = Camera2D::at(Point::new(f32::NAN, f32::INFINITY), f32::NAN);
    assert_eq!(cam.get_position(), Point::new(0.0, 0.0));
    assert_eq!(cam.get_zoom(), 1.0);
    cam.add_trauma(f32::NAN);
    assert!(cam.get_trauma().is_finite());
    cam.follow(
        Point::new(f32::NAN, 1.0),
        8.0,
        0.016,
        Size::new(100.0, 100.0),
    );
    assert_eq!(cam.get_position(), Point::new(0.0, 0.0));
    cam.follow(Point::new(50.0, 50.0), 8.0, 0.0, Size::new(100.0, 100.0));
    assert_eq!(cam.get_position(), Point::new(0.0, 0.0));
    cam.set_trauma(f32::NAN);
    assert_eq!(cam.shake_offset(), Point::new(0.0, 0.0));
    let mut input: InputState = InputState::new();
    input.set_virtual_stick(f32::NAN, f32::INFINITY);
    assert_eq!(input.get_virtual_axis(), Point::new(0.0, 0.0));
    input.set_virtual_stick(0.5, -0.5);
    input.set_virtual_fire(true);
    input.set_virtual_dash(true);
    input.set_virtual_boost(true);
    input.set_virtual_drift(true);
    input.ingest(&WindowEvent::Scroll(
        WindowId::new(1),
        Point::new(f32::NAN, 2.0),
    ));
    assert_eq!(input.get_scroll_delta(), Point::new(0.0, 0.0));
    input.ingest(&WindowEvent::Focused(WindowId::new(1), false));
    assert_eq!(input.get_virtual_axis(), Point::new(0.0, 0.0));
    assert!(!input.get_virtual_fire());
    assert!(!input.get_virtual_dash());
    assert!(!input.get_virtual_boost());
    assert!(!input.get_virtual_drift());
    let mut tilemap: TileMap = TileMap::empty(4, 4, 16.0);
    let solid: u16 = tilemap.add_palette_entry(TilePaletteEntry::new(
        Color::hex(0x111111),
        Color::hex(0x222222),
        true,
    ));
    tilemap.set_tile(0, 0, solid);
    assert!(!tilemap.is_solid_at_world(Point::new(f32::NAN, 1.0)));
    assert!(!tilemap.is_solid_at_world(Point::new(1.0, f32::INFINITY)));
    let zero_tm: TileMap = TileMap::empty(4, 4, 0.0);
    assert!(!zero_tm.is_solid_at_world(Point::new(1.0, 1.0)));
    let mut pacer: FramePacingController = FramePacingController::new(60.0, true, None, 2);
    let _: PacingDecision = pacer.evaluate(FramePacingTrigger::Vsync, 20_000_000);
    let _: PacingDecision = pacer.evaluate(FramePacingTrigger::Vsync, 10_000_000);
    assert_eq!(pacer.get_last_vsync_ns(), 20_000_000);
    pacer.rebase_clock(0);
    assert_eq!(pacer.get_last_vsync_ns(), 0);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(1);
    pool.preallocate(8, 8);
    pool.preallocate(8, 8);
    assert_eq!(pool.stats().get_backing_allocations(), 1);
    let mut lease: PooledFrameLease = pool.acquire(4, 4, 1).unwrap();
    lease.get_mut_pixels().resize(64, 7);
    let shared_ref: Arc<Vec<u8>> = lease.shared_pixels();
    lease.submit_in_flight();
    assert_eq!(pool.retire_fence(1), 1);
    pool.preallocate(16, 16);
    assert_eq!(shared_ref[0], 7);
    let mut bus: AudioBus = AudioBus::default();
    bus.play(SoundCue::Laser, f32::NAN, 0.0, 1.0);
    assert!(bus.get_queue().is_empty());
    bus.play(SoundCue::Laser, 0.5, f32::NAN, f32::INFINITY);
    assert_eq!(bus.get_queue().len(), 1);
    assert_eq!(bus.get_queue()[0].get_pan(), 0.0);
    assert_eq!(bus.get_queue()[0].get_pitch(), 1.0);
    let listener: AudioListener3D =
        AudioListener3D::new(Vec3::zero(), Vec3::zero(), Vec3::new(1.0, 0.0, 0.0));
    let bad_src: SpatialAudioSource3D =
        SpatialAudioSource3D::new(SoundCue::Bounce, Vec3::new(f32::NAN, 0.0, 0.0));
    bus.play_spatial_3d(&listener, &bad_src);
    assert_eq!(bus.get_queue().len(), 1);
    let mut backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let _: usize = backend.ingest_bus(&mut bus);
    if let Some(mut guard) = safe_rwlock_write(backend.get_core()) {
        guard.set_muted(true);
        let sample: (f32, f32) = guard.render_next_stereo_frame();
        assert_eq!(sample, (0.0, 0.0));
    }
    struct UnitScene;
    impl GameScene for UnitScene {
        fn fixed_update(&mut self, _dt: f32, _input: &InputState) {}
        fn update(&mut self, _dt: f32, _input: &InputState) {}
        fn render(&mut self, _alpha: f32, _ctx: &mut GameRenderContext<'_>) {}
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut inflight: DeferredGameScene<UnitScene, u32> = DeferredGameScene::new(
            {
                let mut item_val: DeferredSceneConfig = DeferredSceneConfig::new("Loading");
                let _: &mut DeferredSceneConfig = item_val.set_entry_defer_frames(1);
                item_val
            },
            || -> u32 {
                sleep(Duration::from_millis(5));
                42
            },
            |_val: u32| -> UnitScene { UnitScene },
        );
        let mut dl: DisplayList = DisplayList::default();
        {
            let mut rctx: GameRenderContext<'_> =
                GameRenderContext::new(Rect::new(0.0, 0.0, 64.0, 64.0), &mut dl);
            inflight.render(0.0, &mut rctx);
        }
        assert!(inflight.hydrate_now());
        assert!(inflight.is_ready());
    }
}

#[test]
fn game_engine3d_culling_lighting_renderer_bvh_and_shader_regressions() {
    let mut hiz: HiZPyramid = HiZPyramid::new(128, 72);
    let cam: Camera3D = Camera3D::default();
    let vp: Mat4 = cam.view_projection(128.0 / 72.0);
    let inv_box: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(5.0, 5.0, 5.0), Vec3::new(1.0, 1.0, 1.0));
    assert!(!hiz.is_bounds_micro_or_occluded(inv_box, &vp, 0.1, 4.0));
    let nan_box: AxisAlignedBox3D =
        AxisAlignedBox3D::new(Vec3::new(f32::NAN, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    assert!(!hiz.is_bounds_micro_or_occluded(nan_box, &vp, 0.1, 4.0));
    let depth_buf: Vec<f32> = vec![0.5; 128 * 72];
    hiz.build_from_depth_buffer(&depth_buf, 128, 72);
    let fwd_box: AxisAlignedBox3D = AxisAlignedBox3D::new(
        cam.get_position()
            .add(cam.forward().scale(20.0))
            .sub(Vec3::splat(1.0)),
        cam.get_position()
            .add(cam.forward().scale(20.0))
            .add(Vec3::splat(1.0)),
    );
    let expected_cull: bool = HiZPyramid::projected_screen_area_px(fwd_box, &vp, 128.0, 72.0, 0.1)
        < 4.0
        || hiz.is_bounds_occluded(fwd_box, &vp, 0.1);
    assert_eq!(
        hiz.is_bounds_micro_or_occluded(fwd_box, &vp, 0.1, 4.0),
        expected_cull
    );
    let mut grid: LightClusterGrid3D = LightClusterGrid3D::default();
    let spots: [SpotLight3D; 3] = [
        SpotLight3D {
            position: cam.get_position().add(cam.forward().scale(5.0)),
            direction: cam.forward(),
            color: Vec3::splat(1.0),
            intensity: 4.0,
            range: 20.0,
            inner_cos: 0.9,
            outer_cos: 0.85,
        },
        SpotLight3D {
            position: cam.get_position().add(cam.forward().scale(8.0)),
            direction: cam.forward(),
            color: Vec3::splat(1.0),
            intensity: 4.0,
            range: 20.0,
            inner_cos: 0.6,
            outer_cos: 0.4,
        },
        SpotLight3D {
            position: cam.get_position().add(cam.forward().scale(10.0)),
            direction: cam.forward(),
            color: Vec3::splat(1.0),
            intensity: 4.0,
            range: 20.0,
            inner_cos: 0.1,
            outer_cos: -0.2,
        },
    ];
    grid.build_clusters(&cam, 16.0 / 9.0, &[], &spots);
    let first_slice: f32 = grid.depth_slice_max[0];
    grid.build_clusters(&cam, 16.0 / 9.0, &[], &spots);
    assert_eq!(grid.depth_slice_max[0], first_slice);
    assert!(grid.get_total_assignments() > 0);
    let mut world: World3D = World3D::create_open_world_city();
    let mut sun: DirectionalLight3D = world.get_sun();
    let _: &mut DirectionalLight3D = sun.set_direction(Vec3::new(0.0, 1.0, 0.0));
    let _: &mut World3D = world.set_sun(sun);
    if let Some(first_static) = world
        .get_objects()
        .iter()
        .find(|obj: &&SceneObject3D| !obj.get_is_dynamic())
        .cloned()
    {
        let mut far_obj: SceneObject3D = first_static.clone();
        far_obj.set_solid_collider(true);
        far_obj.set_world_bounds(AxisAlignedBox3D::new(
            Vec3::new(1.0e6, 0.0, 1.0e6),
            Vec3::new(1.0e6 + 4.0, 4.0, 1.0e6 + 4.0),
        ));
        let mut nan_obj: SceneObject3D = first_static;
        nan_obj.set_solid_collider(true);
        nan_obj.set_world_bounds(nan_box);
        world.get_mut_objects().push(far_obj);
        world.get_mut_objects().push(nan_obj);
        world.set_bvh_dirty(true);
        world.ensure_bvh();
    }
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut nan_cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    nan_cfg.set_resolution_scale(f32::NAN);
    nan_cfg.set_anti_aliasing(AntiAliasingMode::Off);
    nan_cfg.set_ray_tracing(RayTracingMode::ShadowsOnly);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(2);
    let lease: PooledFrameLease = renderer
        .render_world_into_pool(&mut world, 64, 36, &nan_cfg, &pool, 1)
        .unwrap();
    assert!(lease.get_width() <= 4096 && lease.get_height() <= 4096);
    drop(lease);
    let mut tsr_cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    tsr_cfg.set_resolution_scale(0.65);
    let tsr0: ImageBuffer = renderer.render_world_tsr(&mut world, 64, 36, &tsr_cfg);
    let ptr0: *const u8 = tsr0.get_pixels().as_ptr();
    drop(tsr0);
    let tsr1: ImageBuffer = renderer.render_world_tsr(&mut world, 64, 36, &tsr_cfg);
    assert_eq!(tsr1.get_pixels().as_ptr(), ptr0);
    let mut gi_cfg: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    gi_cfg.set_anti_aliasing(AntiAliasingMode::Off);
    let gi_img: ImageBuffer = renderer.render_world(&mut world, 48, 27, &gi_cfg);
    assert_eq!(
        gi_img.get_pixels().len(),
        (gi_img.get_width() as usize) * (gi_img.get_height() as usize) * 4
    );
    assert!(WGSL_ENGINE3D_PBR_SHADER.contains("vec3<f32>(2.2)"));
    assert!(MSL_ENGINE3D_PBR_SHADER.contains("float3(2.2f)"));
    assert!(GLSL_ES3_ENGINE3D_FRAGMENT_SHADER.contains("vec3(2.2)"));
    assert!(HLSL_ENGINE3D_PBR_SHADER.contains("float3(2.2, 2.2, 2.2)"));
    assert!(GLSL_ES3_PBR_SCENE_FRAG_SHADER.contains("min(pow((ior - 1.0)"));
    assert!(HLSL_PBR_SCENE_SHADER.contains("min(pow((ior - 1.0)"));
}

#[test]
fn oetf_single_source_cpu_luts_and_shaders_match_iec_srgb() {
    assert_eq!(LINEAR_TO_SRGB_LUT.len(), 4097);
    for (idx, &entry) in LINEAR_TO_SRGB_LUT.iter().enumerate() {
        let lin: f32 = (idx as f32) / 4096.0;
        let expected: u8 = srgb_oetf_u8(lin);
        assert_eq!(entry, expected);
    }
    let rt_lut: &[u8; 4096] = rt_srgb_lut();
    for (idx, &entry) in rt_lut.iter().enumerate() {
        let lin: f32 = (idx as f32) / 4095.0;
        assert_eq!(entry, srgb_oetf_u8(lin));
    }
    for sample_idx in 0..=64usize {
        let lin: f32 = (sample_idx as f32) / 64.0;
        assert_eq!(linear_to_srgb_u8(lin), srgb_oetf_u8(lin));
        let unit_f32: f32 = linear_to_srgb_f32(lin);
        let expected_f32: f32 = srgb_oetf_unit(f64::from(lin)) as f32;
        assert_eq!(unit_f32.to_bits(), expected_f32.to_bits());
        let hdr: f32 = lin * 16.0;
        assert_eq!(
            aces_film_scalar_to_u8(hdr),
            srgb_oetf_u8(aces_filmic_unit(hdr))
        );
    }
    let windows_src: &str = include_str!("../../src/platform/windows/const.rs");
    let windows_ocean: &str = windows_src
        .split_once("HLSL_SCENE_OCEAN_SHADER: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    let windows_3d: &str = windows_src
        .split_once("HLSL_SCENE_3D_SHADER: &str = r#\"")
        .unwrap()
        .1
        .split_once("\"#;")
        .unwrap()
        .0;
    for shader_src in [
        WGSL_FLUID_OCEAN_SHADER,
        MSL_FLUID_OCEAN_SHADER,
        GLSL_ES3_FLUID_OCEAN_FRAGMENT_SHADER,
        HLSL_FLUID_OCEAN_SHADER,
        MSL_GPU_SCENE_SHADER,
        GLSL_ES3_SCENE_OCEAN_FRAG,
        GLSL_ES3_SCENE_3D_SKY_FRAG,
        GLSL_ES3_SCENE_3D_MESH_FRAG,
        windows_ocean,
        windows_3d,
    ] {
        if shader_src.is_empty() {
            continue;
        }
        assert!(!shader_src.contains("1.0 / 2.2"));
        assert!(!shader_src.contains("sat_roll"));
        assert!(shader_src.contains("0.0031308"));
        assert!(shader_src.contains("12.92"));
    }
    for dither_shader in [
        MSL_GPU_SCENE_SHADER,
        GLSL_ES3_SCENE_OCEAN_FRAG,
        windows_ocean,
    ] {
        if dither_shader.is_empty() {
            continue;
        }
        assert!(dither_shader.contains("52.9829189"));
        assert!(dither_shader.contains("0.06711056"));
    }
}

#[test]
fn aces_cpu_matches_shader_reference_across_hdr_samples() {
    let glsl_ref: fn(f32) -> u8 = |hdr: f32| -> u8 {
        let x: f32 = hdr.clamp(0.0, 64.0);
        let num: f32 = x * (2.51 * x + 0.03);
        let den: f32 = (x * (2.43 * x + 0.59) + 0.14).max(0.0001);
        let cl: f32 = (num / den).clamp(0.0, 1.0);
        let enc: f32 = if cl <= 0.003_130_8 {
            cl * 12.92
        } else {
            1.055 * cl.powf(1.0 / 2.4) - 0.055
        };
        (enc.clamp(0.0, 1.0) * 255.0 + 0.5)
            .floor()
            .clamp(0.0, 255.0) as u8
    };
    let mut r8: [f32; 8] = [0.0; 8];
    let mut g8: [f32; 8] = [0.0; 8];
    let mut b8: [f32; 8] = [0.0; 8];
    for group in 0..8usize {
        for lane in 0..8usize {
            let idx: usize = group * 8 + lane;
            let t: f32 = (idx as f32) / 63.0;
            let vr: f32 = t * t * 32.0;
            let vg: f32 = (t * 0.75 + 0.01) * 18.0;
            let vb: f32 = (1.0 - t) * (1.0 - t) * 12.0;
            r8[lane] = vr;
            g8[lane] = vg;
            b8[lane] = vb;
            let direct_r: u8 = srgb_oetf_u8(aces_filmic_unit(vr));
            let direct_g: u8 = srgb_oetf_u8(aces_filmic_unit(vg));
            let direct_b: u8 = srgb_oetf_u8(aces_filmic_unit(vb));
            assert_eq!(direct_r, glsl_ref(vr));
            assert_eq!(direct_g, glsl_ref(vg));
            assert_eq!(direct_b, glsl_ref(vb));
            let lut_rgba: [u8; 4] = Vec3::new(vr, vg, vb).to_aces_rgba8();
            assert!((i16::from(lut_rgba[0]) - i16::from(direct_r)).abs() <= 1);
            assert!((i16::from(lut_rgba[1]) - i16::from(direct_g)).abs() <= 1);
            assert!((i16::from(lut_rgba[2]) - i16::from(direct_b)).abs() <= 1);
            assert_eq!(lut_rgba[3], 255);
        }
        let (rgba_8, luma_8): ([[u8; 4]; 8], [u8; 8]) = Vec3::aces_rgba8_luma_8x(r8, g8, b8);
        let (rgba_lo, luma_lo): ([[u8; 4]; 4], [u8; 4]) = Vec3::aces_rgba8_luma_4x(
            [r8[0], r8[1], r8[2], r8[3]],
            [g8[0], g8[1], g8[2], g8[3]],
            [b8[0], b8[1], b8[2], b8[3]],
        );
        let (rgba_hi, luma_hi): ([[u8; 4]; 4], [u8; 4]) = Vec3::aces_rgba8_luma_4x(
            [r8[4], r8[5], r8[6], r8[7]],
            [g8[4], g8[5], g8[6], g8[7]],
            [b8[4], b8[5], b8[6], b8[7]],
        );
        for lane in 0..4usize {
            assert_eq!(rgba_8[lane], rgba_lo[lane]);
            assert_eq!(luma_8[lane], luma_lo[lane]);
            assert_eq!(rgba_8[lane + 4], rgba_hi[lane]);
            assert_eq!(luma_8[lane + 4], luma_hi[lane]);
            assert_eq!(
                rgba_lo[lane],
                Vec3::new(r8[lane], g8[lane], b8[lane]).to_aces_rgba8()
            );
            assert_eq!(
                rgba_hi[lane],
                Vec3::new(r8[lane + 4], g8[lane + 4], b8[lane + 4]).to_aces_rgba8()
            );
        }
    }
}

#[test]
fn simd4_and_bvh_are_bit_exact_vs_scalar() {
    fn next_f32(state: &mut u64, lo: f32, hi: f32) -> f32 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let u: f32 = ((*state >> 40) as f32) / 16_777_216.0;
        lo + (hi - lo) * u
    }
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..2500usize {
        let a: [f32; 4] = [
            next_f32(&mut state, -128.0, 128.0),
            next_f32(&mut state, -128.0, 128.0),
            next_f32(&mut state, -128.0, 128.0),
            next_f32(&mut state, -128.0, 128.0),
        ];
        let b: [f32; 4] = [
            next_f32(&mut state, 0.05, 64.0),
            next_f32(&mut state, 0.05, 64.0),
            next_f32(&mut state, 0.05, 64.0),
            next_f32(&mut state, 0.05, 64.0),
        ];
        let c: [f32; 4] = [
            next_f32(&mut state, -64.0, 64.0),
            next_f32(&mut state, -64.0, 64.0),
            next_f32(&mut state, -64.0, 64.0),
            next_f32(&mut state, -64.0, 64.0),
        ];
        let div_out: [f32; 4] = simd4_div(a, b);
        let sqrt_out: [f32; 4] = simd4_sqrt(b);
        let madd_out: [f32; 4] = simd4_mul_add(a, b, c);
        for lane in 0..4usize {
            assert_eq!(div_out[lane].to_bits(), (a[lane] / b[lane]).to_bits());
            assert_eq!(sqrt_out[lane].to_bits(), b[lane].sqrt().to_bits());
            assert_eq!(
                madd_out[lane].to_bits(),
                (a[lane] * b[lane] + c[lane]).to_bits()
            );
        }
    }
    let tris: [BvhGeomTri; 4] = [
        BvhGeomTri {
            v0: [-1.0, -1.0, -4.0],
            e1: [2.0, 0.0, 0.0],
            e2: [0.0, 2.0, 0.0],
        },
        BvhGeomTri {
            v0: [-0.5, -0.5, -6.0],
            e1: [1.5, 0.2, 0.0],
            e2: [0.1, 1.5, 0.0],
        },
        BvhGeomTri {
            v0: [2.0, -1.0, -5.0],
            e1: [1.5, 0.0, 0.3],
            e2: [0.0, 1.8, -0.2],
        },
        BvhGeomTri {
            v0: [-2.0, 0.5, -3.5],
            e1: [1.2, 0.4, 0.1],
            e2: [-0.2, 1.4, 0.2],
        },
    ];
    let packet: BvhTri4 = BvhTri4::from_geom_chunk(&tris, 10);
    for _ in 0..512usize {
        let orig: [f32; 3] = [
            next_f32(&mut state, -2.5, 2.5),
            next_f32(&mut state, -2.0, 2.0),
            next_f32(&mut state, 0.0, 2.0),
        ];
        let dir_v: Vec3 = Vec3::new(
            next_f32(&mut state, -0.6, 0.6),
            next_f32(&mut state, -0.6, 0.6),
            next_f32(&mut state, -1.0, -0.2),
        )
        .normalize();
        let dir: [f32; 3] = [dir_v.get_x(), dir_v.get_y(), dir_v.get_z()];
        let mut best_t: f32 = 50.0;
        let mut best_idx: usize = usize::MAX;
        packet.intersect_closest_4(orig, dir, 0.001, &mut best_t, &mut best_idx);
        let mut scalar_t: f32 = 50.0;
        let mut scalar_idx: usize = usize::MAX;
        for (lane, tri) in tris.iter().enumerate() {
            let hx: f32 = dir[1] * tri.e2[2] - dir[2] * tri.e2[1];
            let hy: f32 = dir[2] * tri.e2[0] - dir[0] * tri.e2[2];
            let hz: f32 = dir[0] * tri.e2[1] - dir[1] * tri.e2[0];
            let det: f32 = (tri.e1[0] * hx + tri.e1[1] * hy) + tri.e1[2] * hz;
            let sign: f32 = 1.0_f32.copysign(det);
            let ad: f32 = det.abs();
            let sx: f32 = orig[0] - tri.v0[0];
            let sy: f32 = orig[1] - tri.v0[1];
            let sz: f32 = orig[2] - tri.v0[2];
            let su: f32 = ((sx * hx + sy * hy) + sz * hz) * sign;
            let qx: f32 = sy * tri.e1[2] - sz * tri.e1[1];
            let qy: f32 = sz * tri.e1[0] - sx * tri.e1[2];
            let qz: f32 = sx * tri.e1[1] - sy * tri.e1[0];
            let sv: f32 = ((dir[0] * qx + dir[1] * qy) + dir[2] * qz) * sign;
            let st: f32 = ((tri.e2[0] * qx + tri.e2[1] * qy) + tri.e2[2] * qz) * sign;
            if ad > 1e-6
                && su >= 0.0
                && sv >= 0.0
                && (su + sv) <= ad
                && st > 0.001 * ad
                && st < 50.0 * ad
            {
                let hit_t: f32 = st / ad;
                if hit_t < scalar_t {
                    scalar_t = hit_t;
                    scalar_idx = 10 + lane;
                }
            }
        }
        assert_eq!(best_idx, scalar_idx);
        assert_eq!(best_t.to_bits(), scalar_t.to_bits());
    }
}

#[test]
fn software_render_world_is_bit_deterministic_across_repeated_runs() {
    let build_scene: fn() -> World3D = || -> World3D {
        let mut world: World3D = World3D::default();
        let box_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            "parity_box",
            2.0,
            2.0,
            2.0,
            false,
            PbrMaterial::pbr(Color::hex(0x38BDF8), 0.2, 0.35, 0.4),
        )));
        let ground_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
            "parity_ground",
            24.0,
            0.4,
            24.0,
            false,
            PbrMaterial::dielectric(Color::hex(0x475569), 0.72),
        )));
        let _: usize = world.spawn_object(
            "ground",
            ground_m,
            Transform3D::new(Vec3::new(0.0, -0.2, -6.0), 0.0, Vec3::splat(1.0)),
            PbrMaterial::dielectric(Color::hex(0x475569), 0.72),
            true,
        );
        let _: usize = world.spawn_object(
            "hero_box",
            box_m,
            Transform3D::new(Vec3::new(0.0, 1.0, -6.0), 0.45, Vec3::splat(1.0)),
            PbrMaterial::pbr(Color::hex(0xF59E0B), 0.4, 0.28, 0.5),
            true,
        );
        world.set_camera(Camera3D {
            position: Vec3::new(0.0, 2.4, 1.5),
            yaw: -FRAC_PI_2,
            pitch: -0.18,
            fov_deg: 60.0,
            near: 0.25,
            far: 120.0,
        });
        world.ensure_bvh();
        world
    };
    let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
    cfg.set_anti_aliasing(AntiAliasingMode::Off);
    cfg.set_ray_tracing(RayTracingMode::ShadowsOnly);
    let mut world_a: World3D = build_scene();
    let mut world_b: World3D = build_scene();
    let mut renderer_a: Renderer3D = Renderer3D::default();
    let mut renderer_b: Renderer3D = Renderer3D::default();
    let frame_a: ImageBuffer = renderer_a.render_world(&mut world_a, 64, 36, &cfg);
    let frame_b: ImageBuffer = renderer_b.render_world(&mut world_b, 64, 36, &cfg);
    let pix_a: &[u8] = frame_a.get_pixels();
    let pix_b: &[u8] = frame_b.get_pixels();
    assert_eq!(pix_a.len(), 64 * 36 * 4);
    assert_eq!(pix_a, pix_b);
    let mut fnv_a: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in pix_a.iter() {
        fnv_a ^= u64::from(byte);
        fnv_a = fnv_a.wrapping_mul(0x0100_0000_01b3);
    }
    assert_ne!(fnv_a, 0);
}

#[test]
fn object_bvh4_edge_cases_nonfinite_invisible_distance_and_math_lerp_nan() {
    assert_eq!(srgb_oetf_unit(f64::NAN), 0.0);
    assert_eq!(aces_filmic_unit(f32::NAN), 0.0);
    let l2: Vec2 = Vec2::new(1.0, 2.0).lerp(Vec2::new(5.0, 10.0), 0.25);
    assert!((l2.get_x() - 2.0).abs() < 1e-6);
    assert!((l2.get_y() - 4.0).abs() < 1e-6);
    let l4: Vec4 = Vec4::new(1.0, 2.0, 3.0, 4.0).lerp(Vec4::new(5.0, 6.0, 7.0, 8.0), 0.5);
    assert!((l4.get_x() - 3.0).abs() < 1e-6);
    assert!((l4.get_y() - 4.0).abs() < 1e-6);
    assert!((l4.get_z() - 5.0).abs() < 1e-6);
    assert!((l4.get_w() - 6.0).abs() < 1e-6);
    let mut bvh: ObjectBvh4 = ObjectBvh4::new_const();
    let cam: Camera3D = Camera3D {
        position: Vec3::new(0.0, 2.0, 5.0),
        yaw: -FRAC_PI_2,
        pitch: 0.0,
        fov_deg: 60.0,
        near: 0.25,
        far: 120.0,
    };
    let vp: Mat4 = cam.view_projection(16.0 / 9.0);
    let frustum: Frustum3D = Frustum3D::from_view_proj(&vp);
    let planes: [[f32; 4]; 6] = frustum.get_planes();
    let mut vis_out: Vec<u32> = Vec::new();
    assert_eq!(
        bvh.cull_pbr_frustum_distance(
            (&planes, cam.get_position(), 2500.0, (true, true)),
            &[],
            |_: usize| -> (bool, u32) { (true, 1) },
            &mut vis_out,
        ),
        0
    );
    assert!(vis_out.is_empty());
    bvh.cull_world3d_frustum_distance(
        &frustum,
        cam.get_position(),
        2500.0,
        true,
        |_: usize| -> (AxisAlignedBox3D, bool) {
            (AxisAlignedBox3D::new(Vec3::zero(), Vec3::splat(1.0)), true)
        },
        &mut vis_out,
    );
    assert!(vis_out.is_empty());
    bvh.sync_from_bounds(16, |_: usize| -> (AxisAlignedBox3D, bool, u32) {
        (
            AxisAlignedBox3D::new(Vec3::zero(), Vec3::splat(1.0)),
            true,
            1,
        )
    });
    assert!(bvh.nodes.is_empty());
    let mut world: World3D = World3D::default();
    let box_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "bvh_edge_box",
        1.0,
        1.0,
        1.0,
        false,
        PbrMaterial::default(),
    )));
    let mut vis_flags: Vec<bool> = Vec::with_capacity(70);
    for idx in 0..70usize {
        let pos: Vec3 = if idx < 16 {
            Vec3::new((idx as f32 - 7.5) * 0.2, 2.0, -6.0)
        } else if idx < 32 {
            Vec3::new(200.0 + (idx as f32) * 2.0, 2.0, -20.0)
        } else if idx < 64 {
            Vec3::new((idx as f32 - 48.0) * 2.0, 2.0, -500.0)
        } else {
            Vec3::new((idx as f32 - 66.0) * 2.0, 2.0, 40.0)
        };
        let obj_idx: usize = world.spawn_object(
            &format!("bvh_obj_{idx}"),
            box_m,
            Transform3D::new(pos, 0.0, Vec3::splat(1.0)),
            PbrMaterial::default(),
            false,
        );
        if idx == 69 {
            world.get_mut_objects()[obj_idx].set_world_bounds(AxisAlignedBox3D::new(
                Vec3::new(f32::NAN, f32::NAN, f32::NAN),
                Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY),
            ));
        }
        vis_flags.push(!(16..32).contains(&idx));
    }
    let objs: &[SceneObject3D] = world.get_objects().as_slice();
    bvh.sync_from_bounds(
        objs.len(),
        |obj_idx: usize| -> (AxisAlignedBox3D, bool, u32) {
            (objs[obj_idx].get_world_bounds(), vis_flags[obj_idx], 2)
        },
    );
    let culled_m: u32 = bvh.cull_pbr_frustum_distance(
        (&planes, cam.get_position(), 2500.0, (true, true)),
        objs,
        |obj_idx: usize| -> (bool, u32) { (vis_flags[obj_idx], 2) },
        &mut vis_out,
    );
    assert!(culled_m > 0);
    assert!(vis_out.contains(&0));
    assert!(!vis_out.contains(&20));
    assert!(!vis_out.contains(&40));
    let mut w3d_vis: Vec<u32> = Vec::new();
    bvh.cull_world3d_frustum_distance(
        &frustum,
        cam.get_position(),
        2500.0,
        true,
        |obj_idx: usize| -> (AxisAlignedBox3D, bool) {
            (objs[obj_idx].get_world_bounds(), vis_flags[obj_idx])
        },
        &mut w3d_vis,
    );
    assert!(w3d_vis.contains(&0));
    assert!(!w3d_vis.contains(&20));
    assert!(!w3d_vis.contains(&40));
    let mut w3d_no_frustum: Vec<u32> = Vec::new();
    bvh.cull_world3d_frustum_distance(
        &frustum,
        cam.get_position(),
        2500.0,
        false,
        |obj_idx: usize| -> (AxisAlignedBox3D, bool) {
            (objs[obj_idx].get_world_bounds(), vis_flags[obj_idx])
        },
        &mut w3d_no_frustum,
    );
    assert!(w3d_no_frustum.len() >= w3d_vis.len());
    bvh.sync_from_bounds(140, |obj_idx: usize| -> (AxisAlignedBox3D, bool, u32) {
        let base: Vec3 = Vec3::new((obj_idx as f32) * 3.0, 0.0, -10.0);
        (
            AxisAlignedBox3D::new(base, base.add(Vec3::splat(1.0))),
            true,
            1,
        )
    });
    assert!(!bvh.nodes.is_empty());
}

#[test]
fn world3d_pbr_setters_light_caps_skin_dqs_morph_alpha_and_cockpit_override() {
    let mut world: World3D = World3D::default();
    let box_mesh: Mesh3D =
        Mesh3D::box_mesh("pbr_cov_box", 1.5, 1.5, 1.5, false, PbrMaterial::default());
    let mut morph_mesh: Mesh3D = Mesh3D::box_mesh(
        "pbr_cov_morph",
        1.5,
        1.5,
        1.5,
        false,
        PbrMaterial::default(),
    );
    let v_count: usize = morph_mesh.get_vertices().len();
    let mut mt: MorphTarget3D = MorphTarget3D::default();
    let _: &mut MorphTarget3D =
        mt.set_name("Lift".to_string())
            .set_delta_positions(vec![[0.0, 0.15, 0.0]; v_count]);
    let _: &mut Mesh3D = morph_mesh.set_morph_targets(vec![mt]);
    let box_id: usize = world.register_mesh(MeshLodChain::from_mesh(box_mesh));
    let morph_id: usize = world.register_mesh(MeshLodChain::from_mesh(morph_mesh));
    let empty_id: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::from_parts(
        "empty_mesh".to_string(),
        Vec::new(),
        Vec::new(),
        PbrMaterial::default(),
    )));
    let opaque_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let mut alpha_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let _: &mut PrincipledMaterial3D = alpha_mat
        .set_alpha_mode(AlphaMode3D::Blend)
        .set_base_color_factor([0.3, 0.7, 0.9, 0.45]);
    let _: &mut World3D = world.set_principled_materials(vec![opaque_mat, alpha_mat]);
    let pl: PointLight3D =
        PointLight3D::new(Vec3::new(0.0, 4.0, -8.0), Color::hex(0x38BDF8), 3.0, 24.0);
    let sl: SpotLight3D = SpotLight3D::new(
        Vec3::new(2.0, 6.0, -6.0),
        Vec3::new(0.0, -1.0, 0.0),
        Color::hex(0xF59E0B),
        4.0,
        28.0,
        (18.0, 32.0),
    );
    let al: AreaLight3D = AreaLight3D::new_rect(
        Vec3::new(-2.0, 5.0, -7.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.95, 0.9),
        3.0,
        (2.0, 1.5),
        20.0,
    );
    let _: &mut World3D = world.set_point_lights(vec![pl; PBR_MAX_LOCAL_LIGHTS + 2]);
    let _: &mut World3D = world.set_spot_lights(vec![sl; 2]);
    let _: &mut World3D = world.set_area_lights(vec![al; 2]);
    let joint_node: u32 = world
        .get_mut_scene_graph()
        .add_node(SceneNode3D::from_name("joint_root", None));
    let morph_node: u32 = world
        .get_mut_scene_graph()
        .add_node(SceneNode3D::from_name("morph_host", None));
    world
        .get_mut_scene_graph()
        .attach_morph_weights(morph_node, &[0.6, 0.25]);
    let _: usize = world.get_mut_scene_graph().propagate_world_matrices();
    let mut skin: Skin3D = Skin3D::default();
    let _: &mut Skin3D = skin
        .set_name("armature_dqs".to_string())
        .set_joints(vec![joint_node])
        .set_inverse_bind_matrices(vec![Mat4::identity()])
        .set_skinning_mode(SkinningMode::DualQuaternion);
    world.get_mut_skins().push(skin);
    let skinned_idx: usize = world.spawn_object(
        "skinned_dqs",
        box_id,
        Transform3D::new(Vec3::new(-3.0, 0.0, -8.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let _: &mut SceneObject3D = world.get_mut_objects()[skinned_idx]
        .set_skin_id(Some(0))
        .set_principled_material_id(Some(0));
    let morphed_idx: usize = world.spawn_object(
        "morphed_obj",
        morph_id,
        Transform3D::new(Vec3::new(0.0, 0.0, -8.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let _: &mut SceneObject3D = world.get_mut_objects()[morphed_idx]
        .set_node_id(Some(morph_node))
        .set_principled_material_id(Some(0));
    let alpha_idx: usize = world.spawn_object(
        "alpha_obj",
        box_id,
        Transform3D::new(Vec3::new(3.0, 0.0, -8.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let _: &mut SceneObject3D =
        world.get_mut_objects()[alpha_idx].set_principled_material_id(Some(1));
    let fallback_idx: usize = world.spawn_object(
        "fallback_mat_obj",
        box_id,
        Transform3D::new(Vec3::new(0.0, 2.5, -8.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::pbr(Color::hex(0xEF4444), 0.1, 0.4, 0.2),
        false,
    );
    let _: usize = world.spawn_object(
        "empty_mesh_obj",
        empty_id,
        Transform3D::new(Vec3::new(1.0, 0.0, -8.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let _: usize = world.spawn_object(
        "far_culled_obj",
        box_id,
        Transform3D::new(Vec3::new(0.0, 0.0, -800.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let _: usize = world.spawn_object(
        "behind_culled_obj",
        box_id,
        Transform3D::new(Vec3::new(0.0, 0.0, 40.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    world.set_camera(Camera3D {
        position: Vec3::new(0.0, 2.0, 2.0),
        yaw: -FRAC_PI_2,
        pitch: -0.05,
        fov_deg: 60.0,
        near: 0.25,
        far: 120.0,
    });
    let mut quality: RenderQualityConfig = RenderQualityConfig::default();
    quality.set_draw_distance(120.0);
    quality.set_frustum_culling(true);
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass: GpuPbrScenePass = GpuPbrScenePass::default();
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass);
    assert_eq!(pass.get_local_lights().len(), PBR_MAX_LOCAL_LIGHTS);
    assert!(!pass.get_bone_matrices().is_empty());
    assert!(!pass.get_morph_weights().is_empty());
    let mut all_flags: u32 = 0;
    for inst in pass.get_instances().iter() {
        all_flags |= inst.get_material_skin_morph_flags()[3];
    }
    assert_ne!(all_flags & PBR_INST_FLAG_SKINNED, 0);
    assert_ne!(all_flags & PBR_INST_FLAG_DQS, 0);
    assert_ne!(all_flags & PBR_INST_FLAG_MORPHED, 0);
    assert_ne!(all_flags & PBR_INST_FLAG_ALPHA_BLEND, 0);
    let rev_before: u64 = pass.get_materials_revision();
    let _: &mut SceneObject3D = world.get_mut_objects()[fallback_idx]
        .set_material(PbrMaterial::pbr(Color::hex(0x22C55E), 0.8, 0.2, 0.6));
    world.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut pass);
    assert_ne!(pass.get_materials_revision(), rev_before);
    let (mesh_buf, mesh_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        world.build_gpu_mesh_buffer(1);
    let snap_small: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let snaps_small: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(snap_small);
    let w3d_small: GpuWorld3dScenePass = world.build_gpu_scene_pass(
        &snaps_small,
        0.5,
        (1280, 720),
        &quality,
        (&mesh_buf, mesh_ranges.as_slice()),
    );
    assert!(!w3d_small.get_instances().is_empty());
    let mut city: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let idle_input: InputState = InputState::new();
    city.set_camera_mode_enum(CameraMode3D::Cockpit);
    city.step_simulation(1.0 / 60.0, &idle_input, &actions);
    let mut city_pbr: GpuPbrScenePass = GpuPbrScenePass::default();
    city.build_gpu_pbr_scene_pass_into((1280, 720), &quality, &mut belt, &mut city_pbr);
    assert!(!city_pbr.get_draw_batches().is_empty());
    let (city_buf, city_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        city.build_gpu_mesh_buffer(2);
    let city_snap: World3DSnapshot =
        World3DSnapshot::capture(&city, 1, true, Vec::new(), Vec::new());
    let city_snaps: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(city_snap);
    let city_w3d: GpuWorld3dScenePass = city.build_gpu_scene_pass(
        &city_snaps,
        0.5,
        (1280, 720),
        &quality,
        (&city_buf, city_ranges.as_slice()),
    );
    assert!(!city_w3d.get_instances().is_empty());
}

#[test]
fn renderer3d_wide_grid_denoise_agx_alpha_mask_and_city_bloom_road_parity() {
    let mut world: World3D = World3D::default();
    let ground_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "wide_ground",
        40.0,
        0.4,
        40.0,
        false,
        PbrMaterial::dielectric(Color::hex(0x475569), 0.7),
    )));
    let box_m: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "wide_box",
        3.0,
        3.0,
        3.0,
        false,
        PbrMaterial::pbr(Color::hex(0x38BDF8), 0.3, 0.25, 0.5),
    )));
    let _: usize = world.spawn_object(
        "wide_ground_obj",
        ground_m,
        Transform3D::new(Vec3::new(0.0, -0.2, -6.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::dielectric(Color::hex(0x475569), 0.7),
        true,
    );
    let hero_idx: usize = world.spawn_object(
        "wide_box_obj",
        box_m,
        Transform3D::new(Vec3::new(0.0, 1.5, -5.0), 0.25, Vec3::splat(1.0)),
        PbrMaterial::pbr(Color::hex(0x38BDF8), 0.3, 0.25, 0.5),
        true,
    );
    world.set_camera(Camera3D {
        position: Vec3::new(0.0, 2.0, 1.5),
        yaw: -FRAC_PI_2,
        pitch: -0.1,
        fov_deg: 60.0,
        near: 0.25,
        far: 120.0,
    });
    world.ensure_bvh();
    let mut wide_cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    wide_cfg.set_anti_aliasing(AntiAliasingMode::Off);
    wide_cfg.set_ray_tracing(RayTracingMode::ShadowsAndReflections);
    let mut renderer: Renderer3D = Renderer3D::default();
    let wide_frame: ImageBuffer = renderer.render_world(&mut world, 1040, 16, &wide_cfg);
    assert_eq!(wide_frame.get_pixels().len(), 1040 * 16 * 4);
    let mut mask_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let _: &mut PrincipledMaterial3D = mask_mat
        .set_alpha_mode(AlphaMode3D::Mask)
        .set_alpha_cutoff(0.95)
        .set_base_color_factor([0.9, 0.4, 0.2, 0.05]);
    let _: &mut World3D = world.set_principled_materials(vec![mask_mat]);
    let _: &mut SceneObject3D =
        world.get_mut_objects()[hero_idx].set_principled_material_id(Some(0));
    world.set_use_agx_tonemap(true);
    let agx_frame: ImageBuffer = renderer.render_world(&mut world, 32, 24, &wide_cfg);
    assert_eq!(agx_frame.get_pixels().len(), 32 * 24 * 4);
    let mut city: World3D = World3D::create_open_world_city();
    let actions: ActionMap = ActionMap::default();
    let idle_input: InputState = InputState::new();
    city.step_simulation(1.0 / 60.0, &idle_input, &actions);
    city.ensure_bvh();
    let mut city_cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    city_cfg.set_anti_aliasing(AntiAliasingMode::Off);
    let city_frame: ImageBuffer = renderer.render_world(&mut city, 160, 96, &city_cfg);
    assert_eq!(city_frame.get_pixels().len(), 160 * 96 * 4);
}

#[test]
fn zero_quality_downgrade_guard_across_presets_governor_and_fluid_1to1() {
    for preset in [
        QualityPreset::Low,
        QualityPreset::Medium,
        QualityPreset::High,
        QualityPreset::Ultra,
        QualityPreset::Cinematic,
    ] {
        let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(preset);
        assert!((cfg.get_resolution_scale() - 1.0).abs() < 1.0e-5);
        assert!(!cfg.get_dynamic_resolution());
        let orig_lod: f32 = cfg.get_lod_bias();
        cfg.adjust_dynamic_resolution(55.0);
        assert!((cfg.get_resolution_scale() - 1.0).abs() < 1.0e-5);
        assert!((cfg.get_lod_bias() - orig_lod).abs() < 1.0e-5);
        assert!(!cfg.get_dynamic_resolution());
    }
    let mut non_finite_cfg: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::High);
    non_finite_cfg.set_resolution_scale(0.5);
    non_finite_cfg.adjust_dynamic_resolution(40.0);
    assert!((non_finite_cfg.get_resolution_scale() - 1.0).abs() < 1.0e-5);
    let mut gov: AdaptiveFrameGovernor =
        AdaptiveFrameGovernor::for_target_hz(120.0).with_scale_bounds(0.40, 1.0);
    assert!((gov.get_min_scale() - 1.0).abs() < 1.0e-5);
    assert!((gov.get_current_scale() - 1.0).abs() < 1.0e-5);
    let nan_gov: AdaptiveFrameGovernor =
        AdaptiveFrameGovernor::default().with_scale_bounds(f32::NAN, f32::NAN);
    assert!((nan_gov.get_min_scale() - 1.0).abs() < 1.0e-5);
    let mut cfg: RenderQualityConfig =
        RenderQualityConfig::for_target_hz(QualityPreset::Cinematic, 120.0);
    let init_lod: f32 = cfg.get_lod_bias();
    let mut last_tele: FramePacingTelemetry3D = FramePacingTelemetry3D::default();
    for _ in 0..60_usize {
        last_tele = gov.record_frame(50.0, &mut cfg);
    }
    assert!((cfg.get_resolution_scale() - 1.0).abs() < 1.0e-5);
    assert!((cfg.get_lod_bias() - init_lod).abs() < 1.0e-5);
    assert!((last_tele.get_effective_resolution_scale() - 1.0).abs() < 1.0e-5);
    assert_eq!(last_tele.get_effective_rt_stride_bias(), 0);
    assert!(last_tele.get_budget_utilization() > 1.0);
    let mut cool_tele: FramePacingTelemetry3D = FramePacingTelemetry3D::default();
    for _ in 0..20_usize {
        cool_tele = gov.record_frame(2.0, &mut cfg);
    }
    assert!((cool_tele.get_effective_resolution_scale() - 1.0).abs() < 1.0e-5);
    let mid_tele: FramePacingTelemetry3D = gov.record_frame(8.33, &mut cfg);
    assert!((mid_tele.get_effective_resolution_scale() - 1.0).abs() < 1.0e-5);
    let mut gpu_scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let mut gpu_dl: DisplayList = DisplayList::default();
    gpu_dl.reset(Size::new(1200.0, 800.0), 2.0);
    gpu_dl.set_direct_gpu_scene_enabled(true);
    {
        let mut gpu_ctx: GameRenderContext<'_> =
            GameRenderContext::new(Rect::new(0.0, 0.0, 1200.0, 800.0), &mut gpu_dl);
        assert!((gpu_ctx.scene_workload_scale() - 1.0).abs() < 1.0e-5);
        gpu_scene.render(0.5, &mut gpu_ctx);
    }
    let gpu_dims: Option<(u32, u32)> = match gpu_dl.gpu_scene_pass_clone() {
        Some(DirectGpuScenePass::OceanFluid(ocean)) => {
            Some((ocean.get_target_width(), ocean.get_target_height()))
        }
        _ => None,
    };
    assert_eq!(gpu_dims, Some((2400, 1600)));
    let mut sw_scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let mut sw_dl: DisplayList = DisplayList::default();
    sw_dl.reset(Size::new(900.0, 600.0), 1.5);
    sw_dl.set_direct_gpu_scene_enabled(false);
    {
        let mut sw_ctx: GameRenderContext<'_> =
            GameRenderContext::new(Rect::new(0.0, 0.0, 900.0, 600.0), &mut sw_dl);
        sw_scene.render(0.5, &mut sw_ctx);
    }
    let sw_dims: Option<(u32, u32)> =
        sw_dl
            .get_commands()
            .iter()
            .find_map(|cmd: &DrawCommand| match cmd {
                DrawCommand::SharedImage { width, height, .. } => Some((*width, *height)),
                DrawCommand::Image { buffer, .. } => {
                    Some((buffer.get_width(), buffer.get_height()))
                }
                _ => None,
            });
    assert_eq!(sw_dims, Some((1350, 900)));
}

#[test]
fn tilemap_dirty_chunk_bitset_rebuilds_only_modified_chunks_incrementally() {
    let mut map: TileMap = TileMap::empty(64, 64, 16.0);
    let stone: u16 = map.add_palette_entry(TilePaletteEntry::new(
        Color::hex(0x475569),
        Color::hex(0x94A3B8),
        true,
    ));
    assert_eq!(map.dirty_chunk_count(), 16);
    map.set_tile(2, 2, stone);
    map.set_tile(3, 2, stone);
    map.rebuild_chunk_cache();
    assert_eq!(map.get_last_rebuilt_chunk_count(), 16);
    assert_eq!(map.dirty_chunk_count(), 0);
    assert_eq!(map.cached_chunks().len(), 1);
    map.set_tile(20, 20, stone);
    assert_eq!(map.dirty_chunk_count(), 1);
    map.rebuild_chunk_cache();
    assert_eq!(map.get_last_rebuilt_chunk_count(), 1);
    assert_eq!(map.cached_chunks().len(), 2);
    map.set_tile(20, 20, 0);
    map.rebuild_chunk_cache();
    assert_eq!(map.get_last_rebuilt_chunk_count(), 1);
    assert_eq!(map.cached_chunks().len(), 1);
    map.set_tile(4, 2, stone);
    map.rebuild_chunk_cache();
    assert_eq!(map.get_last_rebuilt_chunk_count(), 1);
    assert_eq!(map.cached_chunks()[0].get_runs()[0].get_span_cols(), 3);
    let grass: u16 = map.add_palette_entry(TilePaletteEntry::new(
        Color::hex(0x22C55E),
        Color::hex(0x15803D),
        false,
    ));
    assert_eq!(map.dirty_chunk_count(), 16);
    map.set_tile(50, 50, grass);
    map.rebuild_chunk_cache();
    assert_eq!(map.get_last_rebuilt_chunk_count(), 16);
    assert_eq!(map.cached_chunks().len(), 2);
}

#[test]
fn game_engine3d_neon_midnight_rainstorm_preserves_natural_dark_shadow_details() {
    let mut world: World3D = World3D::create_open_world_city();
    let _: f32 = world.set_time_of_day_preset(TimeOfDayPreset3D::NeonMidnight);
    world.set_weather_preset(WeatherPreset3D::Rainstorm);
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let mut frame: ImageBuffer = renderer.render_world(&mut world, 320, 180, &quality);
    for _ in 0..8usize {
        frame = renderer.render_world(&mut world, 320, 180, &quality);
    }
    let w: usize = frame.get_width() as usize;
    let h: usize = frame.get_height() as usize;
    let px: &[u8] = frame.get_pixels();
    let total_px: usize = w * h;
    let mut luma_sum: f64 = 0.0;
    let mut crushed_black_px: usize = 0;
    let mut distinct_luma: [bool; 256] = [false; 256];
    for idx in (0..px.len()).step_by(4) {
        let luma: f64 = 0.2126 * (px[idx] as f64)
            + 0.7152 * (px[idx + 1] as f64)
            + 0.0722 * (px[idx + 2] as f64);
        luma_sum += luma;
        let bucket: usize = (luma.round() as usize).min(255);
        distinct_luma[bucket] = true;
        if luma < 8.0 {
            crushed_black_px += 1;
        }
    }
    let mean_luma: f64 = luma_sum / (total_px.max(1) as f64);
    let crushed_ratio: f64 = (crushed_black_px as f64) / (total_px.max(1) as f64);
    let distinct_count: usize = distinct_luma.iter().filter(|used: &&bool| **used).count();
    assert!(
        (26.0..=98.0).contains(&mean_luma),
        "NeonMidnight+Rainstorm must remain natural dark night with legible details (mean_luma={mean_luma:.1})"
    );
    assert!(
        crushed_ratio < 0.22,
        "NeonMidnight+Rainstorm must avoid crushed pitch-black shadows (crushed_ratio={crushed_ratio:.3})"
    );
    assert!(
        distinct_count >= 55,
        "NeonMidnight+Rainstorm must preserve rich tonal detail gradation (distinct_luma={distinct_count})"
    );
    let mut car_min_luma: f64 = 255.0;
    let mut car_max_luma: f64 = 0.0;
    let mut car_visible_red: usize = 0;
    for py in ((h * 56) / 100)..((h * 86) / 100) {
        for pxx in ((w * 38) / 100)..((w * 62) / 100) {
            let idx: usize = (py * w + pxx) * 4;
            let r: f64 = px[idx] as f64;
            let g: f64 = px[idx + 1] as f64;
            let b: f64 = px[idx + 2] as f64;
            let luma: f64 = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            car_min_luma = car_min_luma.min(luma);
            car_max_luma = car_max_luma.max(luma);
            if r > 32.0 && r > g * 1.25 && r > b * 1.15 {
                car_visible_red += 1;
            }
        }
    }
    assert!(
        car_visible_red >= 40 && (car_max_luma - car_min_luma) >= 45.0,
        "hero supercar must retain clearly legible bodywork detail at night (visible_red={car_visible_red}, contrast={:.1})",
        car_max_luma - car_min_luma
    );
}

#[test]
fn game_engine3d_rain_never_penetrates_overhead_canopies_tunnels_or_bus_shelters() {
    let mut world: World3D = World3D::create_open_world_city();
    let _: f32 = world.set_time_of_day_preset(TimeOfDayPreset3D::NeonMidnight);
    world.set_weather_preset(WeatherPreset3D::Rainstorm);
    let roofs: Vec<AxisAlignedBox3D> = world.collect_rain_roof_occluders();
    assert!(
        !roofs.is_empty(),
        "city world must expose overhead tunnel, bus shelter, and bridge rain occluders"
    );
    let tunnel_roof: AxisAlignedBox3D = roofs
        .iter()
        .copied()
        .find(|box_aabb: &AxisAlignedBox3D| {
            let min_v: Vec3 = box_aabb.get_min();
            let max_v: Vec3 = box_aabb.get_max();
            min_v.get_x() <= -5.0
                && max_v.get_x() >= 5.0
                && min_v.get_z() <= -50.0
                && max_v.get_z() >= -65.0
        })
        .expect("minato tunnel ceiling occluder must be collected");
    let shelter_center: Vec3 = Vec3::new(
        (tunnel_roof.get_min().get_x() + tunnel_roof.get_max().get_x()) * 0.5,
        tunnel_roof.get_max().get_y() + 0.35,
        (tunnel_roof.get_min().get_z() + tunnel_roof.get_max().get_z()) * 0.5,
    );
    world.get_mut_niagara().clear();
    let mut drop_cfg: NiagaraEmitterConfig3D = NiagaraEmitterConfig3D::default();
    let _: &mut NiagaraEmitterConfig3D = drop_cfg
        .set_origin(shelter_center)
        .set_base_velocity(Vec3::new(0.0, -22.0, 0.0))
        .set_velocity_spread(0.0)
        .set_min_lifetime(1.0)
        .set_max_lifetime(1.0);
    world.get_mut_niagara().emit_burst(16, &drop_cfg);
    assert_eq!(world.get_niagara().get_active_count(), 16);
    let remaining: usize = world
        .get_mut_niagara()
        .update_with_roofs(1.0 / 30.0, 0.0, &roofs);
    assert_eq!(
        remaining, 0,
        "falling rain streaks must be culled at overhead roof/canopy surface instead of penetrating underneath"
    );
    let under_point: Vec3 = Vec3::new(
        shelter_center.get_x(),
        tunnel_roof.get_min().get_y() - 1.0,
        shelter_center.get_z(),
    );
    assert!(World3D::is_point_under_rain_roof(under_point, &roofs));
    assert!(!World3D::is_point_under_rain_roof(
        Vec3::new(
            shelter_center.get_x(),
            tunnel_roof.get_max().get_y() + 5.0,
            shelter_center.get_z()
        ),
        &roofs
    ));
}

#[test]
fn vehicle_rear_plate_bezel_side_walls_have_outward_facing_winding() {
    let lambo: Mesh3D = Mesh3D::aventador_svj(
        "bezel_winding_lambo",
        World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12),
    );
    let verts: &[Vertex3D] = lambo.get_vertices().as_slice();
    let indices: &[[u32; 3]] = lambo.get_indices().as_slice();
    let bezel_center: Vec3 = Vec3::new(0.0, 0.54, 2.412);
    let mut side_wall_tris: usize = 0;
    let mut outward_tris: usize = 0;
    for tri in indices.iter() {
        let p0: Vec3 = verts[tri[0] as usize].get_position();
        let p1: Vec3 = verts[tri[1] as usize].get_position();
        let p2: Vec3 = verts[tri[2] as usize].get_position();
        let all_on_bezel: bool = [p0, p1, p2].iter().all(|pt: &Vec3| {
            pt.get_x().abs() <= 0.27
                && (pt.get_y() - 0.54).abs() <= 0.075
                && pt.get_z() >= 2.402
                && pt.get_z() <= 2.422
        });
        if !all_on_bezel {
            continue;
        }
        let normal: Vec3 = p1.sub(p0).cross(p2.sub(p0));
        if normal.length_sq() <= 1.0e-12 {
            continue;
        }
        let unit_n: Vec3 = normal.normalize();
        if unit_n.get_z().abs() >= 0.25 {
            continue;
        }
        side_wall_tris += 1;
        let centroid: Vec3 = Vec3::new(
            (p0.get_x() + p1.get_x() + p2.get_x()) / 3.0,
            (p0.get_y() + p1.get_y() + p2.get_y()) / 3.0,
            (p0.get_z() + p1.get_z() + p2.get_z()) / 3.0,
        );
        let radial: Vec3 = Vec3::new(
            centroid.get_x() - bezel_center.get_x(),
            centroid.get_y() - bezel_center.get_y(),
            0.0,
        );
        if unit_n.dot(radial) > 0.0 {
            outward_tris += 1;
        }
    }
    assert!(
        side_wall_tris >= 8,
        "expected >= 8 rear plate bezel side-wall triangles, found {side_wall_tris}"
    );
    assert_eq!(
        outward_tris, side_wall_tris,
        "all rear plate bezel side-wall triangles must have outward-facing winding"
    );
}

#[test]
fn rainstorm_initial_burst_respects_ground_roof_probe() {
    let mut world: World3D = World3D::create_open_world_city();
    let roofs: Vec<AxisAlignedBox3D> = world.collect_rain_roof_occluders();
    let tunnel_roof: AxisAlignedBox3D = roofs
        .iter()
        .copied()
        .find(|box_aabb: &AxisAlignedBox3D| {
            let min_v: Vec3 = box_aabb.get_min();
            let max_v: Vec3 = box_aabb.get_max();
            min_v.get_x() <= -5.0
                && max_v.get_x() >= 5.0
                && min_v.get_z() <= -50.0
                && max_v.get_z() >= -65.0
        })
        .expect("minato tunnel ceiling");
    let tx: f32 = (tunnel_roof.get_min().get_x() + tunnel_roof.get_max().get_x()) * 0.5;
    let tz: f32 = (tunnel_roof.get_min().get_z() + tunnel_roof.get_max().get_z()) * 0.5;
    let cam_y: f32 = (tunnel_roof.get_min().get_y() - 1.5).max(1.2);
    let mut cam: Camera3D = world.get_camera();
    cam.set_position(Vec3::new(tx, cam_y, tz + 14.0));
    cam.set_yaw(-core::f32::consts::FRAC_PI_2);
    cam.set_pitch(0.0);
    world.set_camera(cam);
    world.get_mut_niagara().clear();
    world.set_weather_preset(WeatherPreset3D::Rainstorm);
    assert_eq!(
        world.get_niagara().get_active_count(),
        0,
        "initial Rainstorm burst must suppress spawn when spawn_ground_probe lies beneath a tunnel roof"
    );
    let initial_rebuilds: u64 = world.get_rain_roof_cache_rebuilds();
    assert_eq!(initial_rebuilds, 1);
    let sim_input: InputState = InputState::default();
    let sim_actions: ActionMap = ActionMap::default();
    for _ in 0..25usize {
        world.step_simulation(1.0 / 60.0, &sim_input, &sim_actions);
    }
    assert_eq!(
        world.get_rain_roof_cache_rebuilds(),
        initial_rebuilds,
        "steady-state rainstorm ticks must reuse cached static rain roof occluders with zero rebuilds"
    );
}

#[test]
fn supercar_all_angle_geometry_gt_wing_v12_bay_mustang_stripes_and_watertight_arches() {
    let lambo_mat: PbrMaterial = World3D::hero_vehicle_material(HeroVehicleStyle::AventadorV12);
    let mustang_mat: PbrMaterial = World3D::hero_vehicle_material(HeroVehicleStyle::ShelbyCobra);
    let lambo_chassis: Mesh3D = build_lamborghini_chassis_mesh("audit_lambo_chassis", lambo_mat);
    let lambo_cockpit: Mesh3D = build_lamborghini_cockpit_mesh("audit_lambo_cockpit", lambo_mat);
    let lambo_wheel: Mesh3D = build_lamborghini_wheel_mesh("audit_lambo_wheel");
    let mustang_chassis: Mesh3D =
        build_mustang_s650_chassis_mesh("audit_mustang_chassis", mustang_mat);
    let mustang_cockpit: Mesh3D =
        build_mustang_s650_cockpit_mesh("audit_mustang_cockpit", mustang_mat);
    assert!(
        !lambo_cockpit.get_is_closed(),
        "open-windshield lamborghini cockpit mesh must not enable closed backface culling"
    );
    assert!(
        !mustang_cockpit.get_is_closed(),
        "open-windshield mustang cockpit mesh must not enable closed backface culling"
    );
    let lambo_wing_verts: usize = lambo_chassis
        .get_vertices()
        .iter()
        .filter(|v: &&Vertex3D| {
            let p: Vec3 = v.get_position();
            p.get_z() >= 2.08 && p.get_y() >= 1.02 && p.get_x().abs() >= 0.65
        })
        .count();
    assert!(
        lambo_wing_verts >= 36,
        "lamborghini must include sculpted swan-neck GT rear wing geometry (got {lambo_wing_verts})"
    );
    let lambo_v12_red_tris: usize = lambo_chassis
        .get_indices()
        .iter()
        .enumerate()
        .filter(|(ti, tri): &(usize, &[u32; 3])| {
            let slot: u16 = lambo_chassis.get_tri_materials()[*ti];
            if slot != LAMBO_SLOT_ENGINE_RED {
                return false;
            }
            let p: Vec3 = lambo_chassis.get_vertices()[tri[0] as usize].get_position();
            p.get_z() >= 0.80 && p.get_z() <= 2.02 && p.get_y() >= 0.88
        })
        .count();
    assert!(
        lambo_v12_red_tris >= 24,
        "lamborghini exposed V12 bay must contain sculpted engine plenums and runners (got {lambo_v12_red_tris})"
    );
    let lambo_static_caliper_tris: usize = lambo_chassis
        .get_tri_materials()
        .iter()
        .filter(|slot: &&u16| **slot == LAMBO_SLOT_CALIPER)
        .count();
    assert_eq!(
        lambo_static_caliper_tris, 0,
        "dynamic wheel-less lamborghini chassis must not bake floating static calipers"
    );
    let mustang_static_caliper_tris: usize = mustang_chassis
        .get_tri_materials()
        .iter()
        .filter(|slot: &&u16| **slot == MUSTANG_SLOT_CALIPER)
        .count();
    assert_eq!(
        mustang_static_caliper_tris, 0,
        "dynamic wheel-less mustang chassis must not bake floating static calipers"
    );
    let mustang_stripe_tris: usize = mustang_chassis
        .get_indices()
        .iter()
        .enumerate()
        .filter(|(ti, tri): &(usize, &[u32; 3])| {
            let slot: u16 = mustang_chassis.get_tri_materials()[*ti];
            if slot != MUSTANG_SLOT_DARK_CHROME {
                return false;
            }
            let p: Vec3 = mustang_chassis.get_vertices()[tri[0] as usize].get_position();
            p.get_z() >= -2.28
                && p.get_z() <= -0.70
                && p.get_x().abs() >= 0.04
                && p.get_x().abs() <= 0.32
                && p.get_y() >= 0.78
        })
        .count();
    assert!(
        mustang_stripe_tris >= 16,
        "mustang s650 must include sculpted twin Le Mans racing stripes on hood (got {mustang_stripe_tris})"
    );
    let lambo_header_max_y: f32 = lambo_cockpit
        .get_vertices()
        .iter()
        .filter(|v: &&Vertex3D| {
            let p: Vec3 = v.get_position();
            (p.get_z() + 0.26).abs() < 0.08 && p.get_x().abs() <= 0.60
        })
        .map(|v: &Vertex3D| v.get_position().get_y())
        .fold(0.0_f32, f32::max);
    assert!(
        (1.10..=1.185).contains(&lambo_header_max_y),
        "lamborghini cockpit header must meet A-pillar top seamlessly without 11cm gap (got {lambo_header_max_y})"
    );
    let mustang_header_max_y: f32 = mustang_cockpit
        .get_vertices()
        .iter()
        .filter(|v: &&Vertex3D| {
            let p: Vec3 = v.get_position();
            (p.get_z() + 0.02).abs() < 0.08 && p.get_x().abs() <= 0.62
        })
        .map(|v: &Vertex3D| v.get_position().get_y())
        .fold(0.0_f32, f32::max);
    assert!(
        (1.32..=1.405).contains(&mustang_header_max_y),
        "mustang cockpit header must meet A-pillar top seamlessly without 9cm gap (got {mustang_header_max_y})"
    );
    let mut outer_wheel_accent_tris: usize = 0;
    let mut inner_wheel_accent_tris: usize = 0;
    for (ti, tri) in lambo_wheel.get_indices().iter().enumerate() {
        if lambo_wheel.get_tri_materials()[ti] == WHEEL_STANDALONE_SLOT_ACCENT {
            let cx: f32 = (lambo_wheel.get_vertices()[tri[0] as usize]
                .get_position()
                .get_x()
                + lambo_wheel.get_vertices()[tri[1] as usize]
                    .get_position()
                    .get_x()
                + lambo_wheel.get_vertices()[tri[2] as usize]
                    .get_position()
                    .get_x())
                * (1.0 / 3.0);
            if cx > 0.0 {
                outer_wheel_accent_tris += 1;
            } else {
                inner_wheel_accent_tris += 1;
            }
        }
    }
    assert!(
        outer_wheel_accent_tris > 0 && inner_wheel_accent_tris == 0,
        "standalone forged wheel must show outer accent face only on outer +X side (outer={outer_wheel_accent_tris}, inner={inner_wheel_accent_tris})"
    );
    let mut world: World3D = World3D::create_open_world_city();
    let player_obj_idx: usize = world
        .get_objects()
        .iter()
        .position(|o: &SceneObject3D| o.get_name() == CITY_OBJ_PLAYER_CAR)
        .expect("player hero vehicle must exist");
    let player_mesh_id: usize = world.get_objects()[player_obj_idx].get_mesh_id();
    assert_eq!(
        world.get_mesh_library()[player_mesh_id].get_levels().len(),
        1,
        "hero supercar mesh must use single_level LOD without destructive vertex clustering"
    );
    let wheel_obj_idx: usize = world
        .get_objects()
        .iter()
        .position(|o: &SceneObject3D| o.get_name().starts_with("player_wheel_"))
        .expect("player wheel must exist");
    let wheel_mesh_id: usize = world.get_objects()[wheel_obj_idx].get_mesh_id();
    assert_eq!(
        world.get_mesh_library()[wheel_mesh_id].get_levels().len(),
        1,
        "hero supercar wheels must use single_level LOD without destructive vertex clustering"
    );
    world.set_camera_mode_enum(CameraMode3D::Cockpit);
    let (_, cockpit_mesh_id): (usize, usize) = world
        .active_cockpit_mesh_override()
        .expect("cockpit camera must activate cockpit mesh override");
    let mut packet: GpuFramePacket3D = GpuFramePacket3D::default();
    let mut scratch: GpuFramePacketScratch3D = GpuFramePacketScratch3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    packet.build_from_world_into(&world, 1280, 720, &quality, Mat4::identity(), &mut scratch);
    assert!(
        packet
            .get_batches()
            .iter()
            .any(|b: &GpuMeshDrawBatch3D| b.get_mesh_id() == cockpit_mesh_id),
        "RHI GpuFramePacket3D must honor active_cockpit_mesh_override in Cockpit camera mode"
    );
    let ocean_mesh: Mesh3D =
        Mesh3D::coastal_ocean_ring("hi_ocean", 1800.0, 200.0, 200.0, 64, PbrMaterial::default());
    assert!(
        ocean_mesh.get_indices().len() >= 4000,
        "coastal_ocean_ring must honor >= 64 subdivisions for smooth 3D swells (got {} tris)",
        ocean_mesh.get_indices().len()
    );
    let windows_shader: &str = include_str!("../../src/platform/windows/const.rs");
    assert!(
        MSL_GPU_SCENE_SHADER.contains("in.submat_mode < 0.5")
            && windows_shader
                .contains("submat_mode < 0.5 && (metallic > 0.22 || roughness < 0.36)"),
        "clearcoat must apply selectively to primary car body paint slot rather than chrome/rotors/glass"
    );
    assert!(
        MSL_GPU_SCENE_SHADER.contains("submat_mode - 2.0")
            && windows_shader.contains("submat_mode - 2.0"),
        "direct GPU 3D shaders must preserve real HDR emissive intensity for headlights and taillights"
    );
}

#[test]
fn pbr_gpu_context_restoration_epoch_reuploads_resident_textures() {
    let mut world: World3D = World3D::default();
    let tex: Texture2D3D = Texture2D3D::from_rgba8(
        "pbr_ctx_restore",
        2,
        2,
        vec![255; 16],
        TextureColorSpace::Srgb,
        false,
    )
    .unwrap();
    world.get_mut_textures().push(tex);
    let quality: RenderQualityConfig = RenderQualityConfig::default();
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pass: GpuPbrScenePass = GpuPbrScenePass::default();
    world.build_gpu_pbr_scene_pass_into((640, 360), &quality, &mut belt, &mut pass);
    let uploads_first: usize = pass.get_texture_uploads().len();
    assert_eq!(uploads_first, 1);
    world.build_gpu_pbr_scene_pass_into((640, 360), &quality, &mut belt, &mut pass);
    let uploads_second: usize = pass.get_texture_uploads().len();
    assert_eq!(uploads_second, 0);
    let epoch_before: u64 = World3D::gpu_context_epoch();
    World3D::notify_gpu_context_restored();
    assert!(World3D::gpu_context_epoch() > epoch_before);
    world.build_gpu_pbr_scene_pass_into((640, 360), &quality, &mut belt, &mut pass);
    let uploads_after_restore: usize = pass.get_texture_uploads().len();
    assert_eq!(uploads_after_restore, uploads_first);
}

#[test]
fn input_state_pointer_lock_and_raw_relative_mouse_deltas() {
    let wid: WindowId = WindowId::new(1);
    let mut input: InputState = InputState::new();
    let mut locked_move: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(200.0, 150.0),
        PointerButton::Primary,
        0.0,
        Modifiers::default(),
    );
    locked_move.set_raw_delta(Some(Point::new(12.5, -4.0)));
    input.ingest(&WindowEvent::PointerLockChanged(wid, true));
    assert!(input.get_pointer_locked());
    input.ingest(&WindowEvent::PointerMove(wid, locked_move));
    assert!((input.get_raw_pointer_delta().get_x() - 12.5).abs() < 1e-4);
    assert!((input.get_raw_pointer_delta().get_y() + 4.0).abs() < 1e-4);
    assert!((input.get_pointer_delta().get_x() - 12.5).abs() < 1e-4);
    assert!((input.get_pointer_delta().get_y() + 4.0).abs() < 1e-4);
    assert!(input.has_pending_edges());
    input.ingest(&WindowEvent::PointerMove(wid, locked_move));
    assert!((input.get_raw_pointer_delta().get_x() - 25.0).abs() < 1e-4);
    assert!((input.get_raw_pointer_delta().get_y() + 8.0).abs() < 1e-4);
    let abs_only: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(350.0, 260.0),
        PointerButton::Primary,
        0.0,
        Modifiers::default(),
    );
    input.ingest(&WindowEvent::PointerMove(wid, abs_only));
    assert!((input.get_pointer_delta().get_x() - 25.0).abs() < 1e-4);
    input.begin_frame();
    assert_eq!(input.get_raw_pointer_delta(), Point::new(0.0, 0.0));
    assert_eq!(input.get_pointer_delta(), Point::new(0.0, 0.0));
    input.ingest(&WindowEvent::Focused(wid, false));
    assert!(!input.get_pointer_locked());
    assert_eq!(input.get_raw_pointer_delta(), Point::new(0.0, 0.0));
    let free_a: PointerEvent = PointerEvent::mouse(100.0, 100.0);
    let free_b: PointerEvent = PointerEvent::mouse(118.0, 92.0);
    input.ingest(&WindowEvent::PointerMove(wid, free_a));
    input.begin_frame();
    input.ingest(&WindowEvent::PointerMove(wid, free_b));
    assert!((input.get_pointer_delta().get_x() - 18.0).abs() < 1e-4);
    assert!((input.get_pointer_delta().get_y() + 8.0).abs() < 1e-4);
    let mut free_raw: PointerEvent = PointerEvent::mouse(120.0, 95.0);
    free_raw.set_raw_delta(Some(Point::new(4.0, 3.0)));
    input.begin_frame();
    input.ingest(&WindowEvent::PointerMove(wid, free_raw));
    assert!((input.get_raw_pointer_delta().get_x() - 4.0).abs() < 1e-4);
}

#[test]
fn smooth_legacy_pbr_vertex_colors_and_flat_water_lod_render_cleanly() {
    let mut world: World3D = World3D::default();
    let mut v0: Vertex3D = Vertex3D::new(
        Vec3::new(-1.5, 0.0, 0.0),
        Vec3::new(-0.35, 0.85, 0.35).normalize(),
    );
    let mut v1: Vertex3D = Vertex3D::new(
        Vec3::new(1.5, 0.0, 0.0),
        Vec3::new(0.35, 0.85, 0.35).normalize(),
    );
    let mut v2: Vertex3D = Vertex3D::new(
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(0.0, 0.65, 0.75).normalize(),
    );
    let _: &mut Vertex3D = v0.set_color0([230, 64, 51, 255]).set_flags(8);
    let _: &mut Vertex3D = v1.set_color0([51, 230, 76, 255]).set_flags(8);
    let _: &mut Vertex3D = v2.set_color0([51, 90, 242, 255]).set_flags(8);
    let smooth_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0xD8DCE4), 0.75, 0.18, 0.65);
    let smooth_mesh: Mesh3D = Mesh3D::from_parts(
        "smooth_vcolor_tri".to_string(),
        vec![v0, v1, v2],
        vec![[0, 1, 2]],
        smooth_mat,
    );
    let smooth_id: usize = world.register_mesh(MeshLodChain::single_level(smooth_mesh));
    let _: usize = world.spawn_object(
        "smooth_vcolor_obj",
        smooth_id,
        Transform3D::new(Vec3::new(0.0, 0.5, 0.0), 0.0, Vec3::splat(1.0)),
        smooth_mat,
        true,
    );
    let mut ocean_mat: PbrMaterial = PbrMaterial::pbr(Color::hex(0x2E808E), 0.05, 0.06, 0.86);
    let _: &mut PbrMaterial = ocean_mat.set_surface_detail(SurfaceDetailMode::OceanWater);
    let ocean_lod0: Mesh3D =
        Mesh3D::coastal_ocean_ring("test_ocean_hi", 40.0, 6.0, 6.0, 24, ocean_mat);
    let ocean_lod1: Mesh3D =
        Mesh3D::coastal_ocean_ring("test_ocean_lo", 40.0, 6.0, 6.0, 8, ocean_mat);
    assert!(ocean_lod0.get_indices().len() > ocean_lod1.get_indices().len());
    let ocean_id: usize =
        world.register_mesh(MeshLodChain::from_two_levels(ocean_lod0, ocean_lod1));
    let _: usize = world.spawn_object(
        "test_ocean_obj",
        ocean_id,
        Transform3D::new(Vec3::new(0.0, -0.5, 0.0), 0.0, Vec3::splat(1.0)),
        ocean_mat,
        false,
    );
    let _: usize = world.add_point_light(PointLight3D::new(
        Vec3::new(1.5, 2.2, 2.5),
        Color::hex(0xFFE0B2),
        4.5,
        12.0,
    ));
    let cam: &mut Camera3D = world.get_mut_camera();
    let _: &mut Camera3D = cam.set_position(Vec3::new(0.0, 1.4, 4.2));
    cam.look_at(Vec3::new(0.0, 0.8, 0.0));
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let _: &mut RenderQualityConfig = cfg
        .set_resolution_scale(1.0)
        .set_ray_tracing(RayTracingMode::ShadowsAndReflections);
    let img_rt: ImageBuffer = renderer.render_world(&mut world, 160, 120, &cfg);
    assert_eq!(img_rt.get_width(), 160);
    assert_eq!(img_rt.get_height(), 120);
    assert!(renderer.get_last_stats().get_triangles_drawn() > 0);
    let _: &mut RenderQualityConfig = cfg.set_ray_tracing(RayTracingMode::ShadowsOnly);
    let img_sh: ImageBuffer = renderer.render_world(&mut world, 160, 120, &cfg);
    assert_eq!(img_sh.get_width(), 160);
    assert!(renderer.get_last_stats().get_triangles_drawn() > 0);
    let _: usize = world.add_spot_light(SpotLight3D::new(
        Vec3::new(0.0, 2.5, 3.0),
        Vec3::new(0.0, -0.4, -1.0),
        Color::hex(0x90CAF9),
        6.0,
        14.0,
        (18.0, 35.0),
    ));
    let _: usize = world.add_spot_light(SpotLight3D::new(
        Vec3::new(0.0, 2.5, 3.0),
        Vec3::new(0.0, 1.0, 0.0),
        Color::hex(0xFFAB91),
        4.0,
        14.0,
        (10.0, 20.0),
    ));
    let _: usize = world.add_point_light(PointLight3D::new(
        Vec3::new(80.0, 2.0, 80.0),
        Color::hex(0xFFFFFF),
        3.0,
        4.0,
    ));
    let mut white_v0: Vertex3D = Vertex3D::new(
        Vec3::new(-2.0, -0.5, -0.4),
        Vec3::new(-0.3, -0.2, -0.9).normalize(),
    );
    let mut white_v1: Vertex3D = Vertex3D::new(
        Vec3::new(2.0, -0.5, -0.4),
        Vec3::new(0.3, -0.2, -0.9).normalize(),
    );
    let mut white_v2: Vertex3D = Vertex3D::new(
        Vec3::new(0.0, 2.5, -0.4),
        Vec3::new(0.0, 0.2, -0.9).normalize(),
    );
    let _: &mut Vertex3D = white_v0.set_color0([255, 255, 255, 255]);
    let _: &mut Vertex3D = white_v1.set_color0([255, 255, 255, 255]);
    let _: &mut Vertex3D = white_v2.set_color0([255, 255, 255, 255]);
    let mut open_mesh: Mesh3D = Mesh3D::from_parts(
        "smooth_white_open".to_string(),
        vec![white_v0, white_v1, white_v2],
        vec![[0, 1, 2]],
        smooth_mat,
    );
    let _: &mut Mesh3D = open_mesh.set_is_closed(false);
    let open_id: usize = world.register_mesh(MeshLodChain::single_level(open_mesh));
    let _: usize = world.spawn_object(
        "smooth_white_open_obj",
        open_id,
        Transform3D::new(Vec3::new(0.0, 0.2, 0.6), 0.0, Vec3::splat(1.0)),
        smooth_mat,
        false,
    );
    world.ensure_bvh();
    let _: &mut RenderQualityConfig = cfg.set_ray_tracing(RayTracingMode::Off);
    let img_vsm: ImageBuffer = renderer.render_world(&mut world, 160, 120, &cfg);
    assert_eq!(img_vsm.get_width(), 160);
    let _: &mut RenderQualityConfig = cfg.set_ray_tracing(RayTracingMode::FullPathTracedGi);
    let img_gi: ImageBuffer = renderer.render_world(&mut world, 160, 120, &cfg);
    assert_eq!(img_gi.get_width(), 160);
    let mut city_world: World3D = World3D::create_open_world_city();
    city_world.ensure_bvh();
    let city_cam: &mut Camera3D = city_world.get_mut_camera();
    let _: &mut Camera3D = city_cam.set_position(Vec3::new(62.0, 14.0, 118.0));
    city_cam.look_at(Vec3::new(64.0, 0.0, 195.0));
    let mut city_cfg: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let _: &mut RenderQualityConfig = city_cfg
        .set_resolution_scale(1.0)
        .set_ray_tracing(RayTracingMode::FullPathTracedGi);
    let city_img: ImageBuffer = renderer.render_world(&mut city_world, 240, 120, &city_cfg);
    assert_eq!(city_img.get_width(), 240);
    assert!(renderer.get_last_stats().get_triangles_drawn() > 0);
}

#[test]
fn engine3d_parallel_bloom_masks_inactive_rows_without_feedback_overflow() {
    let bw: usize = 400;
    let bh: usize = 240;
    let len: usize = bw * bh;
    let mut buf_a: Vec<[f32; 4]> = vec![[100.0, 100.0, 100.0, 0.0]; len];
    let mut buf_b: Vec<[f32; 4]> = vec![[0.0; 4]; len];
    let mut active: Vec<u8> = vec![0; len];
    let mut bits: [u64; 9] = [0; 9];
    bits[0] = 1_u64 << 10;
    for _ in 0..8 {
        for x in 0..bw {
            buf_a[10 * bw + x] = [2.0, 2.0, 2.0, 0.0];
        }
        let has_bloom: bool =
            Renderer3D::blur_bloom_and_mask(bw, bh, &mut buf_a, &mut buf_b, &mut active, &bits);
        assert!(has_bloom);
    }
    assert_eq!(buf_a[200 * bw + 10], [0.0; 4]);
    assert!(buf_a[10 * bw + 100][1].is_finite());
    assert!(buf_a[10 * bw + 100][1] < 20.0);
}
