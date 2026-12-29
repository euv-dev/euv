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

/// Live reactive state synchronization helpers for `ExampleGuestApp`.
impl ExampleGuestApp {
    /// Synchronizes `self.state` from the live mounted `ShowcaseState` while preserving the guest locale tag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    fn sync_state_from_showcase(&mut self) {
        let locale: String = self.get_state().get_locale().clone();
        let captured_opt: Option<ShowcaseHotSwapStateV1> = {
            let Self { showcase_state, .. } = self;
            showcase_state.as_ref().map(|st: &ShowcaseState| {
                let mut snap: ShowcaseHotSwapStateV1 = st.capture_hot_swap_state();
                let _: &mut ShowcaseHotSwapStateV1 = snap.set_locale(locale);
                snap
            })
        };
        if let Some(captured) = captured_opt {
            let _: &mut Self = self.set_state(captured);
        }
    }

    /// Synchronizes `release_update_snapshot` on the mounted `ShowcaseState` with the active guest `app_version`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    fn sync_effective_version_to_showcase(&self) {
        let ver: &str = self.get_app_version().trim().trim_start_matches('v');
        let resolved: &str = if ver.is_empty() {
            SHOWCASE_RELEASE_VERSION.trim_start_matches('v')
        } else {
            ver
        };
        let Self { showcase_state, .. } = self;
        if let Some(st) = showcase_state.as_ref() {
            let mut rel: ReleaseUpdateSnapshot = st.get_release_update_snapshot().get_untracked();
            let _: &mut ReleaseUpdateSnapshot = rel
                .set_current_version(resolved.to_string())
                .set_latest_version(resolved.to_string())
                .set_full_app_wasm_active(true);
            let _: bool = st.get_release_update_snapshot().set(rel);
        }
    }
    /// Parses a `euv://hot-update?...` deep-link URI into a host-delegated `GuestUpdaterCommand` and whether `/dynamic` should be opened.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw incoming deep-link URI string.
    ///
    /// # Returns
    ///
    /// - `Option<(GuestUpdaterCommand, bool)>` - Updater command and navigation flag for hot-update links, or `None` for non-hot-update URIs.
    pub(crate) fn parse_deep_link_updater_command(
        raw_uri: &str,
    ) -> Option<(GuestUpdaterCommand, bool)> {
        let stripped: &str = raw_uri
            .trim()
            .strip_prefix(DEEP_LINK_SCHEME_PREFIX)
            .unwrap_or(raw_uri.trim());
        let without_fragment: &str = stripped.split('#').next().unwrap_or("");
        let (path_part, query_part): (&str, &str) = without_fragment
            .split_once('?')
            .unwrap_or((without_fragment, ""));
        let host_seg: &str = path_part.trim_matches('/');
        if !host_seg.eq_ignore_ascii_case(DEEP_LINK_HOT_UPDATE_HOST) {
            return None;
        }
        let mut server: Option<String> = None;
        let mut proxy: String = String::new();
        let mut channel: String = DEFAULT_HOT_UPDATE_CHANNEL.to_string();
        let mut open_dynamic: bool = query_part.trim().is_empty();
        for pair in query_part.split('&') {
            let Some((raw_k, raw_v)) = pair.split_once('=') else {
                continue;
            };
            let key: &str = raw_k.trim();
            let val: String = decode_hot_update_query_value(raw_v.trim());
            if key == DEEP_LINK_PARAM_SERVER {
                let trimmed: &str = val.trim();
                server = Some(trimmed.to_string());
            } else if key == DEEP_LINK_PARAM_PROXY {
                proxy = val.trim().to_string();
            } else if key == DEEP_LINK_PARAM_CHANNEL && !val.trim().is_empty() {
                channel = val.trim().to_string();
            } else if key == DEEP_LINK_PARAM_OPEN {
                open_dynamic = val == "1" || val.eq_ignore_ascii_case(DEEP_LINK_TRUE_VALUE);
            }
        }
        let cmd: GuestUpdaterCommand = match server {
            Some(srv) if srv.is_empty() => GuestUpdaterCommand::DisconnectProxy,
            Some(srv) => GuestUpdaterCommand::ConnectProxy {
                server_url: srv,
                proxy_url: proxy,
                channel,
            },
            None => GuestUpdaterCommand::PullProxy,
        };
        Some((cmd, open_dynamic))
    }

    /// Handles an incoming `euv://` deep-link inside the active guest, delegating `euv://hot-update` commands to the host shell and routing standard showcase pages directly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `&str` - Raw incoming deep-link URI string.
    ///
    /// # Returns
    ///
    /// - `(bool, bool)` - `(skip_app_dispatch, force_dirty)` indicating whether guest `App` dispatch should be bypassed and whether a re-render is needed.
    fn handle_guest_deep_link(&mut self, raw_uri: &str) -> (bool, bool) {
        if let Some((cmd, open_dynamic)) = Self::parse_deep_link_updater_command(raw_uri) {
            let _: bool = GuestSdkHost::host_send_updater_command(&cmd);
            if open_dynamic {
                let Self {
                    showcase_state,
                    state,
                    ..
                } = self;
                if let Some(st) = showcase_state.as_ref() {
                    let _: bool = st.get_route().set_if_changed(ROUTE_DYNAMIC.to_string());
                }
                let _: &mut ShowcaseHotSwapStateV1 = state.set_route(ROUTE_DYNAMIC.to_string());
            }
            return (true, open_dynamic);
        }
        let stripped: &str = raw_uri
            .trim()
            .strip_prefix(DEEP_LINK_SCHEME_PREFIX)
            .unwrap_or(raw_uri.trim());
        let path_part: &str = stripped
            .split('#')
            .next()
            .unwrap_or("")
            .split('?')
            .next()
            .unwrap_or("")
            .trim_matches('/');
        let candidate: String = if path_part.is_empty() {
            ROUTE_OVERVIEW.to_string()
        } else {
            format!("/{path_part}")
        };
        if SHOWCASE_ROUTES
            .iter()
            .any(|spec: &ShowcaseRouteSpec| spec.get_path() == candidate.as_str())
        {
            let Self {
                showcase_state,
                state,
                ..
            } = self;
            if let Some(st) = showcase_state.as_ref() {
                let _: bool = st.get_route().set_if_changed(candidate.clone());
            }
            let _: &mut ShowcaseHotSwapStateV1 = state.set_route(candidate);
            return (false, true);
        }
        (false, false)
    }
}

