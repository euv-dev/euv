use super::*;

/// Easing evaluation functions for `Easing`.
impl Easing {
    /// Evaluates the easing curve for normalized progress `t` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Easing curve variant.
    /// - `f32` - Linear progress clamped to `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Eased interpolation factor.
    #[must_use]
    pub fn eval(&self, blend_factor: f32) -> f32 {
        let tex_u: f32 = blend_factor.clamp(0.0, 1.0);
        match self {
            Self::Linear => tex_u,
            Self::EaseOutCubic => {
                let inv: f32 = 1.0 - tex_u;
                1.0 - inv * inv * inv
            }
            Self::EaseInOutCubic => {
                if tex_u < 0.5 {
                    4.0 * tex_u * tex_u * tex_u
                } else {
                    let entry_index: f32 = -2.0 * tex_u + 2.0;
                    1.0 - (entry_index * entry_index * entry_index) * 0.5
                }
            }
            Self::EaseOutBack => {
                let c1: f32 = 1.4;
                let c3: f32 = c1 + 1.0;
                let axis_index: f32 = tex_u - 1.0;
                1.0 + c3 * axis_index * axis_index * axis_index + c1 * axis_index * axis_index
            }
            Self::EaseOutQuint => {
                let inv: f32 = 1.0 - tex_u;
                let inv2: f32 = inv * inv;
                1.0 - inv2 * inv2 * inv
            }
            Self::EaseInCubic => tex_u * tex_u * tex_u,
            Self::SpringGentle => {
                if tex_u <= 0.0 {
                    0.0
                } else if tex_u >= 1.0 {
                    1.0
                } else {
                    let raw: f32 = 1.0 - (-6.2 * tex_u).exp() * (9.0 * tex_u).cos();
                    let end: f32 = 1.0 - (-6.2_f32).exp() * 9.0_f32.cos();
                    raw / end.max(0.001)
                }
            }
            Self::SpringSnappy => {
                if tex_u <= 0.0 {
                    0.0
                } else if tex_u >= 1.0 {
                    1.0
                } else {
                    let raw: f32 = 1.0 - (-8.4 * tex_u).exp() * (12.5 * tex_u).cos();
                    let end: f32 = 1.0 - (-8.4_f32).exp() * 12.5_f32.cos();
                    raw / end.max(0.001)
                }
            }
        }
    }
}

