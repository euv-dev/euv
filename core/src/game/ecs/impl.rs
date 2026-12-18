use super::*;

/// Default identity transform at world origin.
impl Default for EntityTransform {
    /// Creates an identity `EntityTransform` at `(0, 0)` with unit scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity transform.
    fn default() -> Self {
        Self {
            position: Point::new(0.0, 0.0),
            rotation_rad: 0.0,
            scale: Size::new(1.0, 1.0),
        }
    }
}

/// Render-time continuous interpolation helpers for `EntityTransform`.
impl EntityTransform {
    /// Linearly interpolates position, scale, and shortest-arc rotation between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Previous fixed-step transform.
    /// - `Self` - Current fixed-step transform.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated 2D transform.
    #[must_use]
    pub fn lerp(self, other: Self, alpha: f32) -> Self {
        let entry_index: f32 = alpha.clamp(0.0, 1.0);
        let p0: Point = self.get_position();
        let p1: Point = other.get_position();
        let s0: Size = self.get_scale();
        let s1: Size = other.get_scale();
        let raw_delta: f32 = (other.get_rotation_rad() - self.get_rotation_rad()).rem_euclid(TAU);
        let shortest_delta: f32 = if raw_delta > PI {
            raw_delta - TAU
        } else {
            raw_delta
        };
        Self {
            position: Point::new(
                p0.get_x() + (p1.get_x() - p0.get_x()) * entry_index,
                p0.get_y() + (p1.get_y() - p0.get_y()) * entry_index,
            ),
            rotation_rad: self.get_rotation_rad() + shortest_delta * entry_index,
            scale: Size::new(
                s0.get_width() + (s1.get_width() - s0.get_width()) * entry_index,
                s0.get_height() + (s1.get_height() - s0.get_height()) * entry_index,
            ),
        }
    }
}

/// Convenience constructors for `RigidBody2D`.
impl RigidBody2D {
    /// Creates a dynamic rigid body with `mass`, `restitution`, and `linear_drag`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Positive mass in kilograms.
    /// - `f32` - Restitution bounciness in `[0.0, 1.0]`.
    /// - `f32` - Linear velocity drag per second.
    ///
    /// # Returns
    ///
    /// - `Self` - Dynamic rigid body component.
    #[must_use]
    pub fn dynamic(mass: f32, restitution: f32, linear_drag: f32) -> Self {
        Self {
            kind: BodyKind::Dynamic,
            inv_mass: 1.0 / mass.max(0.001),
            restitution: restitution.clamp(0.0, 1.0),
            linear_drag: linear_drag.max(0.0),
            gravity_scale: 1.0,
        }
    }

    /// Creates an immovable static body with zero inverse mass.
    ///
    /// # Arguments
    ///
    /// - `f32` - Surface restitution bounciness in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Static rigid body component.
    #[must_use]
    pub fn static_body(restitution: f32) -> Self {
        Self {
            kind: BodyKind::Static,
            inv_mass: 0.0,
            restitution: restitution.clamp(0.0, 1.0),
            linear_drag: 0.0,
            gravity_scale: 0.0,
        }
    }

    /// Creates a kinematic body driven directly by velocity without impulse reaction.
    ///
    /// # Returns
    ///
    /// - `Self` - Kinematic rigid body component.
    #[must_use]
    pub fn kinematic() -> Self {
        Self {
            kind: BodyKind::Kinematic,
            inv_mass: 0.0,
            restitution: 0.5,
            linear_drag: 0.0,
            gravity_scale: 0.0,
        }
    }
}

/// World-space bounding box queries for `Collider2D`.
impl Collider2D {
    /// Creates a solid circle collider on layer `layer` colliding with `mask`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Circle radius in world units.
    /// - `u32` - Collision layer bitmask.
    /// - `u32` - Interaction mask.
    /// - `bool` - Whether this collider acts as a trigger volume.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured circle collider.
    #[must_use]
    pub fn circle(radius: f32, layer: u32, mask: u32, is_trigger: bool) -> Self {
        Self {
            shape: ColliderShape::Circle {
                radius: radius.max(0.5),
            },
            layer,
            mask,
            is_trigger,
        }
    }

