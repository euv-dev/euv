use super::*;

impl StressMatrixReport {
    /// Returns the optional interleaved A/B partial-layout damage summary if that scenario ran.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Stress-matrix report instance.
    ///
    /// # Returns
    ///
    /// - `Option<&PartialDamageAbSummary>` - Borrowed A/B comparison summary when present.
    #[must_use]
    pub fn partial_damage_ab(&self) -> Option<&PartialDamageAbSummary> {
        let Self {
            partial_damage_ab, ..
        } = self;
        partial_damage_ab.as_ref()
    }
}

/// Initialization helpers for `BenchGame2dScene`.
impl BenchGame2dScene {
    /// Builds a deterministic 40-entity 2D physics arena with tilemap, particles, and double-buffered snapshots.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready 2D game benchmark scene.
    #[must_use]
    pub(crate) fn new_arena() -> Self {
        let mut tilemap: TileMap = TileMap::empty(24, 16, 32.0);
        let floor_a: u16 = tilemap.add_palette_entry(TilePaletteEntry::new(
            Color::hex(0x0B1120),
            Color::rgba(30, 41, 59, 90),
            false,
        ));
        let floor_b: u16 = tilemap.add_palette_entry(TilePaletteEntry::new(
            Color::hex(0x0F172A),
            Color::rgba(30, 41, 59, 90),
            false,
        ));
        let wall_tile: u16 = tilemap.add_palette_entry(TilePaletteEntry::new(
            Color::hex(0x1E293B),
            Color::hex(0x38BDF8),
            true,
        ));
        for ty in 0..tilemap.get_rows() {
            for tx in 0..tilemap.get_columns() {
                let border: bool = tx == 0
                    || ty == 0
                    || tx + 1 == tilemap.get_columns()
                    || ty + 1 == tilemap.get_rows();
                let tid: u16 = if border {
                    wall_tile
                } else if (tx + ty) % 2 == 0 {
                    floor_a
                } else {
                    floor_b
                };
                tilemap.set_tile(tx, ty, tid);
            }
        }
        let world_rect: Rect = tilemap.world_bounds();
        let inner_arena: Rect = Rect::new(
            36.0,
            36.0,
            (world_rect.get_width() - 72.0).max(200.0),
            (world_rect.get_height() - 72.0).max(200.0),
        );
        let mut world: GameWorld = GameWorld::with_capacity(128);
        let player_id: EntityId = world.spawn(EntityTag::Player, Point::new(280.0, 220.0));
        if let Some(player) = world.get_entity_mut(player_id) {
            player.set_body(Some(RigidBody2D::dynamic(1.0, 0.4, 1.5)));
            player.set_collider(Some(Collider2D::circle(
                11.0,
                COLLISION_LAYER_PLAYER,
                COLLISION_LAYER_WORLD,
                false,
            )));
            player.set_sprite(Some(Sprite2D::new(
                EntityVisualShape::Triangle,
                Size::new(22.0, 22.0),
                Color::hex(0x38BDF8),
                Color::hex(0xE0F2FE),
                10,
                0.0,
                true,
            )));
        }
        for idx in 0..39usize {
            let col: f32 = (idx % 8) as f32;
            let row: f32 = (idx / 8) as f32;
            let x: f32 = 80.0 + col * 76.0;
            let y: f32 = 70.0 + row * 72.0;
            let eid: EntityId = world.spawn(EntityTag::Enemy, Point::new(x, y));
            if let Some(ent) = world.get_entity_mut(eid) {
                ent.set_velocity(Velocity2D::new(
                    if idx % 2 == 0 { 95.0 } else { -85.0 },
                    if idx % 3 == 0 { 70.0 } else { -65.0 },
                    0.0,
                ));
                ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.85, 0.2)));
                ent.set_collider(Some(Collider2D::circle(
                    9.0,
                    COLLISION_LAYER_ENEMY,
                    COLLISION_LAYER_WORLD | COLLISION_LAYER_ENEMY,
                    false,
                )));
                let shape: EntityVisualShape = match idx % 3 {
                    0 => EntityVisualShape::Circle,
                    1 => EntityVisualShape::Diamond,
                    _ => EntityVisualShape::Rect,
                };
                ent.set_sprite(Some(Sprite2D::new(
                    shape,
                    Size::new(18.0, 18.0),
                    Color::hex(0xF59E0B),
                    Color::hex(0xFEF08A),
                    6,
                    0.0,
                    true,
                )));
            }
        }
        let mut phys_cfg: PhysicsConfig = PhysicsConfig::default();
        phys_cfg.set_arena_bounds(Some(inner_arena));
        let mut camera: Camera2D = Camera2D::at(Point::new(384.0, 256.0), 1.0);
        camera.set_world_bounds(Some(world_rect));
        let init_snap: World2DSnapshot = World2DSnapshot::capture(&world, camera, true, Vec::new());
        Self {
            world,
            physics: PhysicsWorld2D::with_config(phys_cfg),
            particles: ParticleSystem::with_capacity(256),
            tilemap,
            camera,
            snapshots: DoubleBufferedSnapshot::new(init_snap),
            player_id,
            fixed_steps: 0,
            rendered_frames: 0,
        }
    }
}