/// Standard transition presets and sampling helpers for `NodeTransition`.
impl NodeTransition {
    /// Creates a fluent base transition targeting `node` (`200ms EaseOutCubic`, identity transform/opacity).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Configurable `NodeTransition` ready for chained setters.
    #[must_use]
    pub fn for_node(node: NodeId) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: 0.20,
            easing: Easing::EaseOutCubic,
            from_opacity: 1.0,
            to_opacity: 1.0,
            from_tx: 0.0,
            to_tx: 0.0,
            from_ty: 0.0,
            to_ty: 0.0,
            from_scale: 1.0,
            to_scale: 1.0,
            hide_on_complete: false,
        }
    }

    /// Sets an initial hold delay in seconds before interpolation begins.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transition.
    /// - `f32` - Delay duration in seconds (clamped to `>= 0.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transition with start delay.
    #[must_use]
    pub fn with_delay(mut self, delay_secs: f32) -> Self {
        self.set_delay(delay_secs.max(0.0));
        self
    }

    /// Sets transition duration in seconds.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transition.
    /// - `f32` - Duration in seconds (minimum `16ms`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transition.
    #[must_use]
    pub fn with_duration(mut self, duration_secs: f32) -> Self {
        self.set_duration(duration_secs.max(0.016));
        self
    }

    /// Configures start and end opacity values in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transition.
    /// - `f32` - Starting opacity.
    /// - `f32` - Ending opacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transition.
    #[must_use]
    pub fn with_opacity(mut self, from: f32, to: f32) -> Self {
        self.set_from_opacity(from.clamp(0.0, 1.0));
        self.set_to_opacity(to.clamp(0.0, 1.0));
        self
    }

    /// Configures start and end 2D translation offsets in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transition.
    /// - `Point` - Starting `(tx, ty)` offset.
    /// - `Point` - Ending `(tx, ty)` offset.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transition.
    #[must_use]
    pub fn with_offset(mut self, from: Point, to: Point) -> Self {
        self.set_from_tx(from.get_x());
        self.set_from_ty(from.get_y());
        self.set_to_tx(to.get_x());
        self.set_to_ty(to.get_y());
        self
    }

    /// Configures uniform start and end scale multipliers.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source transition.
    /// - `f32` - Starting scale factor.
    /// - `f32` - Ending scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transition.
    #[must_use]
    pub fn with_scale(mut self, from: f32, to: f32) -> Self {
        self.set_from_scale(from.clamp(0.05, 4.0));
        self.set_to_scale(to.clamp(0.05, 4.0));
        self
    }

    /// Creates a standard route-switch entrance transition (`240ms EaseOutQuint`, fade + 14px upward glide).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target page container node.
    ///
    /// # Returns
    ///
    /// - `Self` - Route entrance transition.
    #[must_use]
    pub fn route_enter(node: NodeId) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: 0.22,
            easing: Easing::EaseOutQuint,
            from_opacity: 0.0,
            to_opacity: 1.0,
            from_tx: 0.0,
            to_tx: 0.0,
            from_ty: 12.0,
            to_ty: 0.0,
            from_scale: 1.0,
            to_scale: 1.0,
            hide_on_complete: false,
        }
    }

    /// Creates a directional horizontal page-slide entrance transition (`260ms EaseOutQuint`, opaque crisp slide).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Incoming page container node.
    /// - `f32` - Starting horizontal translation offset in logical pixels (`+px` enters from right, `-px` enters from left).
    ///
    /// # Returns
    ///
    /// - `Self` - Directional horizontal route entrance transition.
    #[must_use]
    pub fn route_slide_enter(node: NodeId, start_tx: f32) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: 0.26,
            easing: Easing::EaseOutQuint,
            from_opacity: 1.0,
            to_opacity: 1.0,
            from_tx: start_tx,
            to_tx: 0.0,
            from_ty: 0.0,
            to_ty: 0.0,
            from_scale: 1.0,
            to_scale: 1.0,
            hide_on_complete: false,
        }
    }

    /// Creates a directional horizontal page-slide exit transition (`220ms EaseOutQuint`) hiding the node on completion.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Outgoing page container node.
    /// - `f32` - Ending horizontal translation offset in logical pixels (`-px` exits left, `+px` exits right).
    ///
    /// # Returns
    ///
    /// - `Self` - Directional horizontal route exit transition.
    #[must_use]
    pub fn route_slide_exit(node: NodeId, end_tx: f32) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: 0.22,
            easing: Easing::EaseOutQuint,
            from_opacity: 1.0,
            to_opacity: 0.25,
            from_tx: 0.0,
            to_tx: end_tx,
            from_ty: 0.0,
            to_ty: 0.0,
            from_scale: 1.0,
            to_scale: 1.0,
            hide_on_complete: true,
        }
    }

    /// Creates a pure opacity fade transition with optional `Display::None` on completion.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target node handle.
    /// - `f32` - Starting opacity.
    /// - `f32` - Ending opacity.
    /// - `f32` - Duration in seconds.
    /// - `bool` - Whether to hide the node when the transition finishes.
    ///
    /// # Returns
    ///
    /// - `Self` - Fade transition.
    #[must_use]
    pub fn fade(node: NodeId, from: f32, to: f32, duration: f32, hide_on_complete: bool) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: duration.max(0.016),
            easing: Easing::EaseOutCubic,
            from_opacity: from,
            to_opacity: to,
            from_tx: 0.0,
            to_tx: 0.0,
            from_ty: 0.0,
            to_ty: 0.0,
            from_scale: 1.0,
            to_scale: 1.0,
            hide_on_complete,
        }
    }

    /// Creates a slide-and-fade transition for drawers, sheets, popovers, dropdowns, and toasts.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target node handle.
    /// - `Point` - Starting `(tx, ty)` offset in logical pixels.
    /// - `Point` - Ending `(tx, ty)` offset in logical pixels.
    /// - `f32` - Starting opacity.
    /// - `f32` - Ending opacity.
    /// - `f32` - Duration in seconds.
    /// - `bool` - Whether to hide the node upon completion.
    ///
    /// # Returns
    ///
    /// - `Self` - Slide + fade transition.
    #[must_use]
    pub fn slide_fade(
        node: NodeId,
        from_offset: Point,
        to_offset: Point,
        from_opacity: f32,
        to_opacity: f32,
        duration: f32,
        hide_on_complete: bool,
    ) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: duration.max(0.016),
            easing: Easing::EaseOutCubic,
            from_opacity,
            to_opacity,
            from_tx: from_offset.get_x(),
            to_tx: to_offset.get_x(),
            from_ty: from_offset.get_y(),
            to_ty: to_offset.get_y(),
            from_scale: 1.0,
            to_scale: 1.0,
            hide_on_complete,
        }
    }

    /// Creates a subtle scale-and-rise modal dialog entrance transition (`200ms EaseOutCubic`).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target dialog panel node.
    ///
    /// # Returns
    ///
    /// - `Self` - Modal dialog entrance transition.
    #[must_use]
    pub fn modal_enter(node: NodeId) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: 0.28,
            easing: Easing::SpringSnappy,
            from_opacity: 0.0,
            to_opacity: 1.0,
            from_tx: 0.0,
            to_tx: 0.0,
            from_ty: 18.0,
            to_ty: 0.0,
            from_scale: 0.93,
            to_scale: 1.0,
            hide_on_complete: false,
        }
    }

    /// Creates a modal dialog exit transition (`180ms EaseOutCubic`).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target dialog panel node.
    ///
    /// # Returns
    ///
    /// - `Self` - Modal dialog exit transition.
    #[must_use]
    pub fn modal_exit(node: NodeId) -> Self {
        Self {
            node,
            elapsed: 0.0,
            delay: 0.0,
            duration: 0.18,
            easing: Easing::EaseOutCubic,
            from_opacity: 1.0,
            to_opacity: 0.0,
            from_tx: 0.0,
            to_tx: 0.0,
            from_ty: 0.0,
            to_ty: 10.0,
            from_scale: 1.0,
            to_scale: 0.96,
            hide_on_complete: false,
        }
    }

    /// Evaluates interpolated `(opacity, Transform2D)` at the current `elapsed` timestamp.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transition reference.
    ///
    /// # Returns
    ///
    /// - `(f32, Transform2D)` - Current interpolated opacity and 2D transform.
    #[must_use]
    pub fn sample(&self) -> (f32, Transform2D) {
        let active_elapsed: f32 = (self.get_elapsed() - self.get_delay()).max(0.0);
        let raw_t: f32 = (active_elapsed / self.get_duration().max(0.001)).clamp(0.0, 1.0);
        let entry_index: f32 = self.get_easing().eval(raw_t);
        let op: f32 = (self.get_from_opacity()
            + (self.get_to_opacity() - self.get_from_opacity()) * entry_index)
            .clamp(0.0, 1.0);
        let tx: f32 = self.get_from_tx() + (self.get_to_tx() - self.get_from_tx()) * entry_index;
        let ty: f32 = self.get_from_ty() + (self.get_to_ty() - self.get_from_ty()) * entry_index;
        let scale_factor: f32 = (self.get_from_scale()
            + (self.get_to_scale() - self.get_from_scale()) * entry_index)
            .clamp(0.05, 4.0);
        (
            op,
            Transform2D::new(tx, ty, scale_factor, scale_factor, 0.0),
        )
    }

    /// Returns `true` when the transition has reached or exceeded its total `delay + duration`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transition reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this transition is finished.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.get_elapsed() >= self.get_delay() + self.get_duration()
    }
}

