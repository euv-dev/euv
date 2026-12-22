use super::*;

/// Orientation classification helpers for `ScreenOrientation`.
impl ScreenOrientation {
    /// Derives canonical `Portrait` or `Landscape` orientation from logical viewport dimensions.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical viewport width.
    /// - `f32` - Logical viewport height.
    ///
    /// # Returns
    ///
    /// - `Self` - `Landscape` when `width > height`, otherwise `Portrait`.
    #[must_use]
    pub fn from_size(width: f32, height: f32) -> Self {
        if width > height {
            Self::Landscape
        } else {
            Self::Portrait
        }
    }

    /// Returns `true` for any landscape orientation variant.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Orientation reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether orientation is horizontal.
    #[must_use]
    pub fn is_landscape(&self) -> bool {
        matches!(
            self,
            Self::Landscape | Self::LandscapeLeft | Self::LandscapeRight
        )
    }

    /// Returns `true` for any portrait orientation variant.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Orientation reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether orientation is vertical.
    #[must_use]
    pub fn is_portrait(&self) -> bool {
        matches!(self, Self::Portrait | Self::PortraitUpsideDown)
    }
}

/// Reachability helper methods for `NetworkStatus`.
impl NetworkStatus {
    /// Returns `true` when network connectivity is available (`Online`, `Wifi`, or `Cellular`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Network status reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the host has an active online route.
    #[must_use]
    pub fn is_online(&self) -> bool {
        matches!(self, Self::Online | Self::Wifi | Self::Cellular)
    }
}

/// Marker trait enabling `SystemEvent` forwarding over `EventBus` when desired.
impl CustomEvent for SystemEvent {}

/// Manual early unregistration for `SystemEventSubscription`.
impl SystemEventSubscription {
    /// Unregisters the associated system event listener immediately.
    ///
    /// # Arguments
    ///
    /// - `Self` - Subscription handle to cancel.
    pub fn unsubscribe(self) {
        let id: u64 = self.get_id();
        let _: Result<(), _> = SYSTEM_EVENT_HUB.try_with(|cell: &RefCell<SystemEventHub>| {
            if let Ok(mut hub) = cell.try_borrow_mut() {
                hub.unregister(id);
            }
        });
    }
}

/// Default upright portrait gravity sample for `DeviceMotionSample`.
impl Default for DeviceMotionSample {
    /// Creates an upright stationary `DeviceMotionSample` with `(0.0, 9.80665, 0.0)` screen gravity.
    ///
    /// # Returns
    ///
    /// - `Self` - Default upright device motion sample with `sensor_active == false`.
    fn default() -> Self {
        Self {
            gravity_x: 0.0,
            gravity_y: STANDARD_GRAVITY_MPS2,
            gravity_z: 0.0,
            linear_accel_x: 0.0,
            linear_accel_y: 0.0,
            linear_accel_z: 0.0,
            gyro_x: 0.0,
            gyro_y: 0.0,
            gyro_z: 0.0,
            pitch_rad: 0.0,
            roll_rad: 0.0,
            yaw_rad: 0.0,
            timestamp_ns: 0,
            sensor_active: false,
        }
    }
}

