use super::*;

/// Default zero-gravity top-down 2D physics configuration.
impl Default for PhysicsConfig {
    /// Creates a default zero-gravity `PhysicsConfig` with `64px` spatial-hash cells.
    ///
    /// # Returns
    ///
    /// - `Self` - Default physics configuration.
    fn default() -> Self {
        Self {
            gravity: Point::new(0.0, 0.0),
            cell_size: DEFAULT_SPATIAL_CELL_SIZE,
            position_correction: 0.8,
            arena_bounds: None,
        }
    }
}

/// Default empty 2D physics world.
impl Default for PhysicsWorld2D {
    /// Creates a `PhysicsWorld2D` using `PhysicsConfig::default()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready physics world.
    fn default() -> Self {
        Self::with_config(PhysicsConfig::default())
    }
}

/// Fluent query builder for `RaycastQuery2D`.
impl RaycastQuery2D {
    /// Creates a 2D raycast query from `origin` along `direction` with default `1000.0` distance and all layers enabled.
    ///
    /// # Arguments
    ///
    /// - `Point` - Ray origin.
    /// - `Point` - Ray direction vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready raycast query.
    #[must_use]
    pub const fn new(origin: Point, direction: Point) -> Self {
        Self {
            origin,
            direction,
            max_distance: 1000.0,
            layer_mask: u32::MAX,
        }
    }

    /// Sets maximum travel distance for the raycast.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source query.
    /// - `f32` - Maximum distance in world units.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated query.
    #[must_use]
    pub fn with_max_distance(mut self, max_distance: f32) -> Self {
        self.set_max_distance(max_distance.max(0.0));
        self
    }
}

/// Broad-phase flat spatial grid, narrow-phase contact resolution, and raycasting for `PhysicsWorld2D`.
impl PhysicsWorld2D {
    /// Creates a `PhysicsWorld2D` configured with `config`.
    ///
    /// # Arguments
    ///
    /// - `PhysicsConfig` - Physics simulation parameters.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured 2D physics solver.
    #[must_use]
    pub fn with_config(config: PhysicsConfig) -> Self {
        Self {
            config,
            body_bounds: Vec::with_capacity(64),
            dense_cells: Vec::with_capacity(512),
            cell_items: Vec::with_capacity(256),
            active_cells: Vec::with_capacity(128),
            sparse_table: Vec::new(),
            sparse_nodes: Vec::new(),
            sparse_active: Vec::new(),
            sparse_bucket_scratch: Vec::new(),
            events_scratch: Vec::with_capacity(64),
            touched_dense_cells: Vec::with_capacity(256),
            touched_sparse_slots: Vec::new(),
            grid_min_cx: 0,
            grid_min_cy: 0,
            grid_w: 0,
            grid_h: 0,
            grid_cell_size: DEFAULT_SPATIAL_CELL_SIZE,
            grid_dense_valid: false,
            last_stats: PhysicsStepStats::default(),
        }
    }

    /// Returns a read-only slice of collision events recorded during the most recent `step` or `step_in_place`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Physics world reference.
    ///
    /// # Returns
    ///
    /// - `&[CollisionEvent]` - Persistent contact events slice.
    #[must_use]
    pub fn last_events(&self) -> &[CollisionEvent] {
        let Self { events_scratch, .. } = self;
        events_scratch.as_slice()
    }

    /// Packs `(cx, cy)` integer coordinates into a unique 64-bit hash key reserving `u64::MAX` for empty slots.
    ///
    /// # Arguments
    ///
    /// - `i32` - Grid cell X coordinate.
    /// - `i32` - Grid cell Y coordinate.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique cell key in `0..u64::MAX`.
    #[inline(always)]
    #[must_use]
    fn pack_cell_key(cx: i32, cy: i32) -> u64 {
        let raw: u64 = ((cx as u32 as u64) << 32) | (cy as u32 as u64);
        if raw == u64::MAX { u64::MAX - 1 } else { raw }
    }

    /// Evaluates narrow-phase contact directly from L1-hot `BodyGridBounds` and applies Baumgarte separation and impulse response only when contact occurs.
    ///
    /// # Arguments
    ///
    /// - `&mut [EntityRecord]` - Mutable ECS entity slice.
    /// - `BodyGridBounds` - First cached body bounds and collider descriptor.
    /// - `BodyGridBounds` - Second cached body bounds and collider descriptor.
    /// - `f32` - Baumgarte positional correction factor.
    /// - `&mut Vec<CollisionEvent>` - Output contact event buffer.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32, f32, f32)>` - Positional shifts `(dx_a, dy_a, dx_b, dy_b)` applied to a solid contact pair.
    #[inline]
    fn resolve_pair(
        entities: &mut [EntityRecord],
        ba: BodyGridBounds,
        bb: BodyGridBounds,
        pos_corr: f32,
        events: &mut Vec<CollisionEvent>,
    ) -> Option<(f32, f32, f32, f32)> {
        let pos_a: Point = Point::new(ba.pos_x, ba.pos_y);
        let pos_b: Point = Point::new(bb.pos_x, bb.pos_y);
        let (normal, penetration): (Point, f32) =
            Self::narrow_phase(pos_a, ba.shape, pos_b, bb.shape)?;
        let ia: usize = ba.entity_idx as usize;
        let ib: usize = bb.entity_idx as usize;
        let id_a: EntityId = entities[ia].get_id();
        let id_b: EntityId = entities[ib].get_id();
        let is_trigger: bool = ba.is_trigger || bb.is_trigger;
        events.push(CollisionEvent::new(
            id_a,
            id_b,
            normal,
            penetration,
            is_trigger,
        ));
        if is_trigger {
            return None;
        }
        let inv_a: f32 = ba.inv_mass;
        let inv_b: f32 = bb.inv_mass;
        let inv_sum: f32 = inv_a + inv_b;
        let invalid_inv: bool = !inv_sum.is_finite() || inv_sum <= 0.0;
        if invalid_inv || !penetration.is_finite() {
            return None;
        }
        let vel_a: Velocity2D = entities[ia].get_velocity();
        let vel_b: Velocity2D = entities[ib].get_velocity();
        let corr_mag: f32 = (penetration / inv_sum) * pos_corr;
        let nx_n: f32 = normal.get_x();
        let ny_n: f32 = normal.get_y();
        let corr_x: f32 = nx_n * corr_mag;
        let corr_y: f32 = ny_n * corr_mag;
        let shift_ax: f32 = -corr_x * inv_a;
        let shift_ay: f32 = -corr_y * inv_a;
        let shift_bx: f32 = corr_x * inv_b;
        let shift_by: f32 = corr_y * inv_b;
        let next_pos_a: Point = Point::new(ba.pos_x + shift_ax, ba.pos_y + shift_ay);
        let next_pos_b: Point = Point::new(bb.pos_x + shift_bx, bb.pos_y + shift_by);
        let rvx: f32 = vel_b.get_vx() - vel_a.get_vx();
        let rvy: f32 = vel_b.get_vy() - vel_a.get_vy();
        let vel_along_normal: f32 = rvx * nx_n + rvy * ny_n;
        let mut next_vel_a: Velocity2D = vel_a;
        let mut next_vel_b: Velocity2D = vel_b;
        if vel_along_normal < 0.0 {
            let event_ref: f32 = safe_clamp_f32(ba.restitution.min(bb.restitution), 0.0, 1.0);
            let inner_index: f32 = -(1.0 + event_ref) * vel_along_normal / inv_sum;
            let imp_x: f32 = inner_index * nx_n;
            let imp_y: f32 = inner_index * ny_n;
            next_vel_a.set_vx(vel_a.get_vx() - imp_x * inv_a);
            next_vel_a.set_vy(vel_a.get_vy() - imp_y * inv_a);
            next_vel_b.set_vx(vel_b.get_vx() + imp_x * inv_b);
            next_vel_b.set_vy(vel_b.get_vy() + imp_y * inv_b);
        }
        entities[ia].get_mut_transform().set_position(next_pos_a);
        entities[ia].set_velocity(next_vel_a);
        entities[ib].get_mut_transform().set_position(next_pos_b);
        entities[ib].set_velocity(next_vel_b);
        Some((shift_ax, shift_ay, shift_bx, shift_by))
    }