/// Global and OS-synced reduced-motion preference queries for `ReducedMotion`.
impl ReducedMotion {
    /// Returns the currently configured application-level `ReducedMotion` mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Active global reduced-motion preference.
    #[must_use]
    pub fn global() -> Self {
        match GLOBAL_REDUCED_MOTION.load(Ordering::Acquire) {
            REDUCED_MOTION_ENABLED => Self::Enabled,
            REDUCED_MOTION_DISABLED => Self::Disabled,
            _ => Self::System,
        }
    }

    /// Updates the application-level `ReducedMotion` mode.
    ///
    /// # Arguments
    ///
    /// - `Self` - Replacement reduced-motion mode.
    pub fn set_global(mode: Self) {
        let raw: u8 = match mode {
            Self::System => REDUCED_MOTION_SYSTEM,
            Self::Enabled => REDUCED_MOTION_ENABLED,
            Self::Disabled => REDUCED_MOTION_DISABLED,
        };
        GLOBAL_REDUCED_MOTION.store(raw, Ordering::Release);
    }

    /// Updates the cached OS-level reduced-motion preference consulted when `global() == ReducedMotion::System`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether the operating system prefers reduced motion.
    pub fn set_system_preference(enabled: bool) {
        SYSTEM_REDUCED_MOTION.store(enabled, Ordering::Release);
    }