/// Physical coordinate, orientation, and sanitization helpers for `DeviceMotionSample`.
impl DeviceMotionSample {
    /// Constructs a sanitized screen-aligned `DeviceMotionSample` from grouped 3-axis gravity, linear acceleration, gyroscope, and attitude vectors.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Screen-aligned gravity `[gx, gy, gz]` in `m/s²`.
    /// - `[f32; 3]` - Screen-aligned linear shake acceleration `[lx, ly, lz]` in `m/s²`.
    /// - `[f32; 3]` - Screen-aligned angular velocity `[wx, wy, wz]` in `rad/s`.
    /// - `[f32; 3]` - Device attitude `[pitch_rad, roll_rad, yaw_rad]` in radians.
    /// - `u64` - Monotonic sensor timestamp in nanoseconds.
    /// - `bool` - Whether the sample comes from a live hardware sensor.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized 6-DOF device motion sample.
    #[must_use]
    pub fn from_vectors(
        gravity: [f32; 3],
        linear_accel: [f32; 3],
        gyro: [f32; 3],
        attitude: [f32; 3],
        timestamp_ns: u64,
        sensor_active: bool,
    ) -> Self {
        Self {
            gravity_x: gravity[0],
            gravity_y: gravity[1],
            gravity_z: gravity[2],
            linear_accel_x: linear_accel[0],
            linear_accel_y: linear_accel[1],
            linear_accel_z: linear_accel[2],
            gyro_x: gyro[0],
            gyro_y: gyro[1],
            gyro_z: gyro[2],
            pitch_rad: attitude[0],
            roll_rad: attitude[1],
            yaw_rad: attitude[2],
            timestamp_ns,
            sensor_active,
        }
        .sanitized()
    }

    /// Constructs a `DeviceMotionSample` from a screen-aligned gravity vector and derives `roll_rad` and `pitch_rad`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Screen-right gravity component in `m/s²`.
    /// - `f32` - Screen-down gravity component in `m/s²`.
    /// - `f32` - Out-of-screen gravity component in `m/s²`.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized sample with derived orientation angles.
    #[must_use]
    pub fn from_gravity(gx: f32, gy: f32, gz: f32) -> Self {
        let sgx: f32 = sanitize_motion_scalar(gx, MAX_SENSOR_ACCEL_MPS2, 0.0);
        let sgy: f32 = sanitize_motion_scalar(gy, MAX_SENSOR_ACCEL_MPS2, STANDARD_GRAVITY_MPS2);
        let sgz: f32 = sanitize_motion_scalar(gz, MAX_SENSOR_ACCEL_MPS2, 0.0);
        let roll_rad: f32 = sgx.atan2(sgy);
        let planar: f32 = sgx.hypot(sgy);
        let pitch_rad: f32 = (-sgz).atan2(planar);
        Self {
            gravity_x: sgx,
            gravity_y: sgy,
            gravity_z: sgz,
            linear_accel_x: 0.0,
            linear_accel_y: 0.0,
            linear_accel_z: 0.0,
            gyro_x: 0.0,
            gyro_y: 0.0,
            gyro_z: 0.0,
            pitch_rad,
            roll_rad,
            yaw_rad: 0.0,
            timestamp_ns: 0,
            sensor_active: false,
        }
    }

    /// Transforms natural-portrait device vectors (`+X` right, `+Y` up, `+Z` out-of-screen) by clockwise/CCW display rotation degrees (`0`, `90`, `180`, `270`) into screen-aligned `DeviceMotionSample` coordinates (`+x` right, `+y` down, `+z` out-of-screen).
    ///
    /// `gravity_dev` must point downward in device coordinates (e.g. `(0, -9.80665, 0)` when upright portrait).
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Gravity vector in natural device `(+X_right, +Y_up, +Z_out)` `m/s²`.
    /// - `[f32; 3]` - Linear acceleration in natural device `(+X_right, +Y_up, +Z_out)` `m/s²`.
    /// - `[f32; 3]` - Angular velocity in natural device `(+X_right, +Y_up, +Z_out)` `rad/s`.
    /// - `i32` - Display rotation angle in degrees (`0`, `90`, `180`, `270`, or `-90`).
    /// - `u64` - Monotonic timestamp in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized screen-aligned `DeviceMotionSample` marked `sensor_active = true`.
    #[must_use]
    pub fn from_device_axes(
        gravity_dev: [f32; 3],
        linear_dev: [f32; 3],
        gyro_dev: [f32; 3],
        screen_angle_deg: i32,
        timestamp_ns: u64,
    ) -> Self {
        let [sgx, sgy_up, sgz]: [f32; 3] =
            rotate_device_vec_to_screen_up(gravity_dev, screen_angle_deg);
        let [slx, sly_up, slz]: [f32; 3] =
            rotate_device_vec_to_screen_up(linear_dev, screen_angle_deg);
        let [swx, swy_up, swz]: [f32; 3] =
            rotate_device_vec_to_screen_up(gyro_dev, screen_angle_deg);
        let gx: f32 = sgx;
        let gy: f32 = -sgy_up;
        let gz: f32 = sgz;
        let lx: f32 = slx;
        let ly: f32 = -sly_up;
        let lz: f32 = slz;
        let roll_rad: f32 = gx.atan2(gy);
        let pitch_rad: f32 = (-gz).atan2(gx.hypot(gy));
        Self {
            gravity_x: gx,
            gravity_y: gy,
            gravity_z: gz,
            linear_accel_x: lx,
            linear_accel_y: ly,
            linear_accel_z: lz,
            gyro_x: swx,
            gyro_y: swy_up,
            gyro_z: swz,
            pitch_rad,
            roll_rad,
            yaw_rad: 0.0,
            timestamp_ns,
            sensor_active: true,
        }
        .sanitized()
    }

