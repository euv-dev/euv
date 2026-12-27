use super::*;

/// Zero-allocation 256-bit keyboard state operations for `KeyBitset`.
impl KeyBitset {
    /// Maps a `KeyCode` into a deterministic bit index in `0..256`.
    ///
    /// # Arguments
    ///
    /// - `KeyCode` - Keyboard key code to encode.
    ///
    /// # Returns
    ///
    /// - `usize` - Bit index in `0..256`.
    #[inline(always)]
    #[must_use]
    pub const fn key_bit_index(key: KeyCode) -> usize {
        match key {
            KeyCode::Unknown => 0,
            KeyCode::Enter => 1,
            KeyCode::Escape => 2,
            KeyCode::Back => 3,
            KeyCode::Tab => 4,
            KeyCode::Backspace => 5,
            KeyCode::Delete => 6,
            KeyCode::Space => 7,
            KeyCode::ArrowUp => 8,
            KeyCode::ArrowDown => 9,
            KeyCode::ArrowLeft => 10,
            KeyCode::ArrowRight => 11,
            KeyCode::Home => 12,
            KeyCode::End => 13,
            KeyCode::PageUp => 14,
            KeyCode::PageDown => 15,
            KeyCode::F1 => 16,
            KeyCode::F2 => 17,
            KeyCode::F3 => 18,
            KeyCode::F4 => 19,
            KeyCode::F5 => 20,
            KeyCode::F6 => 21,
            KeyCode::F7 => 22,
            KeyCode::F8 => 23,
            KeyCode::F9 => 24,
            KeyCode::F10 => 25,
            KeyCode::F11 => 26,
            KeyCode::F12 => 27,
            KeyCode::Insert => 28,
            KeyCode::CapsLock => 29,
            KeyCode::PrintScreen => 30,
            KeyCode::NumpadEnter => 31,
            KeyCode::Numpad0 => 224,
            KeyCode::Numpad1 => 225,
            KeyCode::Numpad2 => 226,
            KeyCode::Numpad3 => 227,
            KeyCode::Numpad4 => 228,
            KeyCode::Numpad5 => 229,
            KeyCode::Numpad6 => 230,
            KeyCode::Numpad7 => 231,
            KeyCode::Numpad8 => 232,
            KeyCode::Numpad9 => 233,
            KeyCode::NumpadAdd => 234,
            KeyCode::NumpadSubtract => 235,
            KeyCode::NumpadMultiply => 236,
            KeyCode::NumpadDivide => 237,
            KeyCode::NumpadDecimal => 238,
            KeyCode::MediaPlayPause => 239,
            KeyCode::MediaStop => 240,
            KeyCode::MediaNextTrack => 241,
            KeyCode::MediaPrevTrack => 242,
            KeyCode::VolumeUp => 243,
            KeyCode::VolumeDown => 244,
            KeyCode::VolumeMute => 245,
            KeyCode::Character(ch) => {
                let code: u32 = ch as u32;
                if code < 128 {
                    32 + (code as usize)
                } else {
                    160 + ((code as usize) % 64)
                }
            }
        }
    }

    /// Clears all recorded key bits in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable key bitset.
    #[inline(always)]
    pub fn clear(&mut self) {
        self.set_words([0; 4]);
    }

    /// Returns `true` when zero key bits are set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Key bitset reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[inline(always)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let width_val: [u64; 4] = self.get_words();
        let lo: u64 = width_val[0] | width_val[1];
        let hi: u64 = width_val[2] | width_val[3];
        (lo | hi) == 0
    }

    /// Sets the bit for `key`, returning `true` if the bit transitioned from `0` to `1`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable key bitset.
    /// - `KeyCode` - Key code to mark set.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `key` was not already set.
    #[inline(always)]
    pub fn insert(&mut self, key: KeyCode) -> bool {
        let idx: usize = Self::key_bit_index(key);
        let word_idx: usize = idx >> 6;
        let bit_mask: u64 = 1_u64 << (idx & 63);
        let mut width_val: [u64; 4] = self.get_words();
        let was_set: bool = (width_val[word_idx] & bit_mask) != 0;
        width_val[word_idx] |= bit_mask;
        self.set_words(width_val);
        !was_set
    }

    /// Clears the bit for `key`, returning `true` if the bit transitioned from `1` to `0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable key bitset.
    /// - `&KeyCode` - Key code to clear.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `key` was previously set.
    #[inline(always)]
    pub fn remove(&mut self, key: &KeyCode) -> bool {
        let idx: usize = Self::key_bit_index(*key);
        let word_idx: usize = idx >> 6;
        let bit_mask: u64 = 1_u64 << (idx & 63);
        let mut width_val: [u64; 4] = self.get_words();
        let was_set: bool = (width_val[word_idx] & bit_mask) != 0;
        width_val[word_idx] &= !bit_mask;
        self.set_words(width_val);
        was_set
    }

    /// Returns `true` when the bit for `key` is set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Key bitset reference.
    /// - `&KeyCode` - Key code to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if set.
    #[inline(always)]
    #[must_use]
    pub fn contains(&self, key: &KeyCode) -> bool {
        let idx: usize = Self::key_bit_index(*key);
        let word_idx: usize = idx >> 6;
        let bit_mask: u64 = 1_u64 << (idx & 63);
        (self.get_words()[word_idx] & bit_mask) != 0
    }
}