/// Fixed-step simulation and 240Hz+ interpolated rendering for `BenchGame2dScene`.
impl GameScene for BenchGame2dScene {
    /// Advances deterministic 2D physics, particle emission, camera follow, and double-buffered snapshot commit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 2D benchmark scene.
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Real-time polled input state.
    fn fixed_update(&mut self, dt: f32, _input: &InputState) {
        let next_tick: u64 = self.get_fixed_steps().saturating_add(1);
        self.set_fixed_steps(next_tick);
        let phase: f32 = (next_tick as f32) * 0.08;
        let player_id: EntityId = self.get_player_id();
        if let Some(player) = self.get_mut_world().get_entity_mut(player_id) {
            player.set_velocity(Velocity2D::new(
                phase.cos() * 140.0,
                phase.sin() * 110.0,
                0.0,
            ));
        }
        let Self {
            world,
            physics,
            particles,
            camera,
            snapshots,
            ..
        } = self;
        let _: Vec<CollisionEvent> = physics.step(world, dt);
        if let Some(player) = world.get_entity(player_id) {
            let pos: Point = player.get_transform().get_position();
            camera.follow(pos, 8.0, dt, Size::new(800.0, 520.0));
            if next_tick.is_multiple_of(2) {
                let emitter: ParticleEmitterConfig = ParticleEmitterConfig::default();
                particles.emit_burst(pos, 3, emitter);
            }
        }
        let _: usize = particles.update(dt);
        let snap: World2DSnapshot = World2DSnapshot::capture(world, *camera, false, Vec::new());
        snapshots.commit(snap);
    }

    /// Renders the interpolated 2D arena, tilemap, particles, and HUD at 240Hz+ without redundant allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 2D benchmark scene.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Immediate-mode game draw context.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let next_frame: u64 = self.get_rendered_frames().saturating_add(1);
        self.set_rendered_frames(next_frame);
        ctx.clear(Color::hex(0x020617));
        let interp: World2DSnapshot = self.get_snapshots().sample(alpha);
        let cam: Camera2D = interp.get_camera();
        ctx.render_tilemap(self.get_tilemap(), &cam);
        let drawn_entities: usize = ctx.render_snapshot_world(self.get_world(), &interp);
        let drawn_particles: usize = ctx.render_particles(self.get_particles(), &cam);
        ctx.fill_rounded_rect(
            Rect::new(10.0, 10.0, 320.0, 26.0),
            Color::rgba(15, 23, 42, 210),
            6.0,
        );
        ctx.draw_text(
            Point::new(18.0, 16.0),
            format!(
                "{STRESS_GAME2D_HUD_PREFIX} | Ent {drawn_entities} | Part {drawn_particles} | F{next_frame}"
            ),
            12.0,
            Color::hex(0xE2E8F0),
        );
    }
}

/// Initialization helpers for `BenchGame3dGpuScene`.
impl BenchGame3dGpuScene {
    /// Builds an open-world 3D city bound to a valid same-device `GpuCompositeTarget` for zero-readback compositing benchmarks.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready 3D GPU composite benchmark scene.
    #[must_use]
    pub(crate) fn new_gpu_city() -> Self {
        let mut world: World3D = World3D::create_open_world_city();
        world.ensure_bvh();
        let init_snap: World3DSnapshot =
            World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
        let mut gpu_target: GpuCompositeTarget = GpuCompositeTarget::default();
        let tex: GpuTextureHandle =
            GpuTextureHandle::new(77, 7, 1, (800, 450), GpuTextureFormat::Rgba8Unorm, 1, true);
        gpu_target.attach_handle(tex, Rect::new(0.0, 0.0, 800.0, 450.0));
        Self {
            world,
            actions: ActionMap::default(),
            snapshots: DoubleBufferedSnapshot::new(init_snap),
            gpu_target,
            frame_fence: 0,
            fixed_steps: 0,
            rendered_frames: 0,
        }
    }
}

/// Fixed-step 3D world simulation and zero-readback GPU direct-composite rendering for `BenchGame3dGpuScene`.
impl GameScene for BenchGame3dGpuScene {
    /// Steps vehicle dynamics, incremental dynamic BVH refit, and snapshot commit at fixed 60Hz cadence.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D GPU benchmark scene.
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Real-time polled input state.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let next_tick: u64 = self.get_fixed_steps().saturating_add(1);
        self.set_fixed_steps(next_tick);
        let actions: ActionMap = self.get_actions().clone();
        self.get_mut_world().step_simulation(dt, input, &actions);
        self.get_mut_world().ensure_bvh();
        let snap: World3DSnapshot =
            World3DSnapshot::capture(self.get_world(), next_tick, false, Vec::new(), Vec::new());
        self.get_mut_snapshots().commit(snap);
        self.get_mut_gpu_target().mark_world_dirty();
    }

    /// Emits a zero-readback `GpuCompositeTarget` texture bind and lightweight HUD overlay at 240Hz+.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D GPU benchmark scene.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Immediate-mode game draw context.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let next_frame: u64 = self.get_rendered_frames().saturating_add(1);
        self.set_rendered_frames(next_frame);
        let next_fence: u64 = self.get_frame_fence().saturating_add(1);
        self.set_frame_fence(next_fence);
        let size: Size = ctx.viewport_size();
        let dst: Rect = Rect::new(0.0, 0.0, size.get_width(), size.get_height());
        let handle: GpuTextureHandle = self.get_gpu_target().get_handle();
        let _: bool = ctx.composite_gpu_texture(dst, handle);
        if !self.get_gpu_target().needs_world_render() {
            self.get_mut_gpu_target().mark_hud_dirty();
        }
        let _: Option<GpuCompositeDescriptor> = self
            .get_mut_gpu_target()
            .record_composite_present(next_fence);
        ctx.fill_rounded_rect(
            Rect::new(10.0, 10.0, 340.0, 26.0),
            Color::rgba(15, 23, 42, 210),
            6.0,
        );
        ctx.draw_text(
            Point::new(18.0, 16.0),
            format!("{STRESS_GAME3D_HUD_PREFIX} | GPU Direct | a={alpha:.2} | F{next_frame}"),
            12.0,
            Color::hex(0xE2E8F0),
        );
    }
}