    /// Shifts a cached broad-phase world AABB and center position by `(dx, dy)` after positional separation.
    ///
    /// # Arguments
    ///
    /// - `&mut BodyGridBounds` - Cached collider bounds entry to translate.
    /// - `f32` - Horizontal world-space shift.
    /// - `f32` - Vertical world-space shift.
    #[inline(always)]
    fn shift_body_bounds(bounds: &mut BodyGridBounds, dx: f32, dy: f32) {
        bounds.min_x += dx;
        bounds.max_x += dx;
        bounds.min_y += dy;
        bounds.max_y += dy;
        bounds.pos_x += dx;
        bounds.pos_y += dy;
    }

    /// Evaluates narrow-phase resolution for every unique overlapping pair in one spatial-grid bucket.
    ///
    /// # Arguments
    ///
    /// - `&mut [EntityRecord]` - Mutable ECS entity slice.
    /// - `&mut [BodyGridBounds]` - Cached per-collider bounds updated on solid separation.
    /// - `&[u32]` - Bucket of `BodyGridBounds` slot indices sharing cell `(cx, cy)`.
    /// - `(i32, i32)` - Active grid cell coordinate `(cx, cy)` used for pair deduplication.
    /// - `f32` - Baumgarte positional correction factor.
    /// - `&mut Vec<CollisionEvent>` - Output contact event buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of deduplicated broad-phase pairs inspected in this bucket.
    #[inline]
    fn resolve_bucket(
        entities: &mut [EntityRecord],
        body_bounds: &mut [BodyGridBounds],
        bucket: &[u32],
        cell_coord: (i32, i32),
        pos_corr: f32,
        events: &mut Vec<CollisionEvent>,
    ) -> usize {
        let (cx, cy): (i32, i32) = cell_coord;
        let mut broad_count: usize = 0;
        let item_count: usize = bucket.len();
        for item_index in 0..item_count {
            let sa: usize = bucket[item_index] as usize;
            let mut ba: BodyGridBounds = body_bounds[sa];
            for &sb_u32 in &bucket[(item_index + 1)..] {
                let sb: usize = sb_u32 as usize;
                let bb: BodyGridBounds = body_bounds[sb];
                if ba.min_cx.max(bb.min_cx) == cx && ba.min_cy.max(bb.min_cy) == cy {
                    broad_count += 1;
                    if (ba.layer & bb.mask) != 0
                        && (bb.layer & ba.mask) != 0
                        && ba.max_x > bb.min_x
                        && bb.max_x > ba.min_x
                        && ba.max_y > bb.min_y
                        && bb.max_y > ba.min_y
                        && let Some((dx_a, dy_a, dx_b, dy_b)) =
                            Self::resolve_pair(entities, ba, bb, pos_corr, events)
                    {
                        if dx_a != 0.0 || dy_a != 0.0 {
                            Self::shift_body_bounds(&mut ba, dx_a, dy_a);
                            body_bounds[sa] = ba;
                        }
                        if dx_b != 0.0 || dy_b != 0.0 {
                            Self::shift_body_bounds(&mut body_bounds[sb], dx_b, dy_b);
                        }
                    }
                }
            }
        }
        broad_count
    }

