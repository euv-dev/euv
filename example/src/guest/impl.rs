use super::*;

/// Canonical default values for `ShowcaseHotSwapStateV1`.
impl Default for ShowcaseHotSwapStateV1 {
    /// Returns the default showcase hot-swap state matching initial boot signals.
    ///
    /// # Returns
    ///
    /// - `Self` - Default hot-swap state snapshot.
    fn default() -> Self {
        Self {
            schema_version: SHOWCASE_HOT_SWAP_SCHEMA_V1,
            route: GUEST_DEFAULT_ROUTE.to_string(),
            theme_scheme_idx: Self::scheme_index(DesignScheme::default()),
            theme_mode_pref: Self::mode_pref_to_u8(ThemeModePreference::System),
            locale: SHOWCASE_DEFAULT_LOCALE.to_string(),
            reactive_counter: GUEST_DEFAULT_REACTIVE_COUNTER,
            sibling_counter: 0,
            forms_username: GUEST_DEFAULT_USERNAME.to_string(),
            forms_bio: GUEST_DEFAULT_BIO.to_string(),
            forms_stepper: GUEST_DEFAULT_FORMS_STEPPER,
            list_scroll_y: GUEST_DEFAULT_SCROLL_Y,
            auto_hide_chrome: true,
            show_fps_hud: true,
            swipe_routing: true,
            reduced_motion: false,
            adaptive_auto_switch: false,
        }
    }
}

/// Deterministic binary wire codec and theme-mapping helpers for `ShowcaseHotSwapStateV1`.
impl ShowcaseHotSwapStateV1 {
    /// Encodes a `ThemeModePreference` into its compact wire discriminant (`0 = Light`, `1 = Dark`, `2 = System`).
    ///
    /// # Arguments
    ///
    /// - `ThemeModePreference` - Mode preference value.
    ///
    /// # Returns
    ///
    /// - `u8` - Wire discriminant byte.
    #[must_use]
    pub fn mode_pref_to_u8(pref: ThemeModePreference) -> u8 {
        match pref {
            ThemeModePreference::Light => 0,
            ThemeModePreference::Dark => 1,
            ThemeModePreference::System => 2,
        }
    }

    /// Decodes a compact wire discriminant into a `ThemeModePreference`.
    ///
    /// # Arguments
    ///
    /// - `u8` - Wire discriminant byte (`0..=2`).
    ///
    /// # Returns
    ///
    /// - `Result<ThemeModePreference, GuestAbiError>` - Decoded preference or `InvalidTag`.
    pub fn u8_to_mode_pref(raw: u8) -> Result<ThemeModePreference, GuestAbiError> {
        match raw {
            0 => Ok(ThemeModePreference::Light),
            1 => Ok(ThemeModePreference::Dark),
            2 => Ok(ThemeModePreference::System),
            other => Err(GuestAbiError::InvalidTag {
                kind: GUEST_FIELD_THEME_MODE_PREF,
                tag: u32::from(other),
            }),
        }
    }

    /// Returns the stable index of `scheme` inside `DesignScheme::all()`.
    ///
    /// # Arguments
    ///
    /// - `DesignScheme` - Target design scheme.
    ///
    /// # Returns
    ///
    /// - `usize` - Zero-based scheme index.
    #[must_use]
    pub fn scheme_index(scheme: DesignScheme) -> usize {
        DesignScheme::all()
            .into_iter()
            .position(|candidate: DesignScheme| candidate == scheme)
            .unwrap_or(0)
    }

    /// Resolves a zero-based index back to its `DesignScheme`, falling back to `DesignScheme::default()`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Zero-based scheme index.
    ///
    /// # Returns
    ///
    /// - `DesignScheme` - Resolved design scheme.
    #[must_use]
    pub fn scheme_from_index(idx: usize) -> DesignScheme {
        DesignScheme::all()
            .get(idx)
            .copied()
            .unwrap_or_else(DesignScheme::default)
    }