    /// Returns the cached OS-level reduced-motion preference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the OS prefers reduced motion.
    #[must_use]
    pub fn system_preference() -> bool {
        SYSTEM_REDUCED_MOTION.load(Ordering::Acquire)
    }

    /// Resolves whether reduced motion is active given an explicit `mode` and `system_enabled` flag.
    ///
    /// # Arguments
    ///
    /// - `Self` - Application reduced-motion override.
    /// - `bool` - OS reduced-motion preference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when animations should collapse to minimal motion.
    #[must_use]
    pub const fn resolve(self, system_enabled: bool) -> bool {
        match self {
            Self::System => system_enabled,
            Self::Enabled => true,
            Self::Disabled => false,
        }
    }

    /// Returns `true` when reduced motion is currently active across the runtime.
    ///
    /// # Returns
    ///
    /// - `bool` - Active reduced-motion verdict.
    #[must_use]
    pub fn is_active() -> bool {
        Self::global().resolve(Self::system_preference())
    }
}

/// Default balanced spring preset (`SpringConfig::snappy()`).
impl Default for SpringConfig {
    /// Returns the default snappy UI spring configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `SpringConfig`.
    fn default() -> Self {
        Self::snappy()
    }
}

/// Curated spring physics presets for `SpringConfig`.
impl SpringConfig {
    /// Returns a gentle, lightly damped spring suitable for sheets, drawers, and card entrances.
    ///
    /// # Returns
    ///
    /// - `Self` - Gentle spring preset (`k=170, c=22, m=1`).
    #[must_use]
    pub const fn gentle() -> Self {
        Self {
            stiffness: 170.0,
            damping: 22.0,
            mass: 1.0,
            rest_delta: 0.001,
            rest_velocity: 0.01,
        }
    }

    /// Returns a crisp, responsive spring suitable for popovers, segmented pills, and modals.
    ///
    /// # Returns
    ///
    /// - `Self` - Snappy spring preset (`k=300, c=28, m=1`).
    #[must_use]
    pub const fn snappy() -> Self {
        Self {
            stiffness: 300.0,
            damping: 28.0,
            mass: 1.0,
            rest_delta: 0.001,
            rest_velocity: 0.01,
        }
    }

    /// Returns an expressive bouncy spring with deliberate overshoot for playful micro-interactions.
    ///
    /// # Returns
    ///
    /// - `Self` - Bouncy spring preset (`k=260, c=15, m=1`).
    #[must_use]
    pub const fn bouncy() -> Self {
        Self {
            stiffness: 260.0,
            damping: 15.0,
            mass: 1.0,
            rest_delta: 0.001,
            rest_velocity: 0.01,
        }
    }

    /// Returns a high-stiffness critically damped spring for tight pointer-tracking UI controls.
    ///
    /// # Returns
    ///
    /// - `Self` - Stiff spring preset (`k=480, c=44, m=1`).
    #[must_use]
    pub const fn stiff() -> Self {
        Self {
            stiffness: 480.0,
            damping: 44.0,
            mass: 1.0,
            rest_delta: 0.001,
            rest_velocity: 0.01,
        }
    }
}