    /// Integrates velocities/positions, resolves flat spatial-grid collisions using touched-cell clearing and persistent event storage with zero steady-state allocations, and returns a borrowed event slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable physics world.
    /// - `&mut GameWorld` - Mutable ECS world containing entities and colliders.
    /// - `f32` - Fixed physics timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `&[CollisionEvent]` - Borrowed slice of solid and trigger contacts detected this step.
    pub fn step_in_place(&mut self, world: &mut GameWorld, dt_secs: f32) -> &[CollisionEvent] {
        if !dt_secs.is_finite() || dt_secs <= 0.0 {
            let Self { events_scratch, .. } = self;
            events_scratch.clear();
            return events_scratch.as_slice();
        }
        let dt_secs: f32 = dt_secs.min(0.25);
        let config_spec: PhysicsConfig = self.get_config();
        let raw_gx: f32 = config_spec.get_gravity().get_x();
        let raw_gy: f32 = config_spec.get_gravity().get_y();
        let gx_dt: f32 = if raw_gx.is_finite() {
            raw_gx * dt_secs
        } else {
            0.0
        };
        let gy_dt: f32 = if raw_gy.is_finite() {
            raw_gy * dt_secs
        } else {
            0.0
        };
        let pos_corr: f32 = safe_clamp_f32(config_spec.get_position_correction(), 0.0, 1.0);
        let raw_cell_size: f32 = config_spec.get_cell_size();
        let cell_size: f32 = if raw_cell_size.is_finite() {
            raw_cell_size.max(8.0)
        } else {
            DEFAULT_SPATIAL_CELL_SIZE
        };
        let inv_cell: f32 = 1.0 / cell_size;
        let arena_opt: Option<Rect> = {
            let PhysicsConfig { arena_bounds, .. } = config_spec;
            arena_bounds
        };
        let Self {
            body_bounds,
            dense_cells,
            cell_items,
            active_cells,
            sparse_table,
            sparse_nodes,
            sparse_active,
            sparse_bucket_scratch,
            events_scratch,
            touched_dense_cells,
            touched_sparse_slots,
            grid_min_cx: stored_min_cx,
            grid_min_cy: stored_min_cy,
            grid_w: stored_grid_w,
            grid_h: stored_grid_h,
            grid_cell_size: stored_cell_size,
            grid_dense_valid,
            ..
        } = self;
        body_bounds.clear();
        events_scratch.clear();
        *grid_dense_valid = false;
        let mut integrated: usize = 0;
        let mut grid_min_cx: i32 = i32::MAX;
        let mut grid_max_cx: i32 = i32::MIN;
        let mut grid_min_cy: i32 = i32::MAX;
        let mut grid_max_cy: i32 = i32::MIN;
        let mut total_cell_refs: usize = 0;
        let entities: &mut [EntityRecord] = world.get_mut_entities().as_mut_slice();
        for (idx, ent) in entities.iter_mut().enumerate() {
            if !ent.get_alive() {
                continue;
            }
            let body_opt: Option<RigidBody2D> = ent.body_component();
            if let Some(body) = body_opt {
                match body.get_kind() {
                    BodyKind::Static => {}
                    BodyKind::Kinematic => {
                        let vel: Velocity2D = ent.get_velocity();
                        let pos: Point = ent.get_transform().get_position();
                        let next_pos: Point = Point::new(
                            pos.get_x() + vel.get_vx() * dt_secs,
                            pos.get_y() + vel.get_vy() * dt_secs,
                        );
                        let next_rot: f32 =
                            ent.get_transform().get_rotation_rad() + vel.get_angular() * dt_secs;
                        ent.get_mut_transform().set_position(next_pos);
                        ent.get_mut_transform().set_rotation_rad(next_rot);
                        integrated += 1;
                    }
                    BodyKind::Dynamic => {
                        let mut vel: Velocity2D = ent.get_velocity();
                        let g_scale: f32 = body.get_gravity_scale();
                        let damp: f32 = (1.0 - body.get_linear_drag() * dt_secs).clamp(0.0, 1.0);
                        vel.set_vx((vel.get_vx() + gx_dt * g_scale) * damp);
                        vel.set_vy((vel.get_vy() + gy_dt * g_scale) * damp);
                        let pos: Point = ent.get_transform().get_position();
                        let mut nx: f32 = pos.get_x() + vel.get_vx() * dt_secs;
                        let mut ny: f32 = pos.get_y() + vel.get_vy() * dt_secs;
                        if let Some(arena) = arena_opt {
                            let (half_w, half_h): (f32, f32) = match ent.collider_component() {
                                Some(col) => match col.get_shape() {
                                    ColliderShape::Circle { radius } => (radius, radius),
                                    ColliderShape::AxisAlignedBox { width, height } => {
                                        (width * 0.5, height * 0.5)
                                    }
                                },
                                None => (0.0, 0.0),
                            };
                            let rest: f32 = safe_clamp_f32(body.get_restitution(), 0.0, 1.0);
                            let min_x: f32 = arena.get_x() + half_w;
                            let max_x: f32 = arena.right() - half_w;
                            let min_y: f32 = arena.get_y() + half_h;
                            let max_y: f32 = arena.bottom() - half_h;
                            if min_x > max_x {
                                nx = arena.get_x() + arena.get_width() * 0.5;
                                vel.set_vx(0.0);
                            } else if nx < min_x {
                                nx = min_x;
                                vel.set_vx(vel.get_vx().abs() * rest);
                            } else if nx > max_x {
                                nx = max_x;
                                vel.set_vx(-vel.get_vx().abs() * rest);
                            }
                            if min_y > max_y {
                                ny = arena.get_y() + arena.get_height() * 0.5;
                                vel.set_vy(0.0);
                            } else if ny < min_y {
                                ny = min_y;
                                vel.set_vy(vel.get_vy().abs() * rest);
                            } else if ny > max_y {
                                ny = max_y;
                                vel.set_vy(-vel.get_vy().abs() * rest);
                            }
                        }
                        let next_rot: f32 =
                            ent.get_transform().get_rotation_rad() + vel.get_angular() * dt_secs;
                        ent.set_velocity(vel);
                        ent.get_mut_transform().set_position(Point::new(nx, ny));
                        ent.get_mut_transform().set_rotation_rad(next_rot);
                        integrated += 1;
                    }
                }
            }
            if let Some(col) = ent.collider_component() {
                let ent_pos: Point = ent.get_transform().get_position();
                let bounds_rect: Rect = col.world_bounds(ent_pos);
                let min_x: f32 = bounds_rect.get_x();
                let min_y: f32 = bounds_rect.get_y();
                let max_x: f32 = bounds_rect.right();
                let max_y: f32 = bounds_rect.bottom();
                if !(min_x.is_finite()
                    && min_y.is_finite()
                    && max_x.is_finite()
                    && max_y.is_finite()
                    && max_x > min_x
                    && max_y > min_y)
                {
                    continue;
                }
                let min_cx: i32 = (min_x * inv_cell).floor() as i32;
                let max_cx: i32 = (max_x * inv_cell).floor() as i32;
                let min_cy: i32 = (min_y * inv_cell).floor() as i32;
                let max_cy: i32 = (max_y * inv_cell).floor() as i32;
                let span_x_i64: i64 = (max_cx as i64) - (min_cx as i64) + 1;
                let span_y_i64: i64 = (max_cy as i64) - (min_cy as i64) + 1;
                let bad_span: bool = span_x_i64 <= 0 || span_y_i64 <= 0;
                if bad_span
                    || span_x_i64.saturating_mul(span_y_i64) > SPARSE_GRID_MAX_CELLS_PER_BODY
                {
                    continue;
                }
                grid_min_cx = grid_min_cx.min(min_cx);
                grid_max_cx = grid_max_cx.max(max_cx);
                grid_min_cy = grid_min_cy.min(min_cy);
                grid_max_cy = grid_max_cy.max(max_cy);
                total_cell_refs = total_cell_refs
                    .saturating_add((span_x_i64 as usize).saturating_mul(span_y_i64 as usize));
                let (inv_mass, restitution): (f32, f32) = match body_opt {
                    Some(body) => (body.get_inv_mass(), body.get_restitution()),
                    None => (0.0, 0.5),
                };
                body_bounds.push(BodyGridBounds {
                    entity_idx: idx as u32,
                    min_cx,
                    max_cx,
                    min_cy,
                    max_cy,
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    pos_x: ent_pos.get_x(),
                    pos_y: ent_pos.get_y(),
                    inv_mass,
                    restitution,
                    shape: col.get_shape(),
                    layer: col.get_layer(),
                    mask: col.get_mask(),
                    is_trigger: col.get_is_trigger(),
                });
            }
        }
        let mut broad_count: usize = 0;
        if !body_bounds.is_empty() {
            let span_x_i64: i64 = (grid_max_cx as i64) - (grid_min_cx as i64) + 1;
            let span_y_i64: i64 = (grid_max_cy as i64) - (grid_min_cy as i64) + 1;
            let use_dense: bool = span_x_i64 > 0
                && span_y_i64 > 0
                && span_x_i64 <= FLAT_GRID_MAX_AXIS
                && span_y_i64 <= FLAT_GRID_MAX_AXIS
                && ((span_x_i64 * span_y_i64) as usize) <= FLAT_GRID_MAX_CELLS;
            if use_dense {
                let grid_w: usize = span_x_i64 as usize;
                let grid_h: usize = span_y_i64 as usize;
                let grid_cells: usize = grid_w * grid_h;
                let body_len: usize = body_bounds.len();
                for &cidx in touched_dense_cells.iter() {
                    if let Some(slot) = dense_cells.get_mut(cidx) {
                        *slot = DenseGridCell::default();
                    }
                }
                touched_dense_cells.clear();
                if dense_cells.len() < grid_cells {
                    dense_cells.resize(grid_cells, DenseGridCell::default());
                }
                if touched_dense_cells.capacity() < grid_cells {
                    touched_dense_cells.reserve(grid_cells);
                }
                if active_cells.capacity() < grid_cells {
                    active_cells.reserve(grid_cells);
                }
                if events_scratch.capacity() < body_len {
                    events_scratch.reserve(body_len);
                }
                for blue_val in body_bounds.iter() {
                    let rx0: usize = (blue_val.min_cx - grid_min_cx) as usize;
                    let rx1: usize = (blue_val.max_cx - grid_min_cx) as usize;
                    let ry0: usize = (blue_val.min_cy - grid_min_cy) as usize;
                    let ry1: usize = (blue_val.max_cy - grid_min_cy) as usize;
                    if rx0 == rx1 && ry0 == ry1 {
                        let cidx: usize = ry0 * grid_w + rx0;
                        let prev: u32 = dense_cells[cidx].start;
                        if prev == 0 {
                            touched_dense_cells.push(cidx);
                        }
                        dense_cells[cidx].start = prev + 1;
                    } else {
                        for ry in ry0..=ry1 {
                            let row_off: usize = ry * grid_w;
                            for rx in rx0..=rx1 {
                                let cidx: usize = row_off + rx;
                                let prev: u32 = dense_cells[cidx].start;
                                if prev == 0 {
                                    touched_dense_cells.push(cidx);
                                }
                                dense_cells[cidx].start = prev + 1;
                            }
                        }
                    }
                }
                active_cells.clear();
                let mut running: u32 = 0;
                for &cidx in touched_dense_cells.iter() {
                    let cnt: u32 = dense_cells[cidx].start;
                    dense_cells[cidx] = DenseGridCell {
                        start: running,
                        end: running,
                    };
                    running += cnt;
                    if cnt >= 2 {
                        active_cells.push(cidx as u32);
                    }
                }
                let items_needed: usize = (running as usize).max(body_len.saturating_mul(4));
                if cell_items.len() < items_needed {
                    cell_items.resize(items_needed, 0);
                }
                for (slot_idx, byte_val) in body_bounds.iter().enumerate() {
                    let slot_u32: u32 = slot_idx as u32;
                    let rx0: usize = (byte_val.min_cx - grid_min_cx) as usize;
                    let rx1: usize = (byte_val.max_cx - grid_min_cx) as usize;
                    let ry0: usize = (byte_val.min_cy - grid_min_cy) as usize;
                    let ry1: usize = (byte_val.max_cy - grid_min_cy) as usize;
                    if rx0 == rx1 && ry0 == ry1 {
                        let cidx: usize = ry0 * grid_w + rx0;
                        let cell: &mut DenseGridCell = &mut dense_cells[cidx];
                        let dst: usize = cell.end as usize;
                        cell_items[dst] = slot_u32;
                        cell.end = (dst + 1) as u32;
                    } else {
                        for ry in ry0..=ry1 {
                            let row_off: usize = ry * grid_w;
                            for rx in rx0..=rx1 {
                                let cidx: usize = row_off + rx;
                                let cell: &mut DenseGridCell = &mut dense_cells[cidx];
                                let dst: usize = cell.end as usize;
                                cell_items[dst] = slot_u32;
                                cell.end = (dst + 1) as u32;
                            }
                        }
                    }
                }
                *stored_min_cx = grid_min_cx;
                *stored_min_cy = grid_min_cy;
                *stored_grid_w = grid_w;
                *stored_grid_h = grid_h;
                *stored_cell_size = cell_size;
                *grid_dense_valid = true;
                if body_len >= 2 {
                    for &cidx_u32 in active_cells.iter() {
                        let cidx: usize = cidx_u32 as usize;
                        let cell: DenseGridCell = dense_cells[cidx];
                        let ry: usize = cidx / grid_w;
                        let rx: usize = cidx - ry * grid_w;
                        let bucket: &[u32] =
                            &cell_items[(cell.start as usize)..(cell.end as usize)];
                        broad_count += Self::resolve_bucket(
                            entities,
                            body_bounds.as_mut_slice(),
                            bucket,
                            (grid_min_cx + (rx as i32), grid_min_cy + (ry as i32)),
                            pos_corr,
                            events_scratch,
                        );
                    }
                }
            } else if body_bounds.len() >= 2 {
                let needed_cap: usize = total_cell_refs
                    .saturating_mul(2)
                    .max(64)
                    .checked_next_power_of_two()
                    .unwrap_or(64)
                    .max(64);
                let empty_cell: SparseGridCell = SparseGridCell {
                    key: u64::MAX,
                    cx: 0,
                    cy: 0,
                    head: u32::MAX,
                    count: 0,
                };
                if sparse_table.len() < needed_cap {
                    sparse_table.resize(needed_cap, empty_cell);
                }
                for &slot_idx in touched_sparse_slots.iter() {
                    if let Some(slot) = sparse_table.get_mut(slot_idx) {
                        *slot = empty_cell;
                    }
                }
                touched_sparse_slots.clear();
                let cap: usize = sparse_table.len();
                let mask: usize = cap - 1;
                sparse_nodes.clear();
                sparse_active.clear();
                for (slot_idx, bounds_val) in body_bounds.iter().enumerate() {
                    let slot_u32: u32 = slot_idx as u32;
                    for cy in bounds_val.min_cy..=bounds_val.max_cy {
                        for cx in bounds_val.min_cx..=bounds_val.max_cx {
                            let key: u64 = Self::pack_cell_key(cx, cy);
                            let mut height_val: usize =
                                (key.wrapping_mul(SPARSE_GRID_HASH_MULT) >> 32) as usize & mask;
                            loop {
                                let cell: &mut SparseGridCell = &mut sparse_table[height_val];
                                if cell.key == u64::MAX {
                                    cell.key = key;
                                    cell.cx = cx;
                                    cell.cy = cy;
                                    let node_idx: u32 = sparse_nodes.len() as u32;
                                    sparse_nodes.push(SparseGridNode {
                                        body_slot: slot_u32,
                                        next: u32::MAX,
                                    });
                                    cell.head = node_idx;
                                    cell.count = 1;
                                    touched_sparse_slots.push(height_val);
                                    break;
                                } else if cell.key == key {
                                    let prev_head: u32 = cell.head;
                                    let node_idx: u32 = sparse_nodes.len() as u32;
                                    sparse_nodes.push(SparseGridNode {
                                        body_slot: slot_u32,
                                        next: prev_head,
                                    });
                                    cell.head = node_idx;
                                    cell.count += 1;
                                    if cell.count == 2 {
                                        sparse_active.push(height_val);
                                    }
                                    break;
                                }
                                height_val = (height_val + 1) & mask;
                            }
                        }
                    }
                }
                for &table_idx in sparse_active.iter() {
                    let cell: SparseGridCell = sparse_table[table_idx];
                    sparse_bucket_scratch.clear();
                    let mut cur: u32 = cell.head;
                    while cur != u32::MAX {
                        let node: SparseGridNode = sparse_nodes[cur as usize];
                        sparse_bucket_scratch.push(node.body_slot);
                        cur = node.next;
                    }
                    sparse_bucket_scratch.reverse();
                    broad_count += Self::resolve_bucket(
                        entities,
                        body_bounds.as_mut_slice(),
                        sparse_bucket_scratch.as_slice(),
                        (cell.cx, cell.cy),
                        pos_corr,
                        events_scratch,
                    );
                }
            }
        }
        world.sync_soa_kinematics_from_entities();
        let event_count: usize = events_scratch.len();
        self.set_last_stats(PhysicsStepStats::new(integrated, broad_count, event_count));
        self.last_events()
    }