/// `GuestApp` ABI v2 lifecycle, event dispatch, display-list rendering, and state handoff implementation for `ExampleGuestApp`.
impl GuestApp for ExampleGuestApp {
    /// Initializes `ExampleGuestApp` by mounting the full real `euv-showcase` `App` and all 27 interactive routes from `GuestHostInit`.
    ///
    /// # Arguments
    ///
    /// - `GuestHostInit` - Initial viewport, DPR, dark-mode, locale, and version metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-render real showcase guest application instance.
    fn init(init: GuestHostInit) -> Self {
        let mut state: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
        if !init.get_locale().is_empty() {
            let _: &mut ShowcaseHotSwapStateV1 = state.set_locale(init.get_locale().clone());
        }
        let version: String = if init.get_app_version().trim().is_empty() {
            SHOWCASE_RELEASE_VERSION.to_string()
        } else {
            init.get_app_version().trim().to_string()
        };
        let width: f32 = if init.get_viewport_width().is_finite() {
            init.get_viewport_width().max(320.0)
        } else {
            SHOWCASE_WINDOW_WIDTH as f32
        };
        let height: f32 = if init.get_viewport_height().is_finite() {
            init.get_viewport_height().max(240.0)
        } else {
            SHOWCASE_WINDOW_HEIGHT as f32
        };
        let scale: f32 = if init.get_scale_factor().is_finite() && init.get_scale_factor() > 0.0 {
            init.get_scale_factor()
        } else {
            1.0
        };
        let dark: bool = init.get_dark_mode();
        let now_ms: f64 = init.get_unix_time_ms() as f64;
        let mut norm_init: GuestHostInit = init.clone();
        let _: &mut GuestHostInit = norm_init
            .set_viewport_width(width)
            .set_viewport_height(height)
            .set_scale_factor(scale)
            .set_app_version(version.clone());
        let (mounted_app, mounted_state): (Option<Box<App>>, Option<ShowcaseState>) =
            match create_showcase_guest_app(&norm_init) {
                Ok((real_app, real_state)) => (Some(Box::new(real_app)), Some(real_state)),
                Err(_) => (None, None),
            };
        let mut guest: Self = Self {
            app: mounted_app,
            showcase_state: mounted_state,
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
            pending_dt_secs: 0.0,
        };
        guest.sync_effective_version_to_showcase();
        guest.sync_state_from_showcase();
        guest
    }