/// Zero-allocation 16-bit pointer button operations for `ButtonBitset`.
impl ButtonBitset {
    /// Maps a `PointerButton` into a deterministic bit mask in `u16`.
    ///
    /// # Arguments
    ///
    /// - `PointerButton` - Pointer button to encode.
    ///
    /// # Returns
    ///
    /// - `u16` - Single-bit mask for the button.
    #[inline(always)]
    #[must_use]
    pub const fn button_mask(button: PointerButton) -> u16 {
        match button {
            PointerButton::Primary => 1_u16 << 0,
            PointerButton::Secondary => 1_u16 << 1,
            PointerButton::Auxiliary => 1_u16 << 2,
        }
    }

    /// Clears all recorded button bits in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable button bitset.
    #[inline(always)]
    pub fn clear(&mut self) {
        self.set_mask(0);
    }

    /// Returns `true` when zero button bits are set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Button bitset reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[inline(always)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_mask() == 0
    }

    /// Sets the bit for `button`, returning `true` if the bit transitioned from `0` to `1`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable button bitset.
    /// - `PointerButton` - Button to mark set.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `button` was not already set.
    #[inline(always)]
    pub fn insert(&mut self, button: PointerButton) -> bool {
        let bit: u16 = Self::button_mask(button);
        let cur: u16 = self.get_mask();
        let was_set: bool = (cur & bit) != 0;
        self.set_mask(cur | bit);
        !was_set
    }

    /// Clears the bit for `button`, returning `true` if the bit transitioned from `1` to `0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable button bitset.
    /// - `&PointerButton` - Button to clear.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `button` was previously set.
    #[inline(always)]
    pub fn remove(&mut self, button: &PointerButton) -> bool {
        let bit: u16 = Self::button_mask(*button);
        let cur: u16 = self.get_mask();
        let was_set: bool = (cur & bit) != 0;
        self.set_mask(cur & !bit);
        was_set
    }

    /// Returns `true` when the bit for `button` is set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Button bitset reference.
    /// - `&PointerButton` - Button to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if set.
    #[inline(always)]
    #[must_use]
    pub fn contains(&self, button: &PointerButton) -> bool {
        (self.get_mask() & Self::button_mask(*button)) != 0
    }
}