    /// Integrates velocities/positions, resolves flat spatial-grid collisions and arena bounds, and returns contact events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable physics world.
    /// - `&mut GameWorld` - Mutable ECS world containing entities and colliders.
    /// - `f32` - Fixed physics timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `Vec<CollisionEvent>` - All solid and trigger contacts detected this step.
    pub fn step(&mut self, world: &mut GameWorld, dt_secs: f32) -> Vec<CollisionEvent> {
        let slice: &[CollisionEvent] = self.step_in_place(world, dt_secs);
        if slice.is_empty() {
            Vec::new()
        } else {
            slice.to_vec()
        }
    }

    /// Casts a 2D ray using Amanatides-Woo spatial-grid DDA over the persistent broad-phase grid built by `step` / `step_in_place`.
    ///
    /// Falls back automatically to `PhysicsWorld2D::raycast` if the dense grid has not yet been populated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Physics world holding the populated spatial grid.
    /// - `&GameWorld` - Game world to query.
    /// - `Point` - Ray origin in world units.
    /// - `Point` - Ray direction vector (normalized automatically).
    /// - `f32` - Maximum ray distance.
    /// - `u32` - Layer bitmask filter.
    ///
    /// # Returns
    ///
    /// - `Option<RaycastHit>` - Closest ray intersection hit, if any.
    #[must_use]
    pub fn raycast_grid(
        &self,
        world: &GameWorld,
        origin: Point,
        direction: Point,
        max_distance: f32,
        layer_mask: u32,
    ) -> Option<RaycastHit> {
        let Self {
            body_bounds,
            dense_cells,
            cell_items,
            grid_min_cx,
            grid_min_cy,
            grid_w,
            grid_h,
            grid_cell_size,
            grid_dense_valid,
            ..
        } = self;
        if !*grid_dense_valid || *grid_w == 0 || *grid_h == 0 || body_bounds.is_empty() {
            return Self::raycast(world, origin, direction, max_distance, layer_mask);
        }
        if !(origin.get_x().is_finite()
            && origin.get_y().is_finite()
            && direction.get_x().is_finite()
            && direction.get_y().is_finite()
            && max_distance.is_finite()
            && max_distance > 0.0)
        {
            return None;
        }
        let len: f32 =
            (direction.get_x() * direction.get_x() + direction.get_y() * direction.get_y()).sqrt();
        if !len.is_finite() || len <= 1e-6 {
            return None;
        }
        let dx: f32 = direction.get_x() / len;
        let dy: f32 = direction.get_y() / len;
        let cs: f32 = (*grid_cell_size).max(8.0);
        let inv_cs: f32 = 1.0 / cs;
        let g_min_x: f32 = (*grid_min_cx as f32) * cs;
        let g_min_y: f32 = (*grid_min_cy as f32) * cs;
        let g_max_x: f32 = g_min_x + (*grid_w as f32) * cs;
        let g_max_y: f32 = g_min_y + (*grid_h as f32) * cs;
        let mut t_enter: f32 = 0.0;
        let mut t_exit: f32 = max_distance;
        if dx.abs() < 1e-7 {
            if origin.get_x() < g_min_x || origin.get_x() > g_max_x {
                return None;
            }
        } else {
            let inv_dx: f32 = 1.0 / dx;
            let tx0: f32 = (g_min_x - origin.get_x()) * inv_dx;
            let tx1: f32 = (g_max_x - origin.get_x()) * inv_dx;
            t_enter = t_enter.max(tx0.min(tx1));
            t_exit = t_exit.min(tx0.max(tx1));
        }
        if dy.abs() < 1e-7 {
            if origin.get_y() < g_min_y || origin.get_y() > g_max_y {
                return None;
            }
        } else {
            let inv_dy: f32 = 1.0 / dy;
            let ty0: f32 = (g_min_y - origin.get_y()) * inv_dy;
            let ty1: f32 = (g_max_y - origin.get_y()) * inv_dy;
            t_enter = t_enter.max(ty0.min(ty1));
            t_exit = t_exit.min(ty0.max(ty1));
        }
        if t_enter > t_exit {
            return None;
        }
        let start_x: f32 = origin.get_x() + dx * t_enter;
        let start_y: f32 = origin.get_y() + dy * t_enter;
        let max_rx: i32 = (*grid_w as i32) - 1;
        let max_ry: i32 = (*grid_h as i32) - 1;
        let mut rx: i32 = (((start_x - g_min_x) * inv_cs).floor() as i32).clamp(0, max_rx);
        let mut ry: i32 = (((start_y - g_min_y) * inv_cs).floor() as i32).clamp(0, max_ry);
        let (step_x, t_delta_x, mut t_max_x): (i32, f32, f32) = if dx > 1e-7 {
            let next_x: f32 = g_min_x + ((rx + 1) as f32) * cs;
            (1, cs / dx, (next_x - origin.get_x()) / dx)
        } else if dx < -1e-7 {
            let next_x: f32 = g_min_x + (rx as f32) * cs;
            (-1, -cs / dx, (next_x - origin.get_x()) / dx)
        } else {
            (0, f32::INFINITY, f32::INFINITY)
        };
        let (step_y, t_delta_y, mut t_max_y): (i32, f32, f32) = if dy > 1e-7 {
            let next_y: f32 = g_min_y + ((ry + 1) as f32) * cs;
            (1, cs / dy, (next_y - origin.get_y()) / dy)
        } else if dy < -1e-7 {
            let next_y: f32 = g_min_y + (ry as f32) * cs;
            (-1, -cs / dy, (next_y - origin.get_y()) / dy)
        } else {
            (0, f32::INFINITY, f32::INFINITY)
        };
        let entities: &[EntityRecord] = world.get_entities().as_slice();
        let mut closest: Option<RaycastHit> = None;
        let mut best_t: f32 = max_distance;
        let mut cell_t: f32 = t_enter;
        let gw_usize: usize = *grid_w;
        while rx >= 0 && rx <= max_rx && ry >= 0 && ry <= max_ry && cell_t <= best_t.min(t_exit) {
            let cidx: usize = (ry as usize) * gw_usize + (rx as usize);
            let cell: DenseGridCell = dense_cells[cidx];
            for &body_slot in &cell_items[(cell.start as usize)..(cell.end as usize)] {
                let blue_val: BodyGridBounds = body_bounds[body_slot as usize];
                if (blue_val.layer & layer_mask) == 0 {
                    continue;
                }
                let Some(ent) = entities.get(blue_val.entity_idx as usize) else {
                    continue;
                };
                if !ent.get_alive() {
                    continue;
                }
                let Some(col) = ent.collider_component() else {
                    continue;
                };
                Self::update_closest_ray_hit(
                    origin,
                    (dx, dy),
                    ent,
                    col.get_shape(),
                    &mut best_t,
                    &mut closest,
                );
            }
            if t_max_x < t_max_y {
                cell_t = t_max_x;
                t_max_x += t_delta_x;
                rx += step_x;
            } else {
                cell_t = t_max_y;
                t_max_y += t_delta_y;
                ry += step_y;
            }
        }
        closest
    }