    /// Returns a sanitized copy with non-finite values replaced and extreme sensor spikes clamped safely.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raw device motion sample.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized finite sample.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let gx: f32 = sanitize_motion_scalar(self.get_gravity_x(), MAX_SENSOR_ACCEL_MPS2, 0.0);
        let gy: f32 = sanitize_motion_scalar(
            self.get_gravity_y(),
            MAX_SENSOR_ACCEL_MPS2,
            STANDARD_GRAVITY_MPS2,
        );
        let gz: f32 = sanitize_motion_scalar(self.get_gravity_z(), MAX_SENSOR_ACCEL_MPS2, 0.0);
        let lx: f32 = sanitize_motion_scalar(self.get_linear_accel_x(), MAX_SENSOR_ACCEL_MPS2, 0.0);
        let ly: f32 = sanitize_motion_scalar(self.get_linear_accel_y(), MAX_SENSOR_ACCEL_MPS2, 0.0);
        let lz: f32 = sanitize_motion_scalar(self.get_linear_accel_z(), MAX_SENSOR_ACCEL_MPS2, 0.0);
        let wx: f32 = sanitize_motion_scalar(self.get_gyro_x(), MAX_SENSOR_GYRO_RAD_S, 0.0);
        let wy: f32 = sanitize_motion_scalar(self.get_gyro_y(), MAX_SENSOR_GYRO_RAD_S, 0.0);
        let wz: f32 = sanitize_motion_scalar(self.get_gyro_z(), MAX_SENSOR_GYRO_RAD_S, 0.0);
        let pitch: f32 = sanitize_motion_scalar(self.get_pitch_rad(), TAU, 0.0);
        let roll: f32 = sanitize_motion_scalar(self.get_roll_rad(), TAU, 0.0);
        let yaw: f32 = sanitize_motion_scalar(self.get_yaw_rad(), TAU, 0.0);
        Self {
            gravity_x: gx,
            gravity_y: gy,
            gravity_z: gz,
            linear_accel_x: lx,
            linear_accel_y: ly,
            linear_accel_z: lz,
            gyro_x: wx,
            gyro_y: wy,
            gyro_z: wz,
            pitch_rad: pitch,
            roll_rad: roll,
            yaw_rad: yaw,
            timestamp_ns: self.get_timestamp_ns(),
            sensor_active: self.get_sensor_active(),
        }
    }

    /// Returns the in-screen gravity magnitude in `m/s²`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Device motion sample reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Magnitude `sqrt(gx² + gy² + gz²)`.
    #[must_use]
    pub fn gravity_magnitude(&self) -> f32 {
        let gx: f32 = self.get_gravity_x();
        let gy: f32 = self.get_gravity_y();
        let gz: f32 = self.get_gravity_z();
        (gx * gx + gy * gy + gz * gz).sqrt()
    }
}