    /// Creates an axis-aligned box collider on layer `layer` colliding with `mask`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Full box width in world units.
    /// - `f32` - Full box height in world units.
    /// - `u32` - Collision layer bitmask.
    /// - `u32` - Interaction mask.
    /// - `bool` - Whether this collider acts as a trigger volume.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured axis-aligned bounding box collider.
    #[must_use]
    pub fn axis_aligned_box(
        width: f32,
        height: f32,
        layer: u32,
        mask: u32,
        is_trigger: bool,
    ) -> Self {
        Self {
            shape: ColliderShape::AxisAlignedBox {
                width: width.max(1.0),
                height: height.max(1.0),
            },
            layer,
            mask,
            is_trigger,
        }
    }

    /// Computes the world-space axis-aligned bounding rectangle of this collider centered at `center`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Collider reference.
    /// - `Point` - Entity world center position.
    ///
    /// # Returns
    ///
    /// - `Rect` - World-space axis-aligned bounding box rectangle.
    #[must_use]
    pub fn world_bounds(&self, center: Point) -> Rect {
        match self.get_shape() {
            ColliderShape::AxisAlignedBox { width, height } => Rect::new(
                center.get_x() - width * 0.5,
                center.get_y() - height * 0.5,
                width,
                height,
            ),
            ColliderShape::Circle { radius } => Rect::new(
                center.get_x() - radius,
                center.get_y() - radius,
                radius * 2.0,
                radius * 2.0,
            ),
        }
    }
}

/// Optional component accessors for `EntityRecord`.
impl EntityRecord {
    /// Returns the attached `RigidBody2D` component if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Entity record reference.
    ///
    /// # Returns
    ///
    /// - `Option<RigidBody2D>` - Rigid-body component value.
    #[must_use]
    pub fn body_component(&self) -> Option<RigidBody2D> {
        let Self { body, .. } = self;
        *body
    }

    /// Returns the attached `Collider2D` component if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Entity record reference.
    ///
    /// # Returns
    ///
    /// - `Option<Collider2D>` - Collider component value.
    #[must_use]
    pub fn collider_component(&self) -> Option<Collider2D> {
        let Self { collider, .. } = self;
        *collider
    }

    /// Returns the attached `Sprite2D` component if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Entity record reference.
    ///
    /// # Returns
    ///
    /// - `Option<Sprite2D>` - Sprite component value.
    #[must_use]
    pub fn sprite_component(&self) -> Option<Sprite2D> {
        let Self { sprite, .. } = self;
        *sprite
    }

    /// Returns remaining lifetime in seconds if the entity is time-limited.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Entity record reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Remaining TTL seconds.
    #[must_use]
    pub fn ttl_value(&self) -> Option<f32> {
        let Self { ttl_secs, .. } = self;
        *ttl_secs
    }

    /// Computes the world-space visual bounding box of this entity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Entity record reference.
    ///
    /// # Returns
    ///
    /// - `Rect` - World-space bounding rectangle.
    #[must_use]
    pub fn world_bounds(&self) -> Rect {
        let pos: Point = self.get_transform().get_position();
        if let Some(sp) = self.sprite_component() {
            let width_val: f32 =
                sp.get_size().get_width() * self.get_transform().get_scale().get_width();
            let height_val: f32 =
                sp.get_size().get_height() * self.get_transform().get_scale().get_height();
            Rect::new(
                pos.get_x() - width_val * 0.5,
                pos.get_y() - height_val * 0.5,
                width_val,
                height_val,
            )
        } else if let Some(col) = self.collider_component() {
            col.world_bounds(pos)
        } else {
            Rect::new(pos.get_x(), pos.get_y(), 1.0, 1.0)
        }
    }
}