/// Sub-stepped harmonic oscillator integration and velocity-preserving retargeting for `SpringState`.
impl SpringState {
    /// Creates a spring resting at `initial` with `velocity = 0.0`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Initial scalar value and equilibrium target.
    /// - `SpringConfig` - Physical spring parameters.
    ///
    /// # Returns
    ///
    /// - `Self` - Resting `SpringState`.
    #[must_use]
    pub fn at(initial: f32, config: SpringConfig) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            config,
        }
    }

    /// Retargets the spring equilibrium to `new_target` while preserving instantaneous `velocity`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable spring state.
    /// - `f32` - Replacement equilibrium target.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable spring state for chaining.
    pub fn retarget(&mut self, new_target: f32) -> &mut Self {
        self.set_target(new_target)
    }

    /// Applies an instantaneous velocity impulse (for gesture fling handoff).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable spring state.
    /// - `f32` - Velocity delta in units per second.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable spring state for chaining.
    pub fn add_velocity(&mut self, delta_v: f32) -> &mut Self {
        let next_v: f32 = self.get_velocity() + delta_v;
        self.set_velocity(next_v)
    }

    /// Advances the spring by `dt_secs` using the runtime `ReducedMotion::is_active()` policy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable spring state.
    /// - `f32` - Frame elapsed time in seconds.
    ///
    /// # Returns
    ///
    /// - `f32` - Updated spring scalar value.
    pub fn step(&mut self, dt_secs: f32) -> f32 {
        self.step_with_motion(dt_secs, ReducedMotion::is_active())
    }

    /// Advances the spring by `dt_secs` using fixed `<= 2ms` sub-steps for unconditional 60–480Hz stability, snapping immediately when `reduced_motion` is `true`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable spring state.
    /// - `f32` - Frame elapsed time in seconds.
    /// - `bool` - When `true`, snaps immediately to `target` with zero velocity.
    ///
    /// # Returns
    ///
    /// - `f32` - Updated spring scalar value.
    pub fn step_with_motion(&mut self, dt_secs: f32, reduced_motion: bool) -> f32 {
        let target: f32 = self.get_target();
        if reduced_motion {
            let _: &mut Self = self.set_value(target);
            let _: &mut Self = self.set_velocity(0.0);
            return target;
        }
        let clamped_dt: f32 = dt_secs.clamp(0.0, SPRING_MAX_DT_SECS);
        if clamped_dt <= 0.0 || self.is_settled() {
            return self.get_value();
        }
        let cfg: SpringConfig = self.get_config();
        let k: f32 = cfg.get_stiffness().max(1.0);
        let c: f32 = cfg.get_damping().max(0.1);
        let m: f32 = cfg.get_mass().max(0.05);
        let steps: usize = ((clamped_dt / SPRING_MAX_SUBSTEP_SECS).ceil() as usize).max(1);
        let h: f32 = clamped_dt / (steps as f32);
        let mut x: f32 = self.get_value();
        let mut v: f32 = self.get_velocity();
        for _ in 0..steps {
            let force: f32 = -k * (x - target) - c * v;
            let accel: f32 = force / m;
            v += accel * h;
            x += v * h;
        }
        if (x - target).abs() <= cfg.get_rest_delta().max(1.0e-5)
            && v.abs() <= cfg.get_rest_velocity().max(1.0e-4)
        {
            x = target;
            v = 0.0;
        }
        let _: &mut Self = self.set_value(x);
        let _: &mut Self = self.set_velocity(v);
        x
    }

    /// Returns `true` when position and velocity are both within configured rest thresholds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Spring state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the spring has settled at `target`.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        let cfg: SpringConfig = self.get_config();
        (self.get_value() - self.get_target()).abs() <= cfg.get_rest_delta().max(1.0e-5)
            && self.get_velocity().abs() <= cfg.get_rest_velocity().max(1.0e-4)
    }
}