/// Default active-foreground initial state for `SystemEventNormalizer`.
impl Default for SystemEventNormalizer {
    /// Creates a `SystemEventNormalizer` initialized in `AppState::Active` and visible.
    ///
    /// # Returns
    ///
    /// - `Self` - Default normalizer state machine.
    fn default() -> Self {
        Self {
            state: AppState::Active,
            visible: true,
            last_focused: None,
            last_resize: None,
            last_safe_area: None,
            last_orientation: None,
            last_theme: None,
            last_locale: None,
            last_keyboard: None,
            last_low_power: None,
            last_network: None,
            last_device_motion: None,
        }
    }
}

/// Canonical cross-platform lifecycle normalization and deduplication state machine.
impl SystemEventNormalizer {
    /// Returns the current canonical `AppState`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Normalizer reference.
    ///
    /// # Returns
    ///
    /// - `AppState` - Active normalized application state.
    #[must_use]
    pub fn state(&self) -> AppState {
        self.get_state()
    }

    /// Returns `true` when the active surface is currently visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Normalizer reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `Appear` is active without a subsequent `Disappear`.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.get_visible()
    }

    /// Normalizes a raw platform `SystemEvent`, deduplicating redundant notifications and synthesizing missing transition edges.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable normalizer state machine.
    /// - `SystemEvent` - Raw platform or synthetic system event.
    ///
    /// # Returns
    ///
    /// - `Vec<SystemEvent>` - Zero or more canonical events in strict cross-platform order.
    pub fn normalize(&mut self, event: SystemEvent) -> Vec<SystemEvent> {
        let (mut slots, count): ([Option<SystemEvent>; 4], usize) = self.normalize_stack(event);
        let mut out: Vec<SystemEvent> = Vec::with_capacity(count);
        for slot in slots.iter_mut().take(count) {
            if let Some(ev) = slot.take() {
                out.push(ev);
            }
        }
        out
    }

    /// Normalizes a raw platform `SystemEvent` into a fixed-size stack array with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable normalizer state machine.
    /// - `SystemEvent` - Raw platform or synthetic system event.
    ///
    /// # Returns
    ///
    /// - `([Option<SystemEvent>; 4], usize)` - Stack buffer of canonical events and populated count.
    pub(crate) fn normalize_stack(
        &mut self,
        event: SystemEvent,
    ) -> ([Option<SystemEvent>; 4], usize) {
        let mut out: [Option<SystemEvent>; 4] = [None, None, None, None];
        let mut count: usize = 0;
        if self.get_state() == AppState::Terminated {
            return (out, count);
        }
        let push_ev: &mut dyn FnMut(SystemEvent) = &mut |ev: SystemEvent| {
            if count < out.len() {
                out[count] = Some(ev);
                count += 1;
            }
        };
        match event {
            SystemEvent::Inactive => {
                if self.get_state() == AppState::Active {
                    self.set_state(AppState::Inactive);
                    push_ev(SystemEvent::Inactive);
                }
            }
            SystemEvent::Disappear => {
                if self.get_visible() {
                    if self.get_state() == AppState::Active {
                        self.set_state(AppState::Inactive);
                        push_ev(SystemEvent::Inactive);
                    }
                    self.set_visible(false);
                    push_ev(SystemEvent::Disappear);
                }
            }
            SystemEvent::Background => {
                if self.get_state() != AppState::Background {
                    if self.get_state() == AppState::Active {
                        self.set_state(AppState::Inactive);
                        push_ev(SystemEvent::Inactive);
                    }
                    if self.get_visible() {
                        self.set_visible(false);
                        push_ev(SystemEvent::Disappear);
                    }
                    self.set_state(AppState::Background);
                    push_ev(SystemEvent::Background);
                }
            }
            SystemEvent::Appear => {
                if !self.get_visible() {
                    self.set_visible(true);
                    if self.get_state() == AppState::Background {
                        self.set_state(AppState::Inactive);
                    }
                    push_ev(SystemEvent::Appear);
                }
            }
            SystemEvent::Foreground => {
                if self.get_state() != AppState::Active || !self.get_visible() {
                    if !self.get_visible() {
                        self.set_visible(true);
                        push_ev(SystemEvent::Appear);
                    }
                    self.set_state(AppState::Active);
                    push_ev(SystemEvent::Foreground);
                }
            }
            SystemEvent::Terminate => {
                if self.get_state() == AppState::Active {
                    push_ev(SystemEvent::Inactive);
                }
                if self.get_visible() {
                    self.set_visible(false);
                    push_ev(SystemEvent::Disappear);
                }
                self.set_state(AppState::Terminated);
                push_ev(SystemEvent::Terminate);
            }
            SystemEvent::FocusChanged(focused) => {
                let prev: Option<bool> = {
                    let Self { last_focused, .. } = self;
                    *last_focused
                };
                if prev != Some(focused) {
                    self.set_last_focused(Some(focused));
                    push_ev(SystemEvent::FocusChanged(focused));
                }
            }
            SystemEvent::Resize {
                width,
                height,
                scale_factor,
            } => {
                let width_val: f32 = width.max(1.0);
                let height_val: f32 = height.max(1.0);
                let source_val: f32 = if scale_factor.is_finite() {
                    scale_factor.clamp(0.5, 6.0)
                } else {
                    1.0
                };
                let prev: Option<(f32, f32, f32)> = {
                    let Self { last_resize, .. } = self;
                    *last_resize
                };
                let changed: bool = match prev {
                    Some((pw, ph, ps)) => {
                        (pw - width_val).abs() > RESIZE_DEDUP_EPSILON
                            || (ph - height_val).abs() > RESIZE_DEDUP_EPSILON
                            || (ps - source_val).abs() > RESIZE_DEDUP_EPSILON
                    }
                    None => true,
                };
                if changed {
                    self.set_last_resize(Some((width_val, height_val, source_val)));
                    push_ev(SystemEvent::Resize {
                        width: width_val,
                        height: height_val,
                        scale_factor: source_val,
                    });
                    let derived_orient: ScreenOrientation =
                        ScreenOrientation::from_size(width_val, height_val);
                    let prev_orient: Option<ScreenOrientation> = {
                        let Self {
                            last_orientation, ..
                        } = self;
                        *last_orientation
                    };
                    let orient_changed: bool = match prev_orient {
                        Some(po) => po.is_landscape() != derived_orient.is_landscape(),
                        None => false,
                    };
                    if prev_orient.is_none() {
                        self.set_last_orientation(Some(derived_orient));
                    } else if orient_changed {
                        self.set_last_orientation(Some(derived_orient));
                        push_ev(SystemEvent::OrientationChanged(derived_orient));
                    }
                }
            }
            SystemEvent::SafeAreaChanged(insets) => {
                let prev: Option<SafeAreaInsets> = {
                    let Self { last_safe_area, .. } = self;
                    *last_safe_area
                };
                if prev != Some(insets) {
                    self.set_last_safe_area(Some(insets));
                    push_ev(SystemEvent::SafeAreaChanged(insets));
                }
            }
            SystemEvent::OrientationChanged(orient) => {
                let prev: Option<ScreenOrientation> = {
                    let Self {
                        last_orientation, ..
                    } = self;
                    *last_orientation
                };
                if prev != Some(orient) {
                    self.set_last_orientation(Some(orient));
                    push_ev(SystemEvent::OrientationChanged(orient));
                }
            }
            SystemEvent::ThemeChanged(theme) => {
                let prev: Option<ThemeMode> = {
                    let Self { last_theme, .. } = self;
                    *last_theme
                };
                if prev != Some(theme) {
                    self.set_last_theme(Some(theme));
                    push_ev(SystemEvent::ThemeChanged(theme));
                }
            }
            SystemEvent::LocaleChanged(locale) => {
                let trimmed: String = locale.trim().to_string();
                if !trimmed.is_empty() {
                    let same: bool = {
                        let Self { last_locale, .. } = self;
                        last_locale.as_deref() == Some(trimmed.as_str())
                    };
                    if !same {
                        self.set_last_locale(Some(trimmed.clone()));
                        push_ev(SystemEvent::LocaleChanged(trimmed));
                    }
                }
            }
            SystemEvent::KeyboardVisibilityChanged { visible, height } => {
                let norm_h: f32 = if visible && height.is_finite() {
                    height.max(0.0)
                } else {
                    0.0
                };
                let prev: Option<(bool, f32)> = {
                    let Self { last_keyboard, .. } = self;
                    *last_keyboard
                };
                let changed: bool = match prev {
                    Some((pv, ph)) => {
                        pv != visible || (ph - norm_h).abs() > KEYBOARD_HEIGHT_EPSILON
                    }
                    None => true,
                };
                if changed {
                    self.set_last_keyboard(Some((visible, norm_h)));
                    push_ev(SystemEvent::KeyboardVisibilityChanged {
                        visible,
                        height: norm_h,
                    });
                }
            }
            SystemEvent::LowPowerModeChanged(enabled) => {
                let prev: Option<bool> = {
                    let Self { last_low_power, .. } = self;
                    *last_low_power
                };
                if prev != Some(enabled) {
                    self.set_last_low_power(Some(enabled));
                    push_ev(SystemEvent::LowPowerModeChanged(enabled));
                }
            }
            SystemEvent::NetworkStatusChanged(status) => {
                let prev: Option<NetworkStatus> = {
                    let Self { last_network, .. } = self;
                    *last_network
                };
                if prev != Some(status) {
                    self.set_last_network(Some(status));
                    push_ev(SystemEvent::NetworkStatusChanged(status));
                }
            }
            SystemEvent::MemoryWarning(pressure) => {
                push_ev(SystemEvent::MemoryWarning(pressure));
            }
            SystemEvent::BackPressed => {
                push_ev(SystemEvent::BackPressed);
            }
            SystemEvent::DeepLink(uri) => {
                if !uri.is_empty() {
                    push_ev(SystemEvent::DeepLink(uri));
                }
            }
            SystemEvent::ClipboardChanged => {
                push_ev(SystemEvent::ClipboardChanged);
            }
            SystemEvent::DeviceMotion(sample) => {
                let clean: DeviceMotionSample = sample.sanitized();
                self.set_last_device_motion(Some(clean));
                push_ev(SystemEvent::DeviceMotion(clean));
            }
            SystemEvent::A11yPreferencesChanged(prefs) => {
                push_ev(SystemEvent::A11yPreferencesChanged(prefs.sanitized()));
            }
            SystemEvent::A11yActionRequested(target, action) => {
                push_ev(SystemEvent::A11yActionRequested(target, action));
            }
        }
        (out, count)
    }
}