    /// Casts a 2D ray from `origin` along normalized `direction` up to `max_distance` against colliders matching `layer_mask`.
    ///
    /// # Arguments
    ///
    /// - `&GameWorld` - Game world to query.
    /// - `Point` - Ray origin in world units.
    /// - `Point` - Ray direction vector (normalized automatically).
    /// - `f32` - Maximum ray distance.
    /// - `u32` - Layer bitmask filter.
    ///
    /// # Returns
    ///
    /// - `Option<RaycastHit>` - Closest ray intersection hit, if any.
    #[must_use]
    pub fn raycast(
        world: &GameWorld,
        origin: Point,
        direction: Point,
        max_distance: f32,
        layer_mask: u32,
    ) -> Option<RaycastHit> {
        if !(origin.get_x().is_finite()
            && origin.get_y().is_finite()
            && direction.get_x().is_finite()
            && direction.get_y().is_finite()
            && max_distance.is_finite()
            && max_distance > 0.0)
        {
            return None;
        }
        let len: f32 =
            (direction.get_x() * direction.get_x() + direction.get_y() * direction.get_y()).sqrt();
        if !len.is_finite() || len <= 1e-6 {
            return None;
        }
        let dx: f32 = direction.get_x() / len;
        let dy: f32 = direction.get_y() / len;
        let mut closest: Option<RaycastHit> = None;
        let mut best_t: f32 = max_distance;
        for ent in world.get_entities().iter() {
            if !ent.get_alive() {
                continue;
            }
            let Some(col) = ent.collider_component() else {
                continue;
            };
            if (col.get_layer() & layer_mask) == 0 {
                continue;
            }
            Self::update_closest_ray_hit(
                origin,
                (dx, dy),
                ent,
                col.get_shape(),
                &mut best_t,
                &mut closest,
            );
        }
        closest
    }