    /// Resolves active `ThemeTokens` from the snapshot's scheme, mode preference, and host dark-mode state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    /// - `bool` - Whether the host OS currently prefers dark mode.
    ///
    /// # Returns
    ///
    /// - `ThemeTokens` - Resolved light or dark design tokens.
    #[must_use]
    pub fn resolve_tokens(&self, host_dark_mode: bool) -> ThemeTokens {
        let scheme: DesignScheme = Self::scheme_from_index(self.get_theme_scheme_idx());
        let mode: ThemeMode = match self.get_theme_mode_pref() {
            0 => ThemeMode::Light,
            1 => ThemeMode::Dark,
            _ => {
                if host_dark_mode {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
        };
        ThemeTokens::resolve(scheme, mode)
    }

    /// Appends a length-prefixed UTF-8 string into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u8>` - Destination wire buffer.
    /// - `&str` - Source UTF-8 string slice.
    fn push_str(out: &mut Vec<u8>, text: &str) {
        let len_u32: u32 = u32::try_from(text.len()).unwrap_or(u32::MAX);
        out.extend_from_slice(&len_u32.to_le_bytes());
        out.extend_from_slice(text.as_bytes());
    }

    /// Reads an exact `len`-byte slice from `bytes` starting at `*pos` and advances `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&'a [u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    /// - `usize` - Number of bytes to consume.
    ///
    /// # Returns
    ///
    /// - `Result<&'a [u8], GuestAbiError>` - Consumed byte slice or `UnexpectedEof`.
    fn read_bytes<'a>(
        bytes: &'a [u8],
        pos: &mut usize,
        len: usize,
    ) -> Result<&'a [u8], GuestAbiError> {
        let end: usize = pos.checked_add(len).ok_or(GuestAbiError::UnexpectedEof)?;
        if end > bytes.len() {
            return Err(GuestAbiError::UnexpectedEof);
        }
        let slice: &'a [u8] = &bytes[*pos..end];
        *pos = end;
        Ok(slice)
    }