/// Scoped listener registration, unregistration, and snapshot dispatch for `SystemEventHub`.
impl SystemEventHub {
    /// Registers a listener callback owned by `owner_scope` and returns its unique identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable system event hub.
    /// - `Option<ScopeId>` - Enclosing reactive scope identifier, if any.
    /// - `SystemEventCallback` - Type-erased callback handle.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique listener identifier.
    pub(crate) fn register(
        &mut self,
        owner_scope: Option<ScopeId>,
        callback: SystemEventCallback,
    ) -> u64 {
        let Self { next_id, listeners } = self;
        *next_id = next_id.wrapping_add(1).max(1);
        let assigned: u64 = *next_id;
        listeners.push(SystemEventListener {
            id: assigned,
            owner_scope,
            callback,
        });
        assigned
    }

    /// Removes the listener matching `id`, if still present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable system event hub.
    /// - `u64` - Listener identifier to remove.
    pub(crate) fn unregister(&mut self, id: u64) {
        let Self { listeners, .. } = self;
        listeners.retain(|entry: &SystemEventListener| entry.id != id);
    }

    /// Removes all registered listeners and resets the identifier counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable system event hub.
    pub(crate) fn clear(&mut self) {
        let Self { next_id, listeners } = self;
        listeners.clear();
        *next_id = 0;
    }