    /// Tests a single entity collider against `(origin, dir)` and updates `(best_t, closest)` on a nearer hit.
    ///
    /// # Arguments
    ///
    /// - `Point` - Ray origin in world units.
    /// - `(f32, f32)` - Normalized ray direction vector.
    /// - `&EntityRecord` - Candidate live entity record.
    /// - `ColliderShape` - Collider geometry attached to `ent`.
    /// - `&mut f32` - Closest hit distance so far.
    /// - `&mut Option<RaycastHit>` - Closest hit record updated on improvement.
    #[inline]
    fn update_closest_ray_hit(
        origin: Point,
        dir: (f32, f32),
        ent: &EntityRecord,
        shape: ColliderShape,
        best_t: &mut f32,
        closest: &mut Option<RaycastHit>,
    ) {
        let pos: Point = ent.get_transform().get_position();
        let hit_opt: Option<(f32, Point)> = match shape {
            ColliderShape::Circle { radius } => {
                Self::ray_vs_circle(origin, dir, pos, radius, *best_t)
            }
            ColliderShape::AxisAlignedBox { width, height } => Self::ray_vs_box(
                origin,
                dir,
                Rect::new(
                    pos.get_x() - width * 0.5,
                    pos.get_y() - height * 0.5,
                    width,
                    height,
                ),
                *best_t,
            ),
        };
        if let Some((blend_factor, normal)) = hit_opt
            && blend_factor < *best_t
        {
            *best_t = blend_factor;
            let hit_pt: Point = Point::new(
                origin.get_x() + dir.0 * blend_factor,
                origin.get_y() + dir.1 * blend_factor,
            );
            *closest = Some(RaycastHit::new(ent.get_id(), hit_pt, normal, blend_factor));
        }
    }