    /// Reads one `u8` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<u8, GuestAbiError>` - Decoded byte or `UnexpectedEof`.
    fn read_u8(bytes: &[u8], pos: &mut usize) -> Result<u8, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 1)?;
        Ok(slice[0])
    }

    /// Reads one little-endian `u32` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<u32, GuestAbiError>` - Decoded integer or `UnexpectedEof`.
    fn read_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 4)?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    /// Reads one little-endian `i32` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<i32, GuestAbiError>` - Decoded signed integer or `UnexpectedEof`.
    fn read_i32(bytes: &[u8], pos: &mut usize) -> Result<i32, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 4)?;
        Ok(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    /// Reads one little-endian `i64` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<i64, GuestAbiError>` - Decoded signed 64-bit integer or `UnexpectedEof`.
    fn read_i64(bytes: &[u8], pos: &mut usize) -> Result<i64, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 8)?;
        Ok(i64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]))
    }

    /// Reads one finite little-endian `f32` from `bytes` at `*pos`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    /// - `&'static str` - Diagnostic field label on non-finite float rejection.
    ///
    /// # Returns
    ///
    /// - `Result<f32, GuestAbiError>` - Decoded finite float or error.
    fn read_f32(bytes: &[u8], pos: &mut usize, field: &'static str) -> Result<f32, GuestAbiError> {
        let slice: &[u8] = Self::read_bytes(bytes, pos, 4)?;
        let val: f32 = f32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]);
        if !val.is_finite() {
            return Err(GuestAbiError::NonFiniteFloat(field));
        }
        Ok(val)
    }

    /// Reads one length-prefixed UTF-8 string bounded by `SHOWCASE_HOT_SWAP_MAX_STR_BYTES`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Current byte cursor offset.
    ///
    /// # Returns
    ///
    /// - `Result<String, GuestAbiError>` - Decoded string or validation error.
    fn read_str(bytes: &[u8], pos: &mut usize) -> Result<String, GuestAbiError> {
        let len: usize = Self::read_u32(bytes, pos)? as usize;
        if len > SHOWCASE_HOT_SWAP_MAX_STR_BYTES {
            return Err(GuestAbiError::LimitExceeded {
                kind: GUEST_FIELD_SNAPSHOT_STR,
                actual: len,
                limit: SHOWCASE_HOT_SWAP_MAX_STR_BYTES,
            });
        }
        let slice: &[u8] = Self::read_bytes(bytes, pos, len)?;
        let text: &str = from_utf8(slice).map_err(|_: Utf8Error| GuestAbiError::InvalidUtf8)?;
        Ok(text.to_string())
    }

    /// Serializes this snapshot into a deterministic, little-endian binary byte payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Encoded `ShowcaseHotSwapStateV1` payload bytes.
    #[must_use]
    pub fn encode_bytes(&self) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::with_capacity(128);
        out.extend_from_slice(&SHOWCASE_HOT_SWAP_MAGIC);
        out.extend_from_slice(&self.get_schema_version().to_le_bytes());
        Self::push_str(&mut out, self.get_route());
        let scheme_u32: u32 = u32::try_from(self.get_theme_scheme_idx()).unwrap_or(0);
        out.extend_from_slice(&scheme_u32.to_le_bytes());
        out.push(self.get_theme_mode_pref());
        Self::push_str(&mut out, self.get_locale());
        out.extend_from_slice(&self.get_reactive_counter().to_le_bytes());
        out.extend_from_slice(&self.get_sibling_counter().to_le_bytes());
        Self::push_str(&mut out, self.get_forms_username());
        Self::push_str(&mut out, self.get_forms_bio());
        out.extend_from_slice(&self.get_forms_stepper().to_le_bytes());
        let scroll_val: f32 = if self.get_list_scroll_y().is_finite() {
            self.get_list_scroll_y()
        } else {
            GUEST_DEFAULT_SCROLL_Y
        };
        out.extend_from_slice(&scroll_val.to_le_bytes());
        let flags: u8 = u8::from(self.get_auto_hide_chrome())
            | (u8::from(self.get_show_fps_hud()) << 1)
            | (u8::from(self.get_swipe_routing()) << 2)
            | (u8::from(self.get_reduced_motion()) << 3)
            | (u8::from(self.get_adaptive_auto_switch()) << 4);
        out.push(flags);
        out
    }

    /// Decodes a validated `ShowcaseHotSwapStateV1` from binary wire bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded binary payload bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Decoded snapshot or validation error.
    pub fn decode_bytes(bytes: &[u8]) -> Result<Self, GuestAbiError> {
        let mut pos: usize = 0;
        let magic: &[u8] = Self::read_bytes(bytes, &mut pos, 4)?;
        if magic != SHOWCASE_HOT_SWAP_MAGIC {
            return Err(GuestAbiError::InvalidMagic);
        }
        let schema_version: u32 = Self::read_u32(bytes, &mut pos)?;
        if schema_version != SHOWCASE_HOT_SWAP_SCHEMA_V1 {
            return Err(GuestAbiError::UnsupportedVersion(
                u16::try_from(schema_version).unwrap_or(u16::MAX),
            ));
        }
        let route: String = Self::read_str(bytes, &mut pos)?;
        let theme_scheme_idx: usize = Self::read_u32(bytes, &mut pos)? as usize;
        let theme_mode_pref: u8 = Self::read_u8(bytes, &mut pos)?;
        let _: ThemeModePreference = Self::u8_to_mode_pref(theme_mode_pref)?;
        let locale: String = Self::read_str(bytes, &mut pos)?;
        let reactive_counter: i32 = Self::read_i32(bytes, &mut pos)?;
        let sibling_counter: i32 = Self::read_i32(bytes, &mut pos)?;
        let forms_username: String = Self::read_str(bytes, &mut pos)?;
        let forms_bio: String = Self::read_str(bytes, &mut pos)?;
        let forms_stepper: i64 = Self::read_i64(bytes, &mut pos)?;
        let list_scroll_y: f32 = Self::read_f32(bytes, &mut pos, GUEST_FIELD_SCROLL_Y)?;
        let flags: u8 = Self::read_u8(bytes, &mut pos)?;
        if pos != bytes.len() {
            return Err(GuestAbiError::TrailingBytes(bytes.len() - pos));
        }
        Ok(Self {
            schema_version,
            route,
            theme_scheme_idx,
            theme_mode_pref,
            locale,
            reactive_counter,
            sibling_counter,
            forms_username,
            forms_bio,
            forms_stepper,
            list_scroll_y,
            auto_hide_chrome: (flags & (1 << 0)) != 0,
            show_fps_hud: (flags & (1 << 1)) != 0,
            swipe_routing: (flags & (1 << 2)) != 0,
            reduced_motion: (flags & (1 << 3)) != 0,
            adaptive_auto_switch: (flags & (1 << 4)) != 0,
        })
    }

    /// Wraps this snapshot inside a versioned `GuestSwapEnvelope` for ABI v2 hot-swap handoff.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    /// - `&str` - Active application version string.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Wire-ready swap envelope carrying encoded snapshot bytes.
    #[must_use]
    pub fn to_swap_envelope(&self, app_version: &str) -> GuestSwapEnvelope {
        GuestSwapEnvelope::new(
            self.get_schema_version(),
            app_version.to_string(),
            self.encode_bytes(),
            Vec::new(),
        )
    }

    /// Extracts and validates a `ShowcaseHotSwapStateV1` from an incoming `GuestSwapEnvelope`.
    ///
    /// # Arguments
    ///
    /// - `&GuestSwapEnvelope` - Incoming swap envelope.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestAbiError>` - Validated snapshot or codec error.
    pub fn from_swap_envelope(envelope: &GuestSwapEnvelope) -> Result<Self, GuestAbiError> {
        let version: u32 = envelope.get_schema_version();
        if version != SHOWCASE_HOT_SWAP_SCHEMA_V1 {
            return Err(GuestAbiError::UnsupportedVersion(
                u16::try_from(version).unwrap_or(u16::MAX),
            ));
        }
        Self::decode_bytes(envelope.get_state_bytes())
    }
}