    /// Clones callbacks for all non-frozen listeners so invocation happens outside any hub borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - System event hub reference.
    ///
    /// # Returns
    ///
    /// - `Vec<SystemEventCallback>` - Ordered active callbacks ready to execute.
    #[must_use]
    pub(crate) fn snapshot_active(&self) -> Vec<SystemEventCallback> {
        let Self { listeners, .. } = self;
        if listeners.is_empty() {
            return Vec::new();
        }
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                let mut out: Vec<SystemEventCallback> = Vec::with_capacity(listeners.len());
                for entry in listeners.iter() {
                    let is_frozen: bool = entry
                        .owner_scope
                        .map(|sid: ScopeId| runtime_ref.is_scope_effectively_frozen(sid))
                        .unwrap_or(false);
                    if !is_frozen {
                        out.push(Rc::clone(&entry.callback));
                    }
                }
                out
            },
            Vec::new(),
        )
    }

    /// Clones callbacks for listeners owned by any scope in `scopes` (or descendant scopes thereof).
    ///
    /// # Arguments
    ///
    /// - `&Self` - System event hub reference.
    /// - `&[ScopeId]` - Target subtree root scope identifiers.
    ///
    /// # Returns
    ///
    /// - `Vec<SystemEventCallback>` - Matching callbacks in registration order.
    #[must_use]
    pub(crate) fn snapshot_for_scopes(&self, scopes: &[ScopeId]) -> Vec<SystemEventCallback> {
        let Self { listeners, .. } = self;
        if listeners.is_empty() || scopes.is_empty() {
            return Vec::new();
        }
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                let mut out: Vec<SystemEventCallback> = Vec::new();
                for entry in listeners.iter() {
                    if let Some(owner) = entry.owner_scope
                        && scopes.iter().any(|root_scope: &ScopeId| {
                            runtime_ref.is_scope_in_subtree(owner, *root_scope)
                        })
                    {
                        out.push(Rc::clone(&entry.callback));
                    }
                }
                out
            },
            Vec::new(),
        )
    }
}

