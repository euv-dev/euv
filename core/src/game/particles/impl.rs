use super::*;

/// Default radial spark burst emitter configuration.
impl Default for ParticleEmitterConfig {
    /// Creates a radial neon spark burst configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default particle emitter config.
    fn default() -> Self {
        Self {
            base_angle: 0.0,
            spread_rad: TAU,
            min_speed: 60.0,
            max_speed: 220.0,
            min_life: 0.25,
            max_life: 0.65,
            start_size: 4.5,
            end_size: 0.8,
            start_color: Color::rgba(56, 189, 248, 255),
            end_color: Color::rgba(99, 102, 241, 0),
            drag: 2.2,
        }
    }
}

/// Default 1,024-slot lazy particle system pool.
impl Default for ParticleSystem {
    /// Creates a lazily allocated `ParticleSystem` configured for 1,024 pooled slots.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready zero-allocation particle system.
    fn default() -> Self {
        Self::with_capacity(1024)
    }
}

/// Particle emission, deterministic PRNG, and active-prefix SoA kinematics for `ParticleSystem`.
impl ParticleSystem {
    /// Creates a fixed-capacity `ParticleSystem` whose SoA lanes allocate lazily on first `emit_burst`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum concurrent particles.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-allocation particle system ready for lazy emission.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap: usize = capacity.max(16);
        Self {
            capacity: cap,
            pos_x: Vec::new(),
            pos_y: Vec::new(),
            vel_x: Vec::new(),
            vel_y: Vec::new(),
            age: Vec::new(),
            lifetime: Vec::new(),
            drag: Vec::new(),
            start_size: Vec::new(),
            end_size: Vec::new(),
            start_color: Vec::new(),
            end_color: Vec::new(),
            min_remaining_life: f32::INFINITY,
            cursor: 0,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            gravity: Point::new(0.0, 0.0),
            active_count: 0,
        }
    }

    /// Generates a deterministic pseudo-random `f32` in `[0.0, 1.0)` advancing `state`.
    ///
    /// # Arguments
    ///
    /// - `&mut u64` - Mutable PRNG state word.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized random scalar.
    #[inline(always)]
    fn next_unit_f32_from(state: &mut u64) -> f32 {
        let next: u64 = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state = next;
        ((next >> 40) as f32) * (1.0 / ((1_u32 << 24) as f32))
    }

    /// Returns `value` when finite, or `fallback` otherwise.
    ///
    /// # Arguments
    ///
    /// - `f32` - Candidate scalar value.
    /// - `f32` - Replacement scalar used when `value` is `NaN` or infinite.
    ///
    /// # Returns
    ///
    /// - `f32` - Finite scalar value.
    #[inline(always)]
    fn finite_or(value: f32, fallback: f32) -> f32 {
        if value.is_finite() { value } else { fallback }
    }

    /// Emits `count` particles at `origin` using `config` into the compacted active prefix without heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable particle system.
    /// - `Point` - World-space emission origin.
    /// - `usize` - Number of particles to emit.
    /// - `ParticleEmitterConfig` - Emission parameters.
    pub fn emit_burst(&mut self, origin: Point, count: usize, config: ParticleEmitterConfig) {
        let ox: f32 = origin.get_x();
        let oy: f32 = origin.get_y();
        if count == 0 || !ox.is_finite() || !oy.is_finite() {
            return;
        }
        let Self {
            capacity,
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            age,
            lifetime,
            drag,
            start_size,
            end_size,
            start_color,
            end_color,
            min_remaining_life,
            cursor,
            rng_state,
            active_count,
            ..
        } = self;
        let cap: usize = *capacity;
        if cap == 0 {
            return;
        }
        if pos_x.len() < cap {
            pos_x.resize(cap, 0.0);
            pos_y.resize(cap, 0.0);
            vel_x.resize(cap, 0.0);
            vel_y.resize(cap, 0.0);
            age.resize(cap, 0.0);
            lifetime.resize(cap, 0.0);
            drag.resize(cap, 0.0);
            start_size.resize(cap, 0.0);
            end_size.resize(cap, 0.0);
            start_color.resize(cap, Color::default());
            end_color.resize(cap, Color::default());
        }
        let base_angle: f32 = Self::finite_or(config.get_base_angle(), 0.0);
        let spread_rad: f32 = Self::finite_or(config.get_spread_rad(), 0.0);
        let lo_speed: f32 = Self::finite_or(config.get_min_speed(), 0.0);
        let hi_speed: f32 = Self::finite_or(config.get_max_speed(), lo_speed);
        let min_speed: f32 = lo_speed.min(hi_speed);
        let speed_span: f32 = lo_speed.max(hi_speed) - min_speed;
        let lo_life: f32 = Self::finite_or(config.get_min_life(), 0.02).max(0.02);
        let hi_life: f32 = Self::finite_or(config.get_max_life(), lo_life).max(0.02);
        let min_life: f32 = lo_life.min(hi_life);
        let life_span: f32 = lo_life.max(hi_life) - min_life;
        let s_size: f32 = Self::finite_or(config.get_start_size(), 0.0).max(0.0);
        let e_size: f32 = Self::finite_or(config.get_end_size(), 0.0).max(0.0);
        let s_col: Color = config.get_start_color();
        let e_col: Color = config.get_end_color();
        let p_drag: f32 = Self::finite_or(config.get_drag(), 0.0).max(0.0);
        let mut cur_rng: u64 = *rng_state;
        let mut live: usize = *active_count;
        let mut cur_slot: usize = *cursor;
        let mut min_rem: f32 = *min_remaining_life;
        for _ in 0..count {
            let r_ang: f32 = Self::next_unit_f32_from(&mut cur_rng);
            let r_spd: f32 = Self::next_unit_f32_from(&mut cur_rng);
            let r_life: f32 = Self::next_unit_f32_from(&mut cur_rng);
            let angle: f32 = base_angle + (r_ang - 0.5) * spread_rad;
            let speed: f32 = min_speed + speed_span * r_spd;
            let life: f32 = (min_life + life_span * r_life).max(0.02);
            let slot_idx: usize = if live < cap {
                let source_val: usize = live;
                live += 1;
                source_val
            } else {
                let scale_val: usize = cur_slot % cap;
                cur_slot = (scale_val + 1) % cap;
                scale_val
            };
            let (sin_a, cos_a): (f32, f32) = angle.sin_cos();
            pos_x[slot_idx] = ox;
            pos_y[slot_idx] = oy;
            vel_x[slot_idx] = cos_a * speed;
            vel_y[slot_idx] = sin_a * speed;
            age[slot_idx] = 0.0;
            lifetime[slot_idx] = life;
            drag[slot_idx] = p_drag;
            start_size[slot_idx] = s_size;
            end_size[slot_idx] = e_size;
            start_color[slot_idx] = s_col;
            end_color[slot_idx] = e_col;
            min_rem = min_rem.min(life);
        }
        *rng_state = cur_rng;
        *active_count = live;
        *cursor = cur_slot;
        *min_remaining_life = min_rem;
    }

    /// Advances all active particles in `[0..active_count)` via auto-vectorized SoA kinematics and swap-removes expired slots.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable particle system.
    /// - `f32` - Elapsed timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of particles still active after the update.
    pub fn update(&mut self, dt_secs: f32) -> usize {
        let Self {
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            age,
            lifetime,
            drag,
            start_size,
            end_size,
            start_color,
            end_color,
            min_remaining_life,
            gravity,
            active_count,
            ..
        } = self;
        let mut item_count: usize = *active_count;
        if item_count == 0 || !dt_secs.is_finite() || dt_secs <= 0.0 {
            return item_count;
        }
        let gx_dt: f32 = gravity.get_x() * dt_secs;
        let gy_dt: f32 = gravity.get_y() * dt_secs;
        let neg_dt: f32 = -dt_secs;
        let next_min_bound: f32 = *min_remaining_life - dt_secs;
        if next_min_bound > 0.0 {
            let px: &mut [f32] = &mut pos_x[..item_count];
            let py: &mut [f32] = &mut pos_y[..item_count];
            let vx: &mut [f32] = &mut vel_x[..item_count];
            let vy: &mut [f32] = &mut vel_y[..item_count];
            let ag: &mut [f32] = &mut age[..item_count];
            let dr: &[f32] = &drag[..item_count];
            for item_index in 0..item_count {
                ag[item_index] += dt_secs;
                let damp: f32 = dr[item_index].mul_add(neg_dt, 1.0).clamp(0.0, 1.0);
                let nvx: f32 = (vx[item_index] + gx_dt) * damp;
                let nvy: f32 = (vy[item_index] + gy_dt) * damp;
                vx[item_index] = nvx;
                vy[item_index] = nvy;
                px[item_index] = nvx.mul_add(dt_secs, px[item_index]);
                py[item_index] = nvy.mul_add(dt_secs, py[item_index]);
            }
            *min_remaining_life = next_min_bound;
            return item_count;
        }
        let mut outer_index: usize = 0;
        let mut recomputed_min_rem: f32 = f32::INFINITY;
        while outer_index < item_count {
            let next_age: f32 = age[outer_index] + dt_secs;
            let life: f32 = lifetime[outer_index];
            if next_age >= life {
                item_count -= 1;
                if outer_index < item_count {
                    pos_x[outer_index] = pos_x[item_count];
                    pos_y[outer_index] = pos_y[item_count];
                    vel_x[outer_index] = vel_x[item_count];
                    vel_y[outer_index] = vel_y[item_count];
                    age[outer_index] = age[item_count];
                    lifetime[outer_index] = lifetime[item_count];
                    drag[outer_index] = drag[item_count];
                    start_size[outer_index] = start_size[item_count];
                    end_size[outer_index] = end_size[item_count];
                    start_color[outer_index] = start_color[item_count];
                    end_color[outer_index] = end_color[item_count];
                }
                continue;
            }
            let damp: f32 = drag[outer_index].mul_add(neg_dt, 1.0).clamp(0.0, 1.0);
            let nvx: f32 = (vel_x[outer_index] + gx_dt) * damp;
            let nvy: f32 = (vel_y[outer_index] + gy_dt) * damp;
            age[outer_index] = next_age;
            vel_x[outer_index] = nvx;
            vel_y[outer_index] = nvy;
            pos_x[outer_index] = nvx.mul_add(dt_secs, pos_x[outer_index]);
            pos_y[outer_index] = nvy.mul_add(dt_secs, pos_y[outer_index]);
            recomputed_min_rem = recomputed_min_rem.min(life - next_age);
            outer_index += 1;
        }
        *active_count = item_count;
        *min_remaining_life = recomputed_min_rem;
        item_count
    }

    /// Returns a snapshot of the active particle at compacted slot `index`, or `None` if `index >= active_count`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Particle system reference.
    /// - `usize` - Active particle index in `0..active_count`.
    ///
    /// # Returns
    ///
    /// - `Option<Particle>` - Reconstructed `Particle` record for inspection.
    #[must_use]
    pub fn active_particle(&self, index: usize) -> Option<Particle> {
        let Self {
            pos_x,
            pos_y,
            vel_x,
            vel_y,
            age,
            lifetime,
            drag,
            start_size,
            end_size,
            start_color,
            end_color,
            active_count,
            ..
        } = self;
        if index >= *active_count {
            return None;
        }
        Some(Particle {
            active: true,
            position: Point::new(pos_x[index], pos_y[index]),
            velocity: Point::new(vel_x[index], vel_y[index]),
            age: age[index],
            lifetime: lifetime[index],
            start_size: start_size[index],
            end_size: end_size[index],
            start_color: start_color[index],
            end_color: end_color[index],
            drag: drag[index],
        })
    }

    /// Clears all active particles in O(1) while retaining pre-allocated SoA lane capacities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable particle system.
    pub fn clear(&mut self) {
        let Self {
            active_count,
            cursor,
            min_remaining_life,
            ..
        } = self;
        *active_count = 0;
        *cursor = 0;
        *min_remaining_life = f32::INFINITY;
    }
}