/// Multi-stop eased keyframe sampling and playback control for `KeyframeTrack`.
impl KeyframeTrack {
    /// Creates a `KeyframeTrack` from `stops`, clamping offsets into `[0.0, 1.0]` and sorting monotonically.
    ///
    /// # Arguments
    ///
    /// - `Vec<KeyframeStop>` - Ordered or unordered keyframe stops.
    /// - `f32` - Single-cycle duration in seconds (clamped to `>= 0.001`).
    /// - `KeyframeRepeat` - Repetition mode (`Once`, `Loop`, or `PingPong`).
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized `KeyframeTrack`.
    #[must_use]
    pub fn from_stops(
        mut stops: Vec<KeyframeStop>,
        duration_secs: f32,
        repeat: KeyframeRepeat,
    ) -> Self {
        for stop in stops.iter_mut() {
            let clamped: f32 = stop.get_offset().clamp(0.0, 1.0);
            let _: &mut KeyframeStop = stop.set_offset(clamped);
        }
        stops.sort_by(|lhs: &KeyframeStop, rhs: &KeyframeStop| {
            lhs.get_offset().total_cmp(&rhs.get_offset())
        });
        Self {
            stops,
            duration: duration_secs.max(0.001),
            repeat,
            elapsed: 0.0,
        }
    }

    /// Advances playback time by `dt_secs` and returns the sampled value using `ReducedMotion::is_active()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable keyframe track.
    /// - `f32` - Frame elapsed time in seconds.
    ///
    /// # Returns
    ///
    /// - `f32` - Sampled scalar value.
    pub fn advance(&mut self, dt_secs: f32) -> f32 {
        self.advance_with_motion(dt_secs, ReducedMotion::is_active())
    }

    /// Advances playback time by `dt_secs` and returns the sampled value with explicit reduced-motion control.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable keyframe track.
    /// - `f32` - Frame elapsed time in seconds.
    /// - `bool` - When `true`, returns the terminal stop immediately.
    ///
    /// # Returns
    ///
    /// - `f32` - Sampled scalar value.
    pub fn advance_with_motion(&mut self, dt_secs: f32, reduced_motion: bool) -> f32 {
        let clamped_dt: f32 = dt_secs.clamp(0.0, SPRING_MAX_DT_SECS);
        let next_elapsed: f32 = self.get_elapsed() + clamped_dt;
        let _: &mut Self = self.set_elapsed(next_elapsed);
        self.sample_with_motion(reduced_motion)
    }

    /// Evaluates the track at its current `elapsed` time respecting `ReducedMotion::is_active()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Keyframe track reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Sampled scalar value (`0.0` when empty).
    #[must_use]
    pub fn sample(&self) -> f32 {
        self.sample_with_motion(ReducedMotion::is_active())
    }

    /// Evaluates the track at its current `elapsed` time with explicit reduced-motion control.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Keyframe track reference.
    /// - `bool` - When `true`, returns the terminal stop value immediately.
    ///
    /// # Returns
    ///
    /// - `f32` - Sampled scalar value (`0.0` when empty).
    #[must_use]
    pub fn sample_with_motion(&self, reduced_motion: bool) -> f32 {
        let stops: &[KeyframeStop] = self.get_stops().as_slice();
        if stops.is_empty() {
            return 0.0;
        }
        if stops.len() == 1 || reduced_motion {
            return stops[stops.len() - 1].get_value();
        }
        let duration: f32 = self.get_duration().max(0.001);
        let raw_cycles: f32 = (self.get_elapsed() / duration).max(0.0);
        let phase: f32 = match self.get_repeat() {
            KeyframeRepeat::Once => raw_cycles.min(1.0),
            KeyframeRepeat::Loop => raw_cycles.fract(),
            KeyframeRepeat::PingPong => {
                let cycle_idx: u64 = raw_cycles.floor() as u64;
                let frac: f32 = raw_cycles.fract();
                if cycle_idx.is_multiple_of(2) {
                    frac
                } else {
                    1.0 - frac
                }
            }
        };
        if phase <= stops[0].get_offset() {
            return stops[0].get_value();
        }
        let last_idx: usize = stops.len() - 1;
        if phase >= stops[last_idx].get_offset() {
            return stops[last_idx].get_value();
        }
        for idx in 0..last_idx {
            let cur: KeyframeStop = stops[idx];
            let next: KeyframeStop = stops[idx + 1];
            if phase >= cur.get_offset() && phase <= next.get_offset() {
                let span: f32 = (next.get_offset() - cur.get_offset()).max(1.0e-5);
                let local_t: f32 = ((phase - cur.get_offset()) / span).clamp(0.0, 1.0);
                let eased: f32 = cur.get_easing().eval(local_t);
                return cur.get_value() + (next.get_value() - cur.get_value()) * eased;
            }
        }
        stops[last_idx].get_value()
    }