    /// Casts a 2D ray defined by a fluent `RaycastQuery2D` against `world`.
    ///
    /// # Arguments
    ///
    /// - `&GameWorld` - Game world to query.
    /// - `&RaycastQuery2D` - Raycast query descriptor.
    ///
    /// # Returns
    ///
    /// - `Option<RaycastHit>` - Closest ray intersection hit, if any.
    #[must_use]
    pub fn raycast_query(world: &GameWorld, query: &RaycastQuery2D) -> Option<RaycastHit> {
        Self::raycast(
            world,
            query.get_origin(),
            query.get_direction(),
            query.get_max_distance(),
            query.get_layer_mask(),
        )
    }

    /// Evaluates narrow-phase overlap between two shapes returning `(normal_a_to_b, penetration)`.
    ///
    /// # Arguments
    ///
    /// - `Point` - Center of shape A.
    /// - `ColliderShape` - Geometry of shape A.
    /// - `Point` - Center of shape B.
    /// - `ColliderShape` - Geometry of shape B.
    ///
    /// # Returns
    ///
    /// - `Option<(Point, f32)>` - Contact normal and positive penetration depth if overlapping.
    fn narrow_phase(
        pos_a: Point,
        shape_a: ColliderShape,
        pos_b: Point,
        shape_b: ColliderShape,
    ) -> Option<(Point, f32)> {
        match (shape_a, shape_b) {
            (ColliderShape::Circle { radius: ra }, ColliderShape::Circle { radius: rb }) => {
                let dx: f32 = pos_b.get_x() - pos_a.get_x();
                let dy: f32 = pos_b.get_y() - pos_a.get_y();
                let r_sum: f32 = ra + rb;
                let dist_sq: f32 = dx * dx + dy * dy;
                if dist_sq >= r_sum * r_sum {
                    return None;
                }
                let dist: f32 = dist_sq.sqrt();
                if dist <= 1e-5 {
                    Some((Point::new(1.0, 0.0), r_sum))
                } else {
                    let inv_dist: f32 = 1.0 / dist;
                    Some((Point::new(dx * inv_dist, dy * inv_dist), r_sum - dist))
                }
            }
            (
                ColliderShape::AxisAlignedBox {
                    width: wa,
                    height: ha,
                },
                ColliderShape::AxisAlignedBox {
                    width: wb,
                    height: hb,
                },
            ) => {
                let dx: f32 = pos_b.get_x() - pos_a.get_x();
                let dy: f32 = pos_b.get_y() - pos_a.get_y();
                let ox: f32 = (wa + wb) * 0.5 - dx.abs();
                if ox <= 0.0 {
                    return None;
                }
                let oy: f32 = (ha + hb) * 0.5 - dy.abs();
                if oy <= 0.0 {
                    return None;
                }
                if ox < oy {
                    let nx: f32 = if dx < 0.0 { -1.0 } else { 1.0 };
                    Some((Point::new(nx, 0.0), ox))
                } else {
                    let ny: f32 = if dy < 0.0 { -1.0 } else { 1.0 };
                    Some((Point::new(0.0, ny), oy))
                }
            }
            (ColliderShape::Circle { radius }, ColliderShape::AxisAlignedBox { width, height }) => {
                Self::circle_vs_box(pos_a, radius, pos_b, width, height)
            }
            (ColliderShape::AxisAlignedBox { width, height }, ColliderShape::Circle { radius }) => {
                Self::circle_vs_box(pos_b, radius, pos_a, width, height).map(
                    |(point_coords, pen): (Point, f32)| {
                        (
                            Point::new(-point_coords.get_x(), -point_coords.get_y()),
                            pen,
                        )
                    },
                )
            }
        }
    }