/// Internal UI layout and typography helpers for `ExampleGuestApp`.
impl ExampleGuestApp {
    /// Builds a `TextStyle` with the given font size, weight, and foreground color.
    ///
    /// # Arguments
    ///
    /// - `f32` - Font size in logical pixels.
    /// - `FontWeight` - Font weight.
    /// - `Color` - Text foreground color.
    ///
    /// # Returns
    ///
    /// - `TextStyle` - Configured text style.
    #[must_use]
    fn make_text_style(size: f32, weight: FontWeight, color: Color) -> TextStyle {
        let mut style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = style
            .set_font_size(size)
            .set_weight(weight)
            .set_color(color);
        style
    }

    /// Returns the display label for the currently active route path.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active route path.
    ///
    /// # Returns
    ///
    /// - `&str` - Human-readable page title.
    #[must_use]
    fn route_display_label(route: &str) -> &str {
        for &(path, label) in GUEST_NAV_ROUTES.iter() {
            if path == route {
                return label;
            }
        }
        route
    }

    /// Hit-tests sidebar navigation items at `pt` on desktop viewports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest app reference.
    /// - `Point` - Logical pointer position.
    ///
    /// # Returns
    ///
    /// - `Option<&'static str>` - Matched route path when pointer falls inside a nav item.
    #[must_use]
    fn hit_test_nav_route(&self, pt: Point) -> Option<&'static str> {
        if self.get_viewport_width() < GUEST_UI_DESKTOP_BREAKPOINT {
            return None;
        }
        if pt.get_x() > GUEST_UI_SIDEBAR_WIDTH || pt.get_y() < GUEST_UI_TOPBAR_HEIGHT + 12.0 {
            return None;
        }
        let rel_y: f32 = pt.get_y() - (GUEST_UI_TOPBAR_HEIGHT + 12.0);
        let idx: usize = (rel_y / 38.0) as usize;
        GUEST_NAV_ROUTES
            .get(idx)
            .map(|&(path, _): &(&'static str, &'static str)| path)
    }
}

/// `GuestApp` ABI v2 lifecycle, event dispatch, display-list rendering, and state handoff implementation for `ExampleGuestApp`.
impl GuestApp for ExampleGuestApp {
    /// Initializes `ExampleGuestApp` from the host environment descriptor.
    ///
    /// # Arguments
    ///
    /// - `GuestHostInit` - Initial viewport, DPR, dark-mode, locale, and version metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render guest showcase application instance.
    fn init(init: GuestHostInit) -> Self {
        let mut state: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
        if !init.get_locale().is_empty() {
            let _: &mut ShowcaseHotSwapStateV1 = state.set_locale(init.get_locale().clone());
        }
        let version: String = if init.get_app_version().is_empty() {
            env!("CARGO_PKG_VERSION").to_string()
        } else {
            init.get_app_version().clone()
        };
        let width: f32 = init.get_viewport_width().max(320.0);
        let height: f32 = init.get_viewport_height().max(240.0);
        let scale: f32 = if init.get_scale_factor().is_finite() && init.get_scale_factor() > 0.0 {
            init.get_scale_factor()
        } else {
            1.0
        };
        let dark: bool = init.get_dark_mode();
        let now_ms: f64 = init.get_unix_time_ms() as f64;
        Self {
            state,
            host_init: init,
            app_version: version,
            viewport_width: width,
            viewport_height: height,
            scale_factor: scale,
            host_dark_mode: dark,
            dirty: true,
            elapsed_secs: 0.0,
            now_ms,
            event_count: 0,
            frame_count: 0,
        }
    }