/// Per-frame input ingestion and real-time polling helpers for `InputState`.
impl InputState {
    /// Clears transient per-frame edge states (`just_pressed`, `just_released`, deltas) after a frame step.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn begin_frame(&mut self) {
        self.get_mut_keys_just_pressed().clear();
        self.get_mut_keys_just_released().clear();
        self.get_mut_buttons_just_pressed().clear();
        self.get_mut_buttons_just_released().clear();
        self.set_pointer_delta(Point::new(0.0, 0.0));
        self.set_raw_pointer_delta(Point::new(0.0, 0.0));
        self.set_scroll_delta(Point::new(0.0, 0.0));
    }

    /// Returns a zero-allocation `Copy` snapshot containing held keys/buttons and axes with all transient edge events cleared.
    ///
    /// Used when executing subsequent fixed-timestep substeps so press/release edges are consumed exactly once.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `Self` - Edge-cleared input snapshot preserving held state.
    #[must_use]
    pub fn without_edges(&self) -> Self {
        let mut copy: Self = *self;
        copy.begin_frame();
        copy
    }

    /// Returns `true` when any transient edge (`just_pressed`, `just_released`, pointer/scroll delta) is latched.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether pending edge events remain unconsumed.
    #[must_use]
    pub fn has_pending_edges(&self) -> bool {
        let key_edges: bool =
            !self.get_keys_just_pressed().is_empty() || !self.get_keys_just_released().is_empty();
        let btn_edges: bool = !self.get_buttons_just_pressed().is_empty()
            || !self.get_buttons_just_released().is_empty();
        let p_delta: Point = self.get_pointer_delta();
        let r_delta: Point = self.get_raw_pointer_delta();
        let s_delta: Point = self.get_scroll_delta();
        let motion_edges: bool = p_delta.get_x() != 0.0
            || p_delta.get_y() != 0.0
            || r_delta.get_x() != 0.0
            || r_delta.get_y() != 0.0
            || s_delta.get_x() != 0.0
            || s_delta.get_y() != 0.0;
        if key_edges || btn_edges {
            true
        } else {
            motion_edges
        }
    }

    /// Updates continuous and edge-triggered states from a platform `WindowEvent`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `&WindowEvent` - Incoming OS or test event.
    pub fn ingest(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::KeyDown(_, key) => {
                self.set_modifiers(key.get_modifiers());
                let code: KeyCode = key.get_code();
                if self.get_mut_keys_down().insert(code) {
                    let _: bool = self.get_mut_keys_just_pressed().insert(code);
                }
            }
            WindowEvent::KeyUp(_, key) => {
                self.set_modifiers(key.get_modifiers());
                let code: KeyCode = key.get_code();
                if self.get_mut_keys_down().remove(&code) {
                    let _: bool = self.get_mut_keys_just_released().insert(code);
                }
            }
            WindowEvent::PointerMove(_, ptr) => {
                self.set_modifiers(ptr.get_modifiers());
                let next: Point = ptr.get_position();
                let next_valid: bool = next.get_x().is_finite() && next.get_y().is_finite();
                if let Some(raw) = ptr.get_raw_delta()
                    && raw.get_x().is_finite()
                    && raw.get_y().is_finite()
                {
                    let cur_raw: Point = self.get_raw_pointer_delta();
                    self.set_raw_pointer_delta(Point::new(
                        cur_raw.get_x() + raw.get_x(),
                        cur_raw.get_y() + raw.get_y(),
                    ));
                    let delta: Point = self.get_pointer_delta();
                    self.set_pointer_delta(Point::new(
                        delta.get_x() + raw.get_x(),
                        delta.get_y() + raw.get_y(),
                    ));
                    if next_valid {
                        self.set_pointer_position(next);
                    }
                } else if next_valid {
                    if !self.get_pointer_locked() {
                        let prev: Point = self.get_pointer_position();
                        let delta: Point = self.get_pointer_delta();
                        self.set_pointer_delta(Point::new(
                            delta.get_x() + (next.get_x() - prev.get_x()),
                            delta.get_y() + (next.get_y() - prev.get_y()),
                        ));
                    }
                    self.set_pointer_position(next);
                }
            }
            WindowEvent::PointerDown(_, ptr) => {
                self.set_modifiers(ptr.get_modifiers());
                let next: Point = ptr.get_position();
                if next.get_x().is_finite() && next.get_y().is_finite() {
                    self.set_pointer_position(next);
                }
                let point_coords: PointerButton = ptr.get_button();
                if self.get_mut_buttons_down().insert(point_coords) {
                    let _: bool = self.get_mut_buttons_just_pressed().insert(point_coords);
                }
            }
            WindowEvent::PointerUp(_, ptr) => {
                self.set_modifiers(ptr.get_modifiers());
                let next: Point = ptr.get_position();
                if next.get_x().is_finite() && next.get_y().is_finite() {
                    self.set_pointer_position(next);
                }
                let cursor_point: PointerButton = ptr.get_button();
                if self.get_mut_buttons_down().remove(&cursor_point) {
                    let _: bool = self.get_mut_buttons_just_released().insert(cursor_point);
                }
                if self.get_buttons_down().is_empty() {
                    self.clear_virtual_stick();
                }
            }
            WindowEvent::PointerCancel(_, _) | WindowEvent::PointerLeave(_) => {
                self.get_mut_buttons_down().clear();
                self.clear_virtual_stick();
            }
            WindowEvent::PointerLockChanged(_, locked) => {
                self.set_pointer_locked(*locked);
                self.set_pointer_delta(Point::new(0.0, 0.0));
                self.set_raw_pointer_delta(Point::new(0.0, 0.0));
            }
            WindowEvent::Scroll(_, delta) => {
                if delta.get_x().is_finite() && delta.get_y().is_finite() {
                    let cur: Point = self.get_scroll_delta();
                    self.set_scroll_delta(Point::new(
                        cur.get_x() + delta.get_x(),
                        cur.get_y() + delta.get_y(),
                    ));
                }
            }
            WindowEvent::Focused(_, false) => {
                self.get_mut_keys_down().clear();
                self.get_mut_buttons_down().clear();
                self.set_pointer_delta(Point::new(0.0, 0.0));
                self.set_raw_pointer_delta(Point::new(0.0, 0.0));
                self.set_pointer_locked(false);
                self.set_scroll_delta(Point::new(0.0, 0.0));
                self.clear_virtual_stick();
                self.set_virtual_fire(false);
                self.set_virtual_dash(false);
                self.set_virtual_boost(false);
                self.set_virtual_drift(false);
                self.set_modifiers(Modifiers::default());
            }
            WindowEvent::Gamepad(_, gp_event) => match gp_event {
                GamepadEvent::Disconnected { .. } => {
                    self.clear_virtual_stick();
                    self.set_virtual_fire(false);
                    self.set_virtual_dash(false);
                    self.set_virtual_boost(false);
                    self.set_virtual_drift(false);
                }
                GamepadEvent::Axis { axis, value, .. } => {
                    let clamped: f32 = if value.is_finite() {
                        value.clamp(-1.0, 1.0)
                    } else {
                        0.0
                    };
                    let deadzoned: f32 = if clamped.abs() < 0.08 { 0.0 } else { clamped };
                    let cur: Point = self.get_virtual_axis();
                    match axis {
                        GamepadAxis::LeftStickX => {
                            self.set_virtual_axis(Point::new(deadzoned, cur.get_y()));
                        }
                        GamepadAxis::LeftStickY => {
                            self.set_virtual_axis(Point::new(cur.get_x(), deadzoned));
                        }
                        GamepadAxis::RightTrigger => {
                            self.set_virtual_boost(clamped > 0.35);
                        }
                        GamepadAxis::LeftTrigger => {
                            self.set_virtual_drift(clamped > 0.35);
                        }
                        GamepadAxis::RightStickX | GamepadAxis::RightStickY => {}
                    }
                }
                GamepadEvent::Button {
                    button, pressed, ..
                } => match button {
                    GamepadButton::South => {
                        self.set_virtual_fire(*pressed);
                    }
                    GamepadButton::East => {
                        self.set_virtual_dash(*pressed);
                    }
                    GamepadButton::RightTrigger | GamepadButton::RightBumper => {
                        self.set_virtual_boost(*pressed);
                    }
                    GamepadButton::LeftTrigger | GamepadButton::LeftBumper => {
                        self.set_virtual_drift(*pressed);
                    }
                    GamepadButton::DPadUp
                    | GamepadButton::DPadDown
                    | GamepadButton::DPadLeft
                    | GamepadButton::DPadRight => {
                        let mapped: KeyCode = match button {
                            GamepadButton::DPadUp => KeyCode::ArrowUp,
                            GamepadButton::DPadDown => KeyCode::ArrowDown,
                            GamepadButton::DPadLeft => KeyCode::ArrowLeft,
                            _ => KeyCode::ArrowRight,
                        };
                        if *pressed {
                            if self.get_mut_keys_down().insert(mapped) {
                                let _: bool = self.get_mut_keys_just_pressed().insert(mapped);
                            }
                        } else if self.get_mut_keys_down().remove(&mapped) {
                            let _: bool = self.get_mut_keys_just_released().insert(mapped);
                        }
                    }
                    _ => {}
                },
                GamepadEvent::Connected { .. } => {}
            },
            _ => {}
        }
    }

    /// Returns `true` while `key` is held down.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `KeyCode` - Key to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the key is held.
    #[inline(always)]
    #[must_use]
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.get_keys_down().contains(&key)
    }

    /// Returns `true` if `key` transitioned from up to down during the current frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `KeyCode` - Key to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the key was just pressed.
    #[inline(always)]
    #[must_use]
    pub fn is_key_just_pressed(&self, key: KeyCode) -> bool {
        self.get_keys_just_pressed().contains(&key)
    }

    /// Returns `true` if `key` transitioned from down to up during the current frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `KeyCode` - Key to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the key was just released.
    #[inline(always)]
    #[must_use]
    pub fn is_key_just_released(&self, key: KeyCode) -> bool {
        self.get_keys_just_released().contains(&key)
    }

    /// Returns `true` while pointer `button` is held down.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `PointerButton` - Button to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the button is held.
    #[inline(always)]
    #[must_use]
    pub fn is_button_down(&self, button: PointerButton) -> bool {
        self.get_buttons_down().contains(&button)
    }

    /// Returns `true` if pointer `button` transitioned from up to down during the current frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `PointerButton` - Button to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the button was just pressed.
    #[inline(always)]
    #[must_use]
    pub fn is_button_just_pressed(&self, button: PointerButton) -> bool {
        self.get_buttons_just_pressed().contains(&button)
    }

    /// Returns `true` if pointer `button` transitioned from down to up during the current frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `PointerButton` - Button to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the button was just released.
    #[inline(always)]
    #[must_use]
    pub fn is_button_just_released(&self, button: PointerButton) -> bool {
        self.get_buttons_just_released().contains(&button)
    }

    /// Computes a normalized `-1.0..=1.0` movement axis from negative and positive key bindings.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Input state reference.
    /// - `KeyCode` - Negative direction key.
    /// - `KeyCode` - Positive direction key.
    ///
    /// # Returns
    ///
    /// - `f32` - Axis value in `{-1.0, 0.0, 1.0}`.
    #[must_use]
    pub fn axis(&self, negative: KeyCode, positive: KeyCode) -> f32 {
        let mut value: f32 = 0.0;
        if self.is_key_down(negative) {
            value -= 1.0;
        }
        if self.is_key_down(positive) {
            value += 1.0;
        }
        value
    }

    /// Sets the normalized analog virtual stick vector `(dx, dy)` for mobile touch joysticks or gamepads.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    /// - `f32` - Horizontal axis in `[-1.0, 1.0]`.
    /// - `f32` - Vertical axis in `[-1.0, 1.0]`.
    pub fn set_virtual_stick(&mut self, dx: f32, dy: f32) {
        let sx: f32 = if dx.is_finite() {
            dx.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let sy: f32 = if dy.is_finite() {
            dy.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        self.set_virtual_axis(Point::new(sx, sy));
    }

    /// Resets the virtual analog stick to neutral `(0.0, 0.0)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable input state.
    pub fn clear_virtual_stick(&mut self) {
        self.set_virtual_axis(Point::new(0.0, 0.0));
    }
}

/// Default arcade action map binding WASD + Arrows, Space/Click fire, Shift/E dash, and P/Esc pause.
impl Default for ActionMap {
    /// Creates an `ActionMap` pre-populated with standard desktop/web arcade controls.
    ///
    /// # Returns
    ///
    /// - `Self` - Standard arcade action map.
    fn default() -> Self {
        let mut map: Self = Self {
            key_bindings: HashMap::new(),
            button_bindings: HashMap::new(),
        };
        map.bind_key(GameAction::MoveLeft, KeyCode::ArrowLeft);
        map.bind_key(GameAction::MoveLeft, KeyCode::Character('a'));
        map.bind_key(GameAction::MoveLeft, KeyCode::Character('A'));
        map.bind_key(GameAction::MoveRight, KeyCode::ArrowRight);
        map.bind_key(GameAction::MoveRight, KeyCode::Character('d'));
        map.bind_key(GameAction::MoveRight, KeyCode::Character('D'));
        map.bind_key(GameAction::MoveUp, KeyCode::ArrowUp);
        map.bind_key(GameAction::MoveUp, KeyCode::Character('w'));
        map.bind_key(GameAction::MoveUp, KeyCode::Character('W'));
        map.bind_key(GameAction::MoveDown, KeyCode::ArrowDown);
        map.bind_key(GameAction::MoveDown, KeyCode::Character('s'));
        map.bind_key(GameAction::MoveDown, KeyCode::Character('S'));
        map.bind_key(GameAction::Fire, KeyCode::Space);
        map.bind_key(GameAction::Fire, KeyCode::Character('j'));
        map.bind_button(GameAction::Fire, PointerButton::Primary);
        map.bind_key(GameAction::Dash, KeyCode::Character('e'));
        map.bind_key(GameAction::Dash, KeyCode::Character('E'));
        map.bind_key(GameAction::Drift, KeyCode::Space);
        map.bind_key(GameAction::Jump, KeyCode::Space);
        map.bind_key(GameAction::Pause, KeyCode::Escape);
        map.bind_key(GameAction::Pause, KeyCode::Character('p'));
        map.bind_key(GameAction::ActionAlt, KeyCode::Character('r'));
        map.bind_key(GameAction::ActionAlt, KeyCode::Character('R'));
        map
    }
}

/// Binding registration and real-time input queries for `ActionMap`.
impl ActionMap {
    /// Binds a `KeyCode` to `action`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable action map.
    /// - `GameAction` - Semantic game action.
    /// - `KeyCode` - Keyboard key to bind.
    pub fn bind_key(&mut self, action: GameAction, key: KeyCode) {
        self.get_mut_key_bindings()
            .entry(action)
            .or_default()
            .push(key);
    }

    /// Binds a `PointerButton` to `action`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable action map.
    /// - `GameAction` - Semantic game action.
    /// - `PointerButton` - Mouse/touch button to bind.
    pub fn bind_button(&mut self, action: GameAction, button: PointerButton) {
        self.get_mut_button_bindings()
            .entry(action)
            .or_default()
            .push(button);
    }

    /// Returns `true` while any key or button bound to `action` is held in `input`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Action map reference.
    /// - `GameAction` - Action to query.
    /// - `&InputState` - Current polled input snapshot.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `action` is currently active.
    #[must_use]
    pub fn is_active(&self, action: GameAction, input: &InputState) -> bool {
        if action == GameAction::Fire && input.get_virtual_fire() {
            return true;
        }
        if action == GameAction::Dash && input.get_virtual_dash() {
            return true;
        }
        if action == GameAction::Boost
            && (input.get_virtual_boost() || input.get_modifiers().get_shift())
        {
            return true;
        }
        if action == GameAction::Drift && input.get_virtual_drift() {
            return true;
        }
        let key_hit: bool = self
            .get_key_bindings()
            .get(&action)
            .map(|keys: &Vec<KeyCode>| {
                keys.iter()
                    .copied()
                    .any(|entry_index: KeyCode| input.is_key_down(entry_index))
            })
            .unwrap_or(false);
        if key_hit {
            return true;
        }
        self.get_button_bindings()
            .get(&action)
            .map(|btns: &Vec<PointerButton>| {
                btns.iter()
                    .copied()
                    .any(|point_coords: PointerButton| input.is_button_down(point_coords))
            })
            .unwrap_or(false)
    }

    /// Returns `true` when any key bound to `action` transitioned down on this frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Action map reference.
    /// - `GameAction` - Action to query.
    /// - `&InputState` - Current polled input snapshot.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `action` was just triggered.
    #[must_use]
    pub fn is_just_pressed(&self, action: GameAction, input: &InputState) -> bool {
        self.get_key_bindings()
            .get(&action)
            .map(|keys: &Vec<KeyCode>| {
                keys.iter()
                    .copied()
                    .any(|entry_index: KeyCode| input.is_key_just_pressed(entry_index))
            })
            .unwrap_or(false)
    }

    /// Computes a normalized 2D movement vector `(dx, dy)` from directional action bindings.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Action map reference.
    /// - `&InputState` - Current polled input snapshot.
    ///
    /// # Returns
    ///
    /// - `Point` - Normalized movement vector with length `<= 1.0`.
    #[must_use]
    pub fn movement_vector(&self, input: &InputState) -> Point {
        let mut dx: f32 = input.get_virtual_axis().get_x();
        let mut dy: f32 = input.get_virtual_axis().get_y();
        if self.is_active(GameAction::MoveLeft, input) {
            dx -= 1.0;
        }
        if self.is_active(GameAction::MoveRight, input) {
            dx += 1.0;
        }
        if self.is_active(GameAction::MoveUp, input) {
            dy -= 1.0;
        }
        if self.is_active(GameAction::MoveDown, input) {
            dy += 1.0;
        }
        let len: f32 = (dx * dx + dy * dy).sqrt();
        if len > 1.0 {
            Point::new(dx / len, dy / len)
        } else {
            Point::new(dx, dy)
        }
    }
}