    /// Processes a host window, system, or custom event directly through the mounted real `euv::App` and `ShowcaseState`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestHostEvent` - Incoming host event envelope.
    fn handle_event(&mut self, event: GuestHostEvent) {
        let next_events: u64 = self.get_event_count().saturating_add(1);
        let _: &mut Self = self.set_event_count(next_events);
        let mut force_dirty: bool = false;
        let mut skip_app_dispatch: bool = false;
        match &event {
            GuestHostEvent::Window(win_ev) => match win_ev {
                WindowEvent::Resized(_, width, height, scale) => {
                    let next_w: f32 = (*width as f32).max(1.0);
                    let next_h: f32 = (*height as f32).max(1.0);
                    let next_scale: f32 = if scale.is_finite() && *scale > 0.0 {
                        *scale
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale);
                    force_dirty = true;
                }
                WindowEvent::RedrawRequested(_) => {
                    force_dirty = true;
                }
                WindowEvent::DeepLink(deep_link) => {
                    let raw_uri: String = deep_link.get_raw_url().clone();
                    let (skip_dispatch, dirty): (bool, bool) =
                        self.handle_guest_deep_link(&raw_uri);
                    skip_app_dispatch = skip_dispatch;
                    if dirty {
                        force_dirty = true;
                    }
                }
                _ => {}
            },
            GuestHostEvent::System(sys_ev) => match sys_ev {
                SystemEvent::ThemeChanged(mode) => {
                    let is_dark: bool = matches!(mode, ThemeMode::Dark);
                    let _: &mut Self = self.set_host_dark_mode(is_dark);
                    force_dirty = true;
                }
                SystemEvent::LocaleChanged(locale) => {
                    if !locale.is_empty() {
                        let _: &mut ShowcaseHotSwapStateV1 =
                            self.get_mut_state().set_locale(locale.clone());
                        force_dirty = true;
                    }
                }
                SystemEvent::Resize {
                    width,
                    height,
                    scale_factor,
                } => {
                    let next_w: f32 = width.max(1.0);
                    let next_h: f32 = height.max(1.0);
                    let next_scale: f32 = if scale_factor.is_finite() && *scale_factor > 0.0 {
                        *scale_factor
                    } else {
                        1.0
                    };
                    let _: &mut Self = self
                        .set_viewport_width(next_w)
                        .set_viewport_height(next_h)
                        .set_scale_factor(next_scale);
                    force_dirty = true;
                }
                SystemEvent::DeepLink(raw_uri) => {
                    let uri_owned: String = raw_uri.clone();
                    let (skip_dispatch, dirty): (bool, bool) =
                        self.handle_guest_deep_link(&uri_owned);
                    skip_app_dispatch = skip_dispatch;
                    if dirty {
                        force_dirty = true;
                    }
                }
                _ => {}
            },
            GuestHostEvent::Custom { channel, payload } => {
                let Self {
                    showcase_state,
                    state,
                    host_dark_mode,
                    ..
                } = self;
                if channel == GUEST_CHANNEL_NAVIGATE {
                    if let Ok(path) = from_utf8(payload)
                        && !path.is_empty()
                    {
                        if let Some(st) = showcase_state.as_ref() {
                            let _: bool = st.get_route().set_if_changed(path.to_string());
                        }
                        let _: &mut ShowcaseHotSwapStateV1 = state.set_route(path.to_string());
                        force_dirty = true;
                    }
                } else if channel == GUEST_CHANNEL_LOCALE {
                    if let Ok(tag) = from_utf8(payload)
                        && !tag.is_empty()
                    {
                        let _: &mut ShowcaseHotSwapStateV1 = state.set_locale(tag.to_string());
                        force_dirty = true;
                    }
                } else if channel == GUEST_CHANNEL_TOGGLE_THEME {
                    let next_pref: u8 = if state.get_theme_mode_pref() == 1 {
                        0
                    } else {
                        1
                    };
                    if let Some(st) = showcase_state.as_ref() {
                        let pref_enum: ThemeModePreference = if next_pref == 1 {
                            ThemeModePreference::Dark
                        } else {
                            ThemeModePreference::Light
                        };
                        st.get_theme()
                            .set_mode_preference(pref_enum, *host_dark_mode);
                    }
                    let _: &mut ShowcaseHotSwapStateV1 = state.set_theme_mode_pref(next_pref);
                    force_dirty = true;
                } else if channel == GUEST_CHANNEL_INC_COUNTER {
                    if let Some(st) = showcase_state.as_ref() {
                        let cur: i32 = st.get_counter().get_untracked();
                        let _: bool = st.get_counter().set(cur.saturating_add(1));
                    }
                    let next_count: i32 = state.get_reactive_counter().saturating_add(1);
                    let _: &mut ShowcaseHotSwapStateV1 = state.set_reactive_counter(next_count);
                    force_dirty = true;
                } else if channel == GUEST_CHANNEL_UPDATER_SYNC
                    && let Ok(sync_state) = GuestUpdaterSyncState::decode_json(payload)
                    && let Some(st) = showcase_state.as_ref()
                {
                    let _: bool = st
                        .get_release_update_snapshot()
                        .set_if_changed(sync_state.get_release_snapshot().clone());
                    st.get_dynamic_hub()
                        .update_hot_update_status(sync_state.get_hot_update_status().clone());
                    force_dirty = true;
                }
            }
            _ => {}
        }
        let dispatched_dirty: bool = if skip_app_dispatch {
            false
        } else {
            let Self { app, .. } = self;
            app.as_mut()
                .is_some_and(|real_app: &mut Box<App>| real_app.dispatch_guest_host_event(&event))
        };
        if force_dirty || dispatched_dirty {
            let _: &mut Self = self.set_dirty(true);
        }
        self.sync_state_from_showcase();
    }