    /// Processes a host window, system, or custom event and marks the frame dirty when observable state changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestHostEvent` - Incoming host event envelope.
    fn handle_event(&mut self, event: GuestHostEvent) {
        let next_events: u64 = self.get_event_count().saturating_add(1);
        let _: &mut Self = self.set_event_count(next_events);
        match event {
            GuestHostEvent::Window(win_ev) => match win_ev {
                WindowEvent::Resized(_, width, height, scale) => {
                    let next_w: f32 = (width as f32).max(1.0);
                    let next_h: f32 = (height as f32).max(1.0);
                    let next_scale: f32 = if scale.is_finite() && scale > 0.0 {
                        scale
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale)
                        .set_dirty(true);
                }
                WindowEvent::PointerDown(_, pointer) => {
                    let ev_ptr: PointerEvent = pointer;
                    if let Some(target_route) = self.hit_test_nav_route(ev_ptr.get_position()) {
                        let _: &mut ShowcaseHotSwapStateV1 =
                            self.get_mut_state().set_route(target_route.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                }
                WindowEvent::Scroll(_, delta) => {
                    let cur: f32 = self.get_state().get_list_scroll_y();
                    let next_scroll: f32 = (cur + delta.get_y()).clamp(0.0, 200_000.0);
                    let _: &mut ShowcaseHotSwapStateV1 =
                        self.get_mut_state().set_list_scroll_y(next_scroll);
                    let _: &mut Self = self.set_dirty(true);
                }
                WindowEvent::RedrawRequested(_) => {
                    let _: &mut Self = self.set_dirty(true);
                }
                _ => {}
            },
            GuestHostEvent::System(sys_ev) => match sys_ev {
                SystemEvent::ThemeChanged(mode) => {
                    let is_dark: bool = matches!(mode, ThemeMode::Dark);
                    let _: &mut Self = self.set_host_dark_mode(is_dark).set_dirty(true);
                }
                SystemEvent::LocaleChanged(locale) => {
                    if !locale.is_empty() {
                        let _: &mut ShowcaseHotSwapStateV1 =
                            self.get_mut_state().set_locale(locale);
                        let _: &mut Self = self.set_dirty(true);
                    }
                }
                SystemEvent::Resize {
                    width,
                    height,
                    scale_factor,
                } => {
                    let next_w: f32 = width.max(1.0);
                    let next_h: f32 = height.max(1.0);
                    let next_scale: f32 = if scale_factor.is_finite() && scale_factor > 0.0 {
                        scale_factor
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale)
                        .set_dirty(true);
                }
                _ => {}
            },
            GuestHostEvent::Custom { channel, payload } => {
                if channel == GUEST_CHANNEL_NAVIGATE {
                    if let Ok(path) = from_utf8(&payload)
                        && !path.is_empty()
                    {
                        let _: &mut ShowcaseHotSwapStateV1 =
                            self.get_mut_state().set_route(path.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                } else if channel == GUEST_CHANNEL_LOCALE {
                    if let Ok(tag) = from_utf8(&payload)
                        && !tag.is_empty()
                    {
                        let _: &mut ShowcaseHotSwapStateV1 =
                            self.get_mut_state().set_locale(tag.to_string());
                        let _: &mut Self = self.set_dirty(true);
                    }
                } else if channel == GUEST_CHANNEL_TOGGLE_THEME {
                    let next_pref: u8 = if self.get_state().get_theme_mode_pref() == 1 {
                        0
                    } else {
                        1
                    };
                    let _: &mut ShowcaseHotSwapStateV1 =
                        self.get_mut_state().set_theme_mode_pref(next_pref);
                    let _: &mut Self = self.set_dirty(true);
                } else if channel == GUEST_CHANNEL_INC_COUNTER {
                    let next_count: i32 = self.get_state().get_reactive_counter().saturating_add(1);
                    let _: &mut ShowcaseHotSwapStateV1 =
                        self.get_mut_state().set_reactive_counter(next_count);
                    let _: &mut Self = self.set_dirty(true);
                }
            }
            _ => {}
        }
    }

    /// Advances simulation clocks and reports whether a fresh frame render is needed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `f32` - Elapsed frame delta in seconds.
    /// - `f64` - Current host wall-clock timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `GuestTickOutcome` - Wakeup deadline and render/animation flags.
    fn tick(&mut self, dt_secs: f32, now_ms: f64) -> GuestTickOutcome {
        if dt_secs.is_finite() && dt_secs > 0.0 {
            let next_elapsed: f32 = self.get_elapsed_secs() + dt_secs;
            let _: &mut Self = self.set_elapsed_secs(next_elapsed);
        }
        if now_ms.is_finite() {
            let _: &mut Self = self.set_now_ms(now_ms);
        }
        if self.get_dirty() {
            GuestTickOutcome::new(0, GUEST_TICK_FLAG_NEEDS_RENDER)
        } else {
            GuestTickOutcome::new(u32::MAX, 0)
        }
    }

    /// Emits the complete themed showcase shell `DisplayList` into `out` when dirty or resized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `f32` - Logical viewport width in pixels.
    /// - `f32` - Logical viewport height in pixels.
    /// - `f32` - Display DPI scale factor.
    /// - `&mut DisplayList` - Destination display list populated when changed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a fresh `DisplayList` was emitted, `false` when clean and unchanged.
    fn render(
        &mut self,
        width: f32,
        height: f32,
        scale_factor: f32,
        out: &mut DisplayList,
    ) -> bool {
        let safe_w: f32 = if width.is_finite() && width > 0.0 {
            width
        } else {
            self.get_viewport_width().max(320.0)
        };
        let safe_h: f32 = if height.is_finite() && height > 0.0 {
            height
        } else {
            self.get_viewport_height().max(240.0)
        };
        let safe_scale: f32 = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            self.get_scale_factor().max(1.0)
        };
        let resized: bool = (self.get_viewport_width() - safe_w).abs() > 0.5
            || (self.get_viewport_height() - safe_h).abs() > 0.5
            || (self.get_scale_factor() - safe_scale).abs() > 0.01;
        if !self.get_dirty() && !resized {
            return false;
        }
        let _: &mut Self = self
            .set_viewport_width(safe_w)
            .set_viewport_height(safe_h)
            .set_scale_factor(safe_scale)
            .set_dirty(false);
        let next_frames: u64 = self.get_frame_count().saturating_add(1);
        let _: &mut Self = self.set_frame_count(next_frames);
        let tokens: ThemeTokens = self.get_state().resolve_tokens(self.get_host_dark_mode());
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        out.reset(Size::new(safe_w, safe_h), safe_scale);
        out.push(DrawCommand::Clear(palette.get_background()));
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(0.0, 0.0, safe_w, GUEST_UI_TOPBAR_HEIGHT),
            color: palette.get_card(),
            radius: CornerRadius::default(),
            border: Border::new(geometry.get_border_width(), palette.get_border()),
        });
        let ver_trimmed: &str = self.get_app_version().trim_start_matches('v');
        let brand_title: String = format!("{GUEST_UI_BRAND} · v{ver_trimmed}");
        out.push(DrawCommand::TextRun {
            rect: Rect::new(16.0, 14.0, (safe_w * 0.5).max(160.0), 24.0),
            text: brand_title,
            style: Self::make_text_style(16.0, FontWeight::SemiBold, palette.get_foreground()),
        });
        let badge_w: f32 = 196.0_f32.min((safe_w - 32.0).max(80.0));
        let badge_x: f32 = (safe_w - badge_w - 16.0).max(16.0);
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(badge_x, 12.0, badge_w, 28.0),
            color: palette.get_primary(),
            radius: CornerRadius::all(14.0),
            border: Border::default(),
        });
        out.push(DrawCommand::TextRun {
            rect: Rect::new(badge_x + 10.0, 18.0, (badge_w - 20.0).max(40.0), 16.0),
            text: GUEST_UI_BADGE_ACTIVE.to_string(),
            style: Self::make_text_style(
                11.5,
                FontWeight::SemiBold,
                palette.get_primary_foreground(),
            ),
        });
        let active_route: String = self.get_state().get_route().clone();
        let desktop: bool = safe_w >= GUEST_UI_DESKTOP_BREAKPOINT;
        let content_x: f32 = if desktop {
            out.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    0.0,
                    GUEST_UI_TOPBAR_HEIGHT,
                    GUEST_UI_SIDEBAR_WIDTH,
                    (safe_h - GUEST_UI_TOPBAR_HEIGHT).max(0.0),
                ),
                color: palette.get_card(),
                radius: CornerRadius::default(),
                border: Border::new(geometry.get_border_width(), palette.get_border()),
            });
            for (idx, &(path, label)) in GUEST_NAV_ROUTES.iter().enumerate() {
                let item_y: f32 = GUEST_UI_TOPBAR_HEIGHT + 12.0 + (idx as f32) * 38.0;
                let selected: bool = path == active_route.as_str();
                let item_bg: Color = if selected {
                    palette.get_primary()
                } else {
                    palette.get_background()
                };
                let item_fg: Color = if selected {
                    palette.get_primary_foreground()
                } else {
                    palette.get_foreground()
                };
                out.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(12.0, item_y, GUEST_UI_SIDEBAR_WIDTH - 24.0, 32.0),
                    color: item_bg,
                    radius: CornerRadius::all(geometry.get_radius_md()),
                    border: Border::new(geometry.get_border_width(), palette.get_border()),
                });
                out.push(DrawCommand::TextRun {
                    rect: Rect::new(22.0, item_y + 7.0, GUEST_UI_SIDEBAR_WIDTH - 44.0, 18.0),
                    text: label.to_string(),
                    style: Self::make_text_style(13.0, FontWeight::Medium, item_fg),
                });
            }
            GUEST_UI_SIDEBAR_WIDTH + 20.0
        } else {
            16.0
        };
        let card_w: f32 = (safe_w - content_x - 20.0).max(200.0);
        let card_h: f32 = (safe_h - GUEST_UI_TOPBAR_HEIGHT - 40.0).clamp(160.0, 320.0);
        let card_y: f32 = GUEST_UI_TOPBAR_HEIGHT + 20.0;
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(content_x, card_y, card_w, card_h),
            color: palette.get_card(),
            radius: CornerRadius::all(geometry.get_radius_lg()),
            border: Border::new(geometry.get_border_width(), palette.get_border()),
        });
        let heading: String = format!(
            "{} ({})",
            Self::route_display_label(&active_route),
            active_route
        );
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 20.0, card_w - 40.0, 26.0),
            text: heading,
            style: Self::make_text_style(20.0, FontWeight::Bold, palette.get_foreground()),
        });
        let summary_line: String = format!(
            "Locale: {} · Counter: {} · Sibling: {} · ScrollY: {:.0}",
            self.get_state().get_locale(),
            self.get_state().get_reactive_counter(),
            self.get_state().get_sibling_counter(),
            self.get_state().get_list_scroll_y(),
        );
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 58.0, card_w - 40.0, 22.0),
            text: summary_line,
            style: Self::make_text_style(13.5, FontWeight::Normal, palette.get_muted_foreground()),
        });
        let forms_line: String = format!(
            "User: {} · Stepper: {} · Bio: {}",
            self.get_state().get_forms_username(),
            self.get_state().get_forms_stepper(),
            self.get_state().get_forms_bio(),
        );
        out.push(DrawCommand::TextRun {
            rect: Rect::new(content_x + 20.0, card_y + 90.0, card_w - 40.0, 22.0),
            text: forms_line,
            style: Self::make_text_style(13.0, FontWeight::Normal, palette.get_foreground()),
        });
        true
    }

    /// Captures the live `ShowcaseHotSwapStateV1` inside a versioned `GuestSwapEnvelope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Serialized state handoff envelope.
    fn snapshot_state(&self) -> GuestSwapEnvelope {
        self.get_state().to_swap_envelope(self.get_app_version())
    }

    /// Restores a previously captured `GuestSwapEnvelope` into this guest application instance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestSwapEnvelope` - Incoming serialized state handoff envelope.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` when restored cleanly, or validation error.
    fn restore_state(&mut self, envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        let restored: ShowcaseHotSwapStateV1 =
            ShowcaseHotSwapStateV1::from_swap_envelope(&envelope)?;
        let _: &mut Self = self.set_state(restored).set_dirty(true);
        Ok(())
    }
}