    /// Returns `true` when playback has finished (always `false` for `Loop`/`PingPong` unless reduced motion is active).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Keyframe track reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the track has completed.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        if ReducedMotion::is_active() {
            return true;
        }
        matches!(self.get_repeat(), KeyframeRepeat::Once)
            && self.get_elapsed() >= self.get_duration()
    }

    /// Resets playback elapsed time back to `0.0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable keyframe track.
    pub fn reset(&mut self) {
        let _: &mut Self = self.set_elapsed(0.0);
    }
}

/// Capture and zero-relayout invert-play helpers for `FlipSnapshot`.
impl FlipSnapshot {
    /// Captures the pre-layout border-box rectangles of `nodes` from `tree`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree prior to layout mutation.
    /// - `&[NodeId]` - Candidate node handles to track across layout reflow.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-layout FLIP geometry snapshot.
    #[must_use]
    pub fn capture(tree: &SceneTree, nodes: &[NodeId]) -> Self {
        let mut entries: Vec<(NodeId, Rect)> = Vec::with_capacity(nodes.len());
        for &node_id in nodes {
            if let Some(node) = tree.get_node(node_id) {
                entries.push((node_id, node.get_layout_box().get_bounds()));
            }
        }
        Self { entries }
    }

    /// Returns the number of captured node rectangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - FLIP snapshot reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of captured entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_entries().len()
    }

    /// Returns `true` when no nodes were captured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - FLIP snapshot reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `entries` is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_entries().is_empty()
    }

    /// Compares captured pre-layout rectangles against current post-layout bounds and launches zero-relayout `NodeTransition`s for moved nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pre-layout FLIP snapshot.
    /// - `&mut SceneTree` - Post-layout retained scene tree.
    /// - `f32` - Transition duration in seconds.
    /// - `Easing` - Easing curve applied to the invert-play motion.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of moved nodes animated.
    pub fn play(&self, tree: &mut SceneTree, duration_secs: f32, easing: Easing) -> usize {
        self.play_with_motion(tree, duration_secs, easing, ReducedMotion::is_active())
    }

    /// Compares captured pre-layout rectangles against post-layout bounds with explicit reduced-motion control.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pre-layout FLIP snapshot.
    /// - `&mut SceneTree` - Post-layout retained scene tree.
    /// - `f32` - Transition duration in seconds.
    /// - `Easing` - Easing curve applied to the invert-play motion.
    /// - `bool` - When `true`, skips launching spatial FLIP transitions and returns `0`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of moved nodes animated.
    pub fn play_with_motion(
        &self,
        tree: &mut SceneTree,
        duration_secs: f32,
        easing: Easing,
        reduced_motion: bool,
    ) -> usize {
        if reduced_motion {
            return 0;
        }
        let mut animated: usize = 0;
        for &(node_id, old_rect) in self.get_entries() {
            let Some(new_rect) = tree
                .get_node(node_id)
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
            else {
                continue;
            };
            let dx: f32 = old_rect.get_x() - new_rect.get_x();
            let dy: f32 = old_rect.get_y() - new_rect.get_y();
            if dx.abs() < FLIP_MIN_DELTA_PX && dy.abs() < FLIP_MIN_DELTA_PX {
                continue;
            }
            let mut transition: NodeTransition = NodeTransition::for_node(node_id)
                .with_duration(duration_secs)
                .with_offset(Point::new(dx, dy), Point::new(0.0, 0.0));
            let _: &mut NodeTransition = transition.set_easing(easing);
            tree.start_transition(transition);
            animated += 1;
        }
        animated
    }
}