/// Static associated API wrappers on `SystemEventSubscription`.
impl SystemEventSubscription {
    /// Subscribes a scoped listener invoked for every normalized cross-platform `SystemEvent`.
    ///
    /// Automatically unregisters when the enclosing reactive `Scope` disposes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Handler closure receiving `&SystemEvent`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Copyable handle supporting optional early `.unsubscribe()`.
    pub fn on_system_event<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(&SystemEvent) + 'static,
    {
        on_system_event(handler)
    }

    /// Subscribes a scoped handler invoked when the application window or current routed page appears.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Appear`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_appear<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_appear(handler)
    }

    /// Subscribes a scoped handler invoked when the application window or current routed page disappears.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Disappear`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_disappear<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_disappear(handler)
    }

    /// Subscribes a scoped handler invoked when the application enters active foreground execution.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Foreground`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_foreground<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_foreground(handler)
    }

    /// Subscribes a scoped handler invoked when the application enters background execution.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Background`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_background<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_background(handler)
    }

    /// Subscribes a scoped handler invoked when the application transitions to inactive status.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Inactive`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_inactive<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_inactive(handler)
    }

    /// Subscribes a scoped handler invoked when the application is terminating gracefully.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::Terminate`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_terminate<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_terminate(handler)
    }

    /// Subscribes a scoped handler invoked whenever logical viewport size or DPI scale changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving `(width, height, scale_factor)`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_resize<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(f32, f32, f32) + 'static,
    {
        on_resize(handler)
    }

    /// Returns the reactive `Signal<AppState>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive application lifecycle state signal.
    #[must_use]
    pub fn use_app_state() -> Signal<AppState> {
        use_app_state()
    }

    /// Returns the reactive `Signal<ThemeMode>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<ThemeMode>` - Reactive OS light/dark theme signal.
    #[must_use]
    pub fn use_system_theme() -> Signal<ThemeMode> {
        use_system_theme()
    }

    /// Returns the reactive `Signal<NetworkStatus>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<NetworkStatus>` - Reactive network connectivity status signal.
    #[must_use]
    pub fn use_network_status() -> Signal<NetworkStatus> {
        use_network_status()
    }

    /// Returns the reactive `Signal<f32>` carrying current soft keyboard height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Reactive keyboard height signal (`0.0` when hidden).
    #[must_use]
    pub fn use_keyboard_height() -> Signal<f32> {
        use_keyboard_height()
    }

    /// Returns the reactive `Signal<SafeAreaInsets>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive display safe-area insets signal.
    #[must_use]
    pub fn use_safe_area() -> Signal<SafeAreaInsets> {
        use_safe_area()
    }

    /// Returns the reactive `Signal<DeviceMotionSample>` from the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Signal<DeviceMotionSample>` - Reactive screen-aligned 6-DOF device motion signal.
    #[must_use]
    pub fn use_device_motion() -> Signal<DeviceMotionSample> {
        use_device_motion()
    }

    /// Requests Web browser gyroscope/accelerometer permission (required by iOS Safari inside a user gesture) and attaches sensor listeners.
    ///
    /// On native targets this is a safe no-op returning `true` since hardware sensors are bridged directly via OS APIs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when browser permission was requested/granted or sensors are natively managed.
    #[must_use]
    pub fn request_web_motion_permission() -> bool {
        request_web_motion_permission()
    }
}