    /// Narrow-phase Circle-vs-axis-aligned bounding box overlap test returning normal pointing from circle to box.
    ///
    /// # Arguments
    ///
    /// - `Point` - Circle center.
    /// - `f32` - Circle radius.
    /// - `Point` - axis-aligned bounding box center.
    /// - `f32` - axis-aligned bounding box full width.
    /// - `f32` - axis-aligned bounding box full height.
    ///
    /// # Returns
    ///
    /// - `Option<(Point, f32)>` - Contact normal and penetration depth.
    fn circle_vs_box(
        c_pos: Point,
        radius: f32,
        b_pos: Point,
        border_width: f32,
        bh: f32,
    ) -> Option<(Point, f32)> {
        if !(radius.is_finite()
            && border_width.is_finite()
            && bh.is_finite()
            && radius > 0.0
            && border_width > 0.0
            && bh > 0.0)
        {
            return None;
        }
        let half_w: f32 = border_width * 0.5;
        let half_h: f32 = bh * 0.5;
        let rel_x: f32 = c_pos.get_x() - b_pos.get_x();
        let rel_y: f32 = c_pos.get_y() - b_pos.get_y();
        let closest_x: f32 = safe_clamp_f32(rel_x, -half_w, half_w);
        let closest_y: f32 = safe_clamp_f32(rel_y, -half_h, half_h);
        let dx: f32 = rel_x - closest_x;
        let dy: f32 = rel_y - closest_y;
        let dist_sq: f32 = dx * dx + dy * dy;
        if dist_sq >= radius * radius {
            return None;
        }
        let dist: f32 = dist_sq.sqrt();
        if dist <= 1e-5 {
            let ox: f32 = half_w - rel_x.abs();
            let oy: f32 = half_h - rel_y.abs();
            if ox < oy {
                let nx: f32 = if rel_x < 0.0 { 1.0 } else { -1.0 };
                Some((Point::new(nx, 0.0), ox + radius))
            } else {
                let ny: f32 = if rel_y < 0.0 { 1.0 } else { -1.0 };
                Some((Point::new(0.0, ny), oy + radius))
            }
        } else {
            Some((Point::new(-dx / dist, -dy / dist), radius - dist))
        }
    }

    /// Ray-vs-circle analytic intersection test.
    ///
    /// # Arguments
    ///
    /// - `Point` - Ray origin.
    /// - `(f32, f32)` - Normalized ray direction.
    /// - `Point` - Circle center.
    /// - `f32` - Circle radius.
    /// - `f32` - Maximum distance.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, Point)>` - Hit distance and outward surface normal.
    fn ray_vs_circle(
        origin: Point,
        dir: (f32, f32),
        center: Point,
        radius: f32,
        max_dist: f32,
    ) -> Option<(f32, Point)> {
        let oc_x: f32 = origin.get_x() - center.get_x();
        let oc_y: f32 = origin.get_y() - center.get_y();
        let blue_val: f32 = oc_x * dir.0 + oc_y * dir.1;
        let char_item: f32 = oc_x * oc_x + oc_y * oc_y - radius * radius;
        let disc: f32 = blue_val * blue_val - char_item;
        if disc < 0.0 {
            return None;
        }
        let blend_factor: f32 = -blue_val - disc.sqrt();
        if blend_factor < 0.0 || blend_factor > max_dist {
            return None;
        }
        let hx: f32 = origin.get_x() + dir.0 * blend_factor;
        let hy: f32 = origin.get_y() + dir.1 * blend_factor;
        let inv_r: f32 = 1.0 / radius.max(1e-5);
        Some((
            blend_factor,
            Point::new((hx - center.get_x()) * inv_r, (hy - center.get_y()) * inv_r),
        ))
    }

    /// Ray-vs-axis-aligned bounding box slab intersection test.
    ///
    /// # Arguments
    ///
    /// - `Point` - Ray origin.
    /// - `(f32, f32)` - Normalized ray direction.
    /// - `Rect` - Axis-aligned box rectangle.
    /// - `f32` - Maximum distance.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, Point)>` - Hit distance and outward surface normal.
    fn ray_vs_box(
        origin: Point,
        dir: (f32, f32),
        rect: Rect,
        max_dist: f32,
    ) -> Option<(f32, Point)> {
        let mut t_min: f32 = 0.0;
        let mut t_max: f32 = max_dist;
        let mut normal: Point = Point::new(0.0, 0.0);
        if dir.0.abs() < 1e-6 {
            if origin.get_x() < rect.get_x() || origin.get_x() > rect.right() {
                return None;
            }
        } else {
            let inv: f32 = 1.0 / dir.0;
            let mut t1: f32 = (rect.get_x() - origin.get_x()) * inv;
            let mut t2: f32 = (rect.right() - origin.get_x()) * inv;
            let mut nx: f32 = -1.0;
            if t1 > t2 {
                swap(&mut t1, &mut t2);
                nx = 1.0;
            }
            if t1 > t_min {
                t_min = t1;
                normal = Point::new(nx, 0.0);
            }
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
        if dir.1.abs() < 1e-6 {
            if origin.get_y() < rect.get_y() || origin.get_y() > rect.bottom() {
                return None;
            }
        } else {
            let inv: f32 = 1.0 / dir.1;
            let mut t1: f32 = (rect.get_y() - origin.get_y()) * inv;
            let mut t2: f32 = (rect.bottom() - origin.get_y()) * inv;
            let mut ny: f32 = -1.0;
            if t1 > t2 {
                swap(&mut t1, &mut t2);
                ny = 1.0;
            }
            if t1 > t_min {
                t_min = t1;
                normal = Point::new(0.0, ny);
            }
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
        Some((t_min, normal))
    }
}