    /// Advances simulation clocks and reports whether the mounted real `App` requires a fresh frame render.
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
            let next_pending: f32 = (self.get_pending_dt_secs() + dt_secs).clamp(0.0, 0.05);
            let _: &mut Self = self
                .set_elapsed_secs(next_elapsed)
                .set_pending_dt_secs(next_pending);
        }
        if now_ms.is_finite() {
            let _: &mut Self = self.set_now_ms(now_ms);
        }
        let (async_changed, async_busy): (bool, bool) = {
            let Self { showcase_state, .. } = self;
            showcase_state
                .as_ref()
                .map(|st: &ShowcaseState| (st.poll_async_loads(), st.has_pending_async_work()))
                .unwrap_or((false, false))
        };
        if async_changed {
            let _: &mut Self = self.set_dirty(true);
        }
        let (is_animating, app_needs_render): (bool, bool) = {
            let Self { app, .. } = self;
            app.as_deref()
                .map(|real_app: &App| {
                    let anim: bool = real_app.has_active_guest_animation() || async_busy;
                    (anim, anim || real_app.has_pending_work())
                })
                .unwrap_or((async_busy, async_busy))
        };
        if is_animating {
            GuestTickOutcome::new(16, GUEST_TICK_FLAG_NEEDS_RENDER | GUEST_TICK_FLAG_ANIMATING)
        } else if self.get_dirty() || app_needs_render {
            GuestTickOutcome::new(0, GUEST_TICK_FLAG_NEEDS_RENDER)
        } else {
            GuestTickOutcome::new(u32::MAX, 0)
        }
    }

    /// Renders the real mounted `euv-showcase` `App` into `out` via `App::render_guest_display_list` whenever dirty, resized, or animating.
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
        let app_pending: bool = {
            let Self {
                app,
                showcase_state,
                ..
            } = self;
            let state_busy: bool = showcase_state
                .as_ref()
                .is_some_and(ShowcaseState::has_pending_async_work);
            let app_busy: bool = app.as_deref().is_some_and(|real_app: &App| {
                real_app.has_active_guest_animation() || real_app.has_pending_work()
            });
            state_busy || app_busy
        };
        if !self.get_dirty() && !resized && !app_pending {
            return false;
        }
        let step_dt: f32 = self.get_pending_dt_secs();
        let _: &mut Self = self
            .set_viewport_width(safe_w)
            .set_viewport_height(safe_h)
            .set_scale_factor(safe_scale)
            .set_pending_dt_secs(0.0)
            .set_dirty(false);
        let next_frames: u64 = self.get_frame_count().saturating_add(1);
        let _: &mut Self = self.set_frame_count(next_frames);
        let rendered_dl: Option<DisplayList> = {
            let Self { app, .. } = self;
            app.as_mut().map(|real_app: &mut Box<App>| {
                real_app
                    .render_guest_display_list_with_dt(
                        Size::new(safe_w, safe_h),
                        safe_scale,
                        step_dt,
                    )
                    .clone()
            })
        };
        if let Some(real_dl) = rendered_dl {
            *out = real_dl;
        } else {
            out.reset(Size::new(safe_w, safe_h), safe_scale);
        }
        self.sync_state_from_showcase();
        true
    }

    /// Captures the live `ShowcaseHotSwapStateV1` from the mounted `ShowcaseState` inside a versioned `GuestSwapEnvelope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Serialized state handoff envelope.
    fn snapshot_state(&self) -> GuestSwapEnvelope {
        let locale: String = self.get_state().get_locale().clone();
        let Self { showcase_state, .. } = self;
        let live_snap: ShowcaseHotSwapStateV1 = match showcase_state.as_ref() {
            Some(st) => {
                let mut captured: ShowcaseHotSwapStateV1 = st.capture_hot_swap_state();
                let _: &mut ShowcaseHotSwapStateV1 = captured.set_locale(locale);
                captured
            }
            None => self.get_state().clone(),
        };
        live_snap.to_swap_envelope(self.get_app_version())
    }

    /// Restores a previously captured `GuestSwapEnvelope` directly into the mounted real `ShowcaseState`.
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
        {
            let Self { showcase_state, .. } = self;
            if let Some(st) = showcase_state.as_ref() {
                st.apply_hot_swap_state(&restored);
            }
        }
        let _: &mut Self = self.set_state(restored).set_dirty(true);
        self.sync_effective_version_to_showcase();
        Ok(())
    }
}