/// Extended static associated API wrappers on `SystemEventSubscription`.
impl SystemEventSubscription {
    /// Subscribes a scoped handler invoked whenever window focus changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving `true` on focus gain and `false` on focus loss.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_focus_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(bool) + 'static,
    {
        on_focus_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever safe-area insets change.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving updated `SafeAreaInsets`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_safe_area_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(SafeAreaInsets) + 'static,
    {
        on_safe_area_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever screen orientation changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving updated `ScreenOrientation`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_orientation_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(ScreenOrientation) + 'static,
    {
        on_orientation_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever host OS/browser light or dark theme changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving updated `ThemeMode`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_theme_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(ThemeMode) + 'static,
    {
        on_theme_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever host OS/browser preferred locale changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving the updated BCP-47 locale tag slice.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_locale_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        on_locale_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever soft keyboard visibility or height changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving `(visible, height_dp)`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_keyboard_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(bool, f32) + 'static,
    {
        on_keyboard_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever the OS signals memory pressure.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving `MemoryPressure`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_memory_warning<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(MemoryPressure) + 'static,
    {
        on_memory_warning(handler)
    }

    /// Subscribes a scoped handler invoked whenever OS battery saver / low-power mode toggles.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving `true` when low-power mode is enabled.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_low_power_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(bool) + 'static,
    {
        on_low_power_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever host network connectivity status changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving updated `NetworkStatus`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_network_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(NetworkStatus) + 'static,
    {
        on_network_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever a system back gesture or key press occurs.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::BackPressed`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_system_back<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_system_back(handler)
    }

    /// Subscribes a scoped handler invoked whenever the host OS delivers a deep link URI.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving the deep link URI slice.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_deep_link<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        on_deep_link(handler)
    }

    /// Subscribes a scoped handler invoked whenever the system clipboard changes.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Zero-argument callback invoked on `SystemEvent::ClipboardChanged`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_clipboard_change<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut() + 'static,
    {
        on_clipboard_change(handler)
    }

    /// Subscribes a scoped handler invoked whenever a 6-DOF gyroscope/accelerometer sample arrives.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Callback receiving the sanitized screen-aligned `DeviceMotionSample`.
    ///
    /// # Returns
    ///
    /// - `SystemEventSubscription` - Subscription handle auto-cleaned on `Scope` disposal.
    pub fn on_device_motion<CallbackFn>(handler: CallbackFn) -> SystemEventSubscription
    where
        CallbackFn: FnMut(DeviceMotionSample) + 'static,
    {
        on_device_motion(handler)
    }
}