/// Entity spawning, recycling, Structure-of-Arrays synchronization, querying, and lifetime ticking for `GameWorld`.
impl GameWorld {
    /// Allocates a `GameWorld` pre-sized for `capacity` entities with zero initial allocations during play.
    ///
    /// # Arguments
    ///
    /// - `usize` - Initial entity slot capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated game world.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            entities: Vec::with_capacity(capacity),
            transforms: Vec::with_capacity(capacity),
            velocities: Vec::with_capacity(capacity),
            cold_meta: Vec::with_capacity(capacity),
            free_list: Vec::with_capacity(capacity / 4),
            live_count: 0,
            tick: 0,
        }
    }

    /// Synchronizes the dense SoA `transforms`, `velocities`, and `cold_meta` arrays from `entities`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    pub fn sync_soa_from_entities(&mut self) {
        let Self {
            entities,
            transforms,
            velocities,
            cold_meta,
            ..
        } = self;
        let len: usize = entities.len();
        transforms.resize(len, EntityTransform::default());
        velocities.resize(len, Velocity2D::default());
        cold_meta.resize(
            len,
            EntityColdMeta {
                id: EntityId::default(),
                alive: false,
                tag: EntityTag::Generic,
                health: 0.0,
                max_health: 0.0,
                ttl_secs: None,
                user_data: 0,
                teleport_epoch: 0,
                spawn_tick: 0,
            },
        );
        for (idx, ent) in entities.iter().enumerate() {
            transforms[idx] = ent.get_transform();
            velocities[idx] = ent.get_velocity();
            cold_meta[idx] = EntityColdMeta {
                id: ent.get_id(),
                alive: ent.get_alive(),
                tag: ent.get_tag(),
                health: ent.get_health(),
                max_health: ent.get_max_health(),
                ttl_secs: ent.ttl_value(),
                user_data: ent.get_user_data(),
                teleport_epoch: ent.get_teleport_epoch(),
                spawn_tick: ent.get_spawn_tick(),
            };
        }
    }

    /// Synchronizes only the hot SoA `transforms` and `velocities` arrays from `entities`, falling back to `sync_soa_from_entities` if `cold_meta` length diverges.
    pub(crate) fn sync_soa_kinematics_from_entities(&mut self) {
        if self.get_cold_meta().len() != self.get_entities().len() {
            self.sync_soa_from_entities();
            return;
        }
        let Self {
            entities,
            transforms,
            velocities,
            ..
        } = self;
        let len: usize = entities.len();
        if transforms.len() != len {
            transforms.resize(len, EntityTransform::default());
        }
        if velocities.len() != len {
            velocities.resize(len, Velocity2D::default());
        }
        for (idx, ent) in entities.iter().enumerate() {
            transforms[idx] = ent.get_transform();
            velocities[idx] = ent.get_velocity();
        }
    }

    /// Writes updated SoA `transforms` and `velocities` back into the `entities` mirror.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    pub fn sync_entities_from_soa(&mut self) {
        let Self {
            entities,
            transforms,
            velocities,
            ..
        } = self;
        let count: usize = entities.len().min(transforms.len()).min(velocities.len());
        for idx in 0..count {
            entities[idx].set_transform(transforms[idx]);
            entities[idx].set_velocity(velocities[idx]);
        }
    }

    /// Spawns a new entity at `position` with `tag` and returns its generational `EntityId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    /// - `EntityTag` - Semantic gameplay tag.
    /// - `Point` - Initial world-space position.
    ///
    /// # Returns
    ///
    /// - `EntityId` - Generation-checked entity handle.
    pub fn spawn(&mut self, tag: EntityTag, position: Point) -> EntityId {
        let transform: EntityTransform = EntityTransform::new(position, 0.0, Size::new(1.0, 1.0));
        let spawn_tick: u64 = self.get_tick();
        let id: EntityId = if let Some(index) = self.get_mut_free_list().pop() {
            let slot_idx: usize = index as usize;
            let next_gen: u32 = self.get_entities()[slot_idx]
                .get_id()
                .get_generation()
                .wrapping_add(1)
                .max(1);
            let next_id: EntityId = EntityId::new(index, next_gen);
            let meta: EntityColdMeta = EntityColdMeta {
                id: next_id,
                alive: true,
                tag,
                health: 100.0,
                max_health: 100.0,
                ttl_secs: None,
                user_data: 0,
                teleport_epoch: 0,
                spawn_tick,
            };
            self.get_mut_entities()[slot_idx] = EntityRecord {
                id: next_id,
                alive: true,
                tag,
                transform,
                velocity: Velocity2D::default(),
                body: None,
                collider: None,
                sprite: None,
                health: 100.0,
                max_health: 100.0,
                ttl_secs: None,
                user_data: 0,
                teleport_epoch: 0,
                spawn_tick,
            };
            if slot_idx < self.get_transforms().len() {
                self.get_mut_transforms()[slot_idx] = transform;
                self.get_mut_velocities()[slot_idx] = Velocity2D::default();
                self.get_mut_cold_meta()[slot_idx] = meta;
            }
            next_id
        } else {
            let index: u32 = self.get_entities().len() as u32;
            let next_id: EntityId = EntityId::new(index, 1);
            let meta: EntityColdMeta = EntityColdMeta {
                id: next_id,
                alive: true,
                tag,
                health: 100.0,
                max_health: 100.0,
                ttl_secs: None,
                user_data: 0,
                teleport_epoch: 0,
                spawn_tick,
            };
            self.get_mut_entities().push(EntityRecord {
                id: next_id,
                alive: true,
                tag,
                transform,
                velocity: Velocity2D::default(),
                body: None,
                collider: None,
                sprite: None,
                health: 100.0,
                max_health: 100.0,
                ttl_secs: None,
                user_data: 0,
                teleport_epoch: 0,
                spawn_tick,
            });
            self.get_mut_transforms().push(transform);
            self.get_mut_velocities().push(Velocity2D::default());
            self.get_mut_cold_meta().push(meta);
            next_id
        };
        let next_live: usize = self.get_live_count().saturating_add(1);
        self.set_live_count(next_live);
        id
    }

    /// Teleports a live entity directly to `position`, incrementing `teleport_epoch` so snapshot interpolation snaps cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    /// - `EntityId` - Target entity handle.
    /// - `Point` - Destination world coordinates.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the entity was alive and teleported.
    pub fn teleport_entity(&mut self, id: EntityId, position: Point) -> bool {
        let idx: usize = id.get_index() as usize;
        let Some(ent) = self.get_entity_mut(id) else {
            return false;
        };
        let mut transform_val: EntityTransform = ent.get_transform();
        transform_val.set_position(position);
        ent.set_transform(transform_val);
        let next_epoch: u32 = ent.get_teleport_epoch().wrapping_add(1);
        ent.set_teleport_epoch(next_epoch);
        if idx < self.get_transforms().len() {
            self.get_mut_transforms()[idx] = transform_val;
            self.get_mut_cold_meta()[idx].set_teleport_epoch(next_epoch);
        }
        true
    }

    /// Despawns `id` in O(1), invalidating stale handles and recycling its arena slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    /// - `EntityId` - Target entity handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the entity was alive and removed.
    pub fn despawn(&mut self, id: EntityId) -> bool {
        let idx: usize = id.get_index() as usize;
        let removed: bool = match self.get_mut_entities().get_mut(idx) {
            Some(slot) if slot.get_alive() && slot.get_id() == id => {
                slot.set_alive(false);
                true
            }
            _ => false,
        };
        if removed {
            if idx < self.get_cold_meta().len() {
                self.get_mut_cold_meta()[idx].set_alive(false);
            }
            self.get_mut_free_list().push(id.get_index());
            let next_live: usize = self.get_live_count().saturating_sub(1);
            self.set_live_count(next_live);
        }
        removed
    }

    /// Returns `true` when `id` refers to a currently alive entity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Game world reference.
    /// - `EntityId` - Entity handle to validate.
    ///
    /// # Returns
    ///
    /// - `bool` - Live status.
    #[must_use]
    pub fn is_alive(&self, id: EntityId) -> bool {
        self.get_entity(id).is_some()
    }

    /// Returns an immutable reference to the live entity matching `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Game world reference.
    /// - `EntityId` - Entity handle.
    ///
    /// # Returns
    ///
    /// - `Option<&EntityRecord>` - Live entity reference.
    #[must_use]
    pub fn get_entity(&self, id: EntityId) -> Option<&EntityRecord> {
        let slot: &EntityRecord = self.get_entities().get(id.get_index() as usize)?;
        if slot.get_alive() && slot.get_id() == id {
            Some(slot)
        } else {
            None
        }
    }

    /// Returns a mutable reference to the live entity matching `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    /// - `EntityId` - Entity handle.
    ///
    /// # Returns
    ///
    /// - `Option<&mut EntityRecord>` - Mutable live entity reference.
    pub fn get_entity_mut(&mut self, id: EntityId) -> Option<&mut EntityRecord> {
        let slot: &mut EntityRecord = self.get_mut_entities().get_mut(id.get_index() as usize)?;
        if slot.get_alive() && slot.get_id() == id {
            Some(slot)
        } else {
            None
        }
    }

    /// Decrements `ttl_secs` across all time-limited entities and despawns expired ones in-place without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    /// - `f32` - Elapsed timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of entities expired and despawned.
    pub fn tick_lifetimes(&mut self, dt_secs: f32) -> usize {
        let Self {
            entities,
            cold_meta,
            free_list,
            live_count,
            tick,
            ..
        } = self;
        let mut removed: usize = 0;
        for (idx, slot) in entities.iter_mut().enumerate() {
            if !slot.get_alive() {
                continue;
            }
            if let Some(rem) = slot.ttl_value() {
                let next: f32 = rem - dt_secs;
                if next <= 0.0 {
                    slot.set_alive(false);
                    if idx < cold_meta.len() {
                        cold_meta[idx].set_alive(false);
                    }
                    free_list.push(idx as u32);
                    removed += 1;
                } else {
                    slot.set_ttl_secs(Some(next));
                    if idx < cold_meta.len() {
                        cold_meta[idx].set_ttl_secs(Some(next));
                    }
                }
            }
        }
        *live_count = live_count.saturating_sub(removed);
        *tick = tick.wrapping_add(1);
        removed
    }

    /// Clears all entities while retaining arena backing allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable game world.
    pub fn clear(&mut self) {
        self.get_mut_entities().clear();
        self.get_mut_transforms().clear();
        self.get_mut_velocities().clear();
        self.get_mut_cold_meta().clear();
        self.get_mut_free_list().clear();
        self.set_live_count(0);
    }

    /// Counts all live entities matching `tag`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Game world reference.
    /// - `EntityTag` - Target gameplay tag.
    ///
    /// # Returns
    ///
    /// - `usize` - Live entity count matching `tag`.
    #[must_use]
    pub fn count_by_tag(&self, tag: EntityTag) -> usize {
        if self.get_cold_meta().len() == self.get_entities().len() {
            self.get_cold_meta()
                .iter()
                .filter(|matrix_elems: &&EntityColdMeta| {
                    matrix_elems.get_alive() && matrix_elems.get_tag() == tag
                })
                .count()
        } else {
            self.get_entities()
                .iter()
                .filter(|event_ref: &&EntityRecord| {
                    event_ref.get_alive() && event_ref.get_tag() == tag
                })
                .count()
        }
    }
}
