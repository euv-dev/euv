use super::*;

/// Default preference values for `ShowcasePersistedSettings`.
impl Default for ShowcasePersistedSettings {
    /// Returns the canonical default showcase shell and runtime preferences.
    ///
    /// # Returns
    ///
    /// - `Self` - Default settings snapshot.
    fn default() -> Self {
        Self {
            auto_hide_chrome: true,
            show_fps_hud: true,
            swipe_routing: true,
            reduced_motion: false,
            adaptive_auto_switch: false,
            game_audio_muted: false,
            engine3d_preset_idx: 4,
            engine3d_rt_idx: 3,
            engine3d_tsr_idx: 0,
            engine3d_res_scale_pct: 100,
            engine3d_vehicle_idx: 0,
            engine3d_time_preset_idx: TimeOfDayPreset3D::NeonMidnight.as_u8(),
            engine3d_weather_idx: WeatherPreset3D::Rainstorm.as_u8(),
            engine3d_camera_mode: 0,
            water_fill_pct: (FLUID_DEFAULT_FILL_RATIO * 100.0).round() as u8,
            water_viscosity_idx: 0,
            water_buoyant_enabled: true,
        }
    }
}

/// Serialization and `Context` storage helpers for `ShowcasePersistedSettings`.
impl ShowcasePersistedSettings {
    /// Encodes all persisted showcase preferences into a deterministic semicolon-separated key-value payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Settings snapshot reference.
    ///
    /// # Returns
    ///
    /// - `String` - Encoded storage string.
    #[must_use]
    pub fn encode(&self) -> String {
        let b_auto: u8 = u8::from(self.get_auto_hide_chrome());
        let b_fps: u8 = u8::from(self.get_show_fps_hud());
        let b_swipe: u8 = u8::from(self.get_swipe_routing());
        let b_reduced: u8 = u8::from(self.get_reduced_motion());
        let b_adaptive: u8 = u8::from(self.get_adaptive_auto_switch());
        let b_muted: u8 = u8::from(self.get_game_audio_muted());
        let b_buoy: u8 = u8::from(self.get_water_buoyant_enabled());
        format!(
            "{SETTINGS_KEY_AUTO_HIDE}={b_auto};{SETTINGS_KEY_SHOW_FPS}={b_fps};{SETTINGS_KEY_SWIPE}={b_swipe};{SETTINGS_KEY_REDUCED_MOTION}={b_reduced};{SETTINGS_KEY_ADAPTIVE_AUTO}={b_adaptive};{SETTINGS_KEY_AUDIO_MUTED}={b_muted};{SETTINGS_KEY_E3D_PRESET}={};{SETTINGS_KEY_E3D_RT}={};{SETTINGS_KEY_E3D_TSR}={};{SETTINGS_KEY_E3D_SCALE}={};{SETTINGS_KEY_E3D_VEHICLE}={};{SETTINGS_KEY_E3D_TIME}={};{SETTINGS_KEY_E3D_WEATHER}={};{SETTINGS_KEY_E3D_CAM}={};{SETTINGS_KEY_WATER_FILL}={};{SETTINGS_KEY_WATER_VISC}={};{SETTINGS_KEY_WATER_BUOY}={b_buoy}",
            self.get_engine3d_preset_idx(),
            self.get_engine3d_rt_idx(),
            self.get_engine3d_tsr_idx(),
            self.get_engine3d_res_scale_pct(),
            self.get_engine3d_vehicle_idx(),
            self.get_engine3d_time_preset_idx(),
            self.get_engine3d_weather_idx(),
            self.get_engine3d_camera_mode(),
            self.get_water_fill_pct(),
            self.get_water_viscosity_idx(),
        )
    }

    /// Decodes a persisted showcase settings payload, returning `None` when empty or containing zero valid known keys.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw persisted payload string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed settings snapshot with defaults for omitted fields, or `None` when invalid.
    #[must_use]
    pub fn decode(raw: &str) -> Option<Self> {
        let mut parsed: Self = Self::default();
        let mut matched: usize = 0;
        let parse_bool: fn(&str) -> Option<bool> = |input: &str| -> Option<bool> {
            match input {
                "1" | SETTINGS_VAL_TRUE => Some(true),
                "0" | SETTINGS_VAL_FALSE => Some(false),
                _ => None,
            }
        };
        for entry in raw.split(';') {
            let trimmed: &str = entry.trim();
            let Some((raw_key, raw_val)) = trimmed.split_once('=') else {
                continue;
            };
            let key: &str = raw_key.trim();
            let val: &str = raw_val.trim();
            match key {
                SETTINGS_KEY_AUTO_HIDE => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_auto_hide_chrome(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_SHOW_FPS => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_show_fps_hud(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_SWIPE => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_swipe_routing(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_REDUCED_MOTION => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_reduced_motion(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_ADAPTIVE_AUTO => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_adaptive_auto_switch(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_AUDIO_MUTED => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_game_audio_muted(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_PRESET => {
                    if let Ok(num) = val.parse::<usize>() {
                        let _: &mut Self = parsed.set_engine3d_preset_idx(num.min(4));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_RT => {
                    if let Ok(num) = val.parse::<usize>() {
                        let _: &mut Self = parsed.set_engine3d_rt_idx(num.min(3));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_TSR => {
                    if let Ok(num) = val.parse::<usize>() {
                        let _: &mut Self = parsed.set_engine3d_tsr_idx(num.min(2));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_SCALE => {
                    if let Ok(num) = val.parse::<u16>() {
                        let _: &mut Self = parsed.set_engine3d_res_scale_pct(num.clamp(40, 125));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_VEHICLE => {
                    if let Ok(num) = val.parse::<usize>() {
                        let _: &mut Self = parsed.set_engine3d_vehicle_idx(num.min(1));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_TIME => {
                    if let Ok(num) = val.parse::<u8>() {
                        let _: &mut Self = parsed.set_engine3d_time_preset_idx(num);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_WEATHER => {
                    if let Ok(num) = val.parse::<u8>() {
                        let _: &mut Self = parsed.set_engine3d_weather_idx(num);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_E3D_CAM => {
                    if let Ok(num) = val.parse::<u8>() {
                        let _: &mut Self = parsed.set_engine3d_camera_mode(num);
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_WATER_FILL => {
                    if let Ok(num) = val.parse::<u8>() {
                        let _: &mut Self = parsed.set_water_fill_pct(num.clamp(15, 90));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_WATER_VISC => {
                    if let Ok(num) = val.parse::<usize>() {
                        let _: &mut Self = parsed.set_water_viscosity_idx(num.min(2));
                        matched = matched.saturating_add(1);
                    }
                }
                SETTINGS_KEY_WATER_BUOY => {
                    if let Some(flag) = parse_bool(val) {
                        let _: &mut Self = parsed.set_water_buoyant_enabled(flag);
                        matched = matched.saturating_add(1);
                    }
                }
                _ => {}
            }
        }
        if matched > 0 { Some(parsed) } else { None }
    }

    /// Loads and decodes `ShowcasePersistedSettings` from `ctx` under `key`.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active framework mounting context.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Decoded settings snapshot when present and valid.
    #[must_use]
    pub fn load_from_context(ctx: &Context, key: &str) -> Option<Self> {
        let raw: String = ctx.storage_get(key)?;
        Self::decode(&raw)
    }

    /// Encodes and writes `ShowcasePersistedSettings` into `ctx` under `key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Settings snapshot reference.
    /// - `&Context` - Active framework mounting context.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when persistence succeeded.
    pub fn save_to_context(&self, ctx: &Context, key: &str) -> bool {
        let encoded: String = self.encode();
        ctx.storage_set(key, &encoded)
    }
}

/// Lazy constructor for `ReactiveSignals`.
impl ReactiveSignals {
    /// Materializes the `/reactive` counter and derived `computed!` memo on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/reactive` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        let counter: Signal<i32> = Signal::new(1);
        let doubled: Memo<i32> = computed!((counter) -> i32 => move |n: i32| n * 2);
        Self { counter, doubled }
    }
}

/// Lazy constructor for `RenderWindowSignals`.
impl RenderWindowSignals {
    /// Materializes the `/render` and `/window` OS capability signals on first access.
    ///
    /// # Arguments
    ///
    /// - `usize` - Default host platform selector index.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/render` and `/window` signal group.
    #[must_use]
    pub(crate) fn create(default_plat_idx: usize) -> Self {
        Self {
            render_mode_index: Signal::new(2),
            demo_fps_cap_index: Signal::new(0),
            fullscreen: Signal::new(false),
            island_active: Signal::new(false),
            island_progress: Signal::new(25),
            camera_perm_status: Signal::new(DEFAULT_CAMERA_PERM.to_string()),
            protocol_status: Signal::new(DEFAULT_PROTOCOL_STATUS.to_string()),
            a11y_announcements: Signal::new(0),
            haptic_pulses: Signal::new(0),
            os_target_platform_idx: Signal::new(default_plat_idx),
            island_mode_idx: Signal::new(0),
            system_notifications: Signal::new(vec![(
                DEFAULT_SYS_NOTIF_TITLE.to_string(),
                DEFAULT_SYS_NOTIF_BODY.to_string(),
            )]),
            permission_statuses: Signal::new(vec![PermissionStatus::NotDetermined; 14]),
            permission_info_snapshots: Signal::new(vec![String::new(); 14]),
        }
    }
}

/// Lazy constructor for `FormsSignals`.
impl FormsSignals {
    /// Materializes the `/forms` interactive control signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/forms` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            username: Signal::new(DEFAULT_USERNAME.to_string()),
            bio: Signal::new(DEFAULT_BIO_TEXT.to_string()),
            stepper_value: Signal::new(4),
            radio_index: Signal::new(1),
            slider_value: Signal::new(65.0),
            select_index: Signal::new(0),
            select_open: Signal::new(false),
            rating_value: Signal::new(4),
            pin_toggled: Signal::new(false),
            hardware_accel: Signal::new(true),
            agree_terms: Signal::new(true),
            active_tab: Signal::new(0),
            page_index: Signal::new(1),
            step_index: Signal::new(1),
            accordion_open: Signal::new(Some(0)),
            picker_color: Signal::new(Color::hex(0x2563EB)),
            picker_time: Signal::new((14, 30)),
            tag_items: Signal::new(vec![
                DEFAULT_TAG_RUST.to_string(),
                DEFAULT_TAG_NATIVE.to_string(),
                DEFAULT_TAG_WASM.to_string(),
            ]),
            tree_selected: Signal::new(None),
            breadcrumb_active: Signal::new(2),
        }
    }
}

/// Lazy constructor for `OverlaysSignals`.
impl OverlaysSignals {
    /// Materializes the `/overlays` modal, drawer, sheet, and toast signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/overlays` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            modal_open: Signal::new(false),
            drawer_open: Signal::new(false),
            sheet_open: Signal::new(false),
            popover_open: Signal::new(false),
            dropdown_open: Signal::new(false),
            dropdown_selected: Signal::new(None),
            toast_visible: Signal::new(false),
            notif_visible: Signal::new(false),
            loading_active: Signal::new(false),
        }
    }
}

/// Lazy constructor for `DataSignals`.
impl DataSignals {
    /// Materializes the `/data` virtualized list scroll signal on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/data` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            list_scroll_y: Signal::new(640.0),
        }
    }
}

/// Lazy constructor and shared-cell accessor for `Engine3dSignals`.
impl Engine3dSignals {
    /// Builds the maximum-fidelity 3D open-world graphics configuration with Cinematic preset, native lossless resolution, full path-traced GI, 3 reflection bounces, TSR anti-aliasing, Lumen GI, VSM, volumetric fog, and 480Hz target pacing.
    ///
    /// # Returns
    ///
    /// - `RenderQualityConfig` - Maximum-quality 3D rendering configuration.
    #[must_use]
    pub(crate) fn max_quality_config() -> RenderQualityConfig {
        let mut config_spec: RenderQualityConfig =
            RenderQualityConfig::from_preset(QualityPreset::Cinematic);
        config_spec
            .set_resolution_preset(ResolutionPreset::Uhd4k)
            .set_resolution_scale(1.0)
            .set_dynamic_resolution(false)
            .set_target_fps(60.0)
            .set_ray_tracing(RayTracingMode::FullPathTracedGi)
            .set_reflection_bounces(3)
            .set_upscaler(UpscalerMode::Native)
            .set_anti_aliasing(AntiAliasingMode::Tsr)
            .set_draw_distance(520.0)
            .set_lod_bias(0.5)
            .set_frustum_culling(true)
            .set_chunk_streaming(true)
            .set_volumetric_fog(true)
            .set_gpu_instancing(true)
            .set_occlusion_culling(true)
            .set_virtual_shadow_maps(true)
            .set_clustered_lighting(true)
            .set_lumen_radiance_cache(true);
        config_spec
    }

    /// Materializes the `/game3d` quality, ray-tracing, lighting, and camera control signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/game3d` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            engine3d_quality: Signal::new(Self::max_quality_config()),
            engine3d_preset_idx: Signal::new(4),
            engine3d_rt_idx: Signal::new(3),
            engine3d_res_scale: Signal::new(100.0),
            engine3d_time_of_day: Signal::new(17.2),
            engine3d_import_queue: Signal::new(0),
            engine3d_import_status: Signal::new(DEFAULT_ENGINE3D_STATUS.to_string()),
            engine3d_camera_mode: Signal::new(0),
            engine3d_tsr_idx: Signal::new(0),
            engine3d_atmosphere_idx: Signal::new(0),
            engine3d_time_preset_idx: Signal::new(TimeOfDayPreset3D::NeonMidnight.as_u8()),
            engine3d_weather_idx: Signal::new(WeatherPreset3D::Rainstorm.as_u8()),
            engine3d_fullscreen_open: Signal::new(false),
            engine3d_vehicle_idx: Signal::new(0),
            engine3d_touch_boost: Signal::new(false),
            engine3d_touch_drift: Signal::new(false),
            engine3d_speed_kmh: Signal::new(0),
            engine3d_boost_pct: Signal::new(100),
            engine3d_drive_state: Signal::new(0),
        }
    }

    /// Returns the cached `Engine3dSignals` inside `cell`, materializing it once inside `owner_scope` on first call.
    ///
    /// # Arguments
    ///
    /// - `&Cell<Option<Self>>` - Shared lazy signal cell.
    /// - `Scope` - Root ownership scope keeping materialized signals alive across page unmounts.
    ///
    /// # Returns
    ///
    /// - `Self` - Active `/game3d` signal group.
    #[must_use]
    pub(crate) fn get_or_init(cell: &Cell<Option<Self>>, owner_scope: Scope) -> Self {
        if let Some(existing) = cell.get() {
            return existing;
        }
        let created: Self = owner_scope.enter(Self::create);
        cell.set(Some(created));
        created
    }
}

/// Lazy constructor and shared-cell accessor for `DynamicSignals`.
impl DynamicSignals {
    /// Materializes the `/dynamic` OTA and WASM control signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/dynamic` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            sibling_counter: Signal::new(0),
            dynamic_action_log: Signal::new(DEFAULT_DYNAMIC_ACTION_LOG.to_string()),
            wasm_offline: Signal::new(false),
            wasm_fault_status: Signal::new(DEFAULT_WASM_STATUS.to_string()),
            wasm_bg_task: Signal::new(None),
        }
    }

    /// Returns the cached `DynamicSignals` inside `cell`, materializing it once inside `owner_scope` on first call.
    ///
    /// # Arguments
    ///
    /// - `&Cell<Option<Self>>` - Shared lazy signal cell.
    /// - `Scope` - Root ownership scope keeping materialized signals alive across global WASM slot swaps.
    ///
    /// # Returns
    ///
    /// - `Self` - Active `/dynamic` signal group.
    #[must_use]
    pub(crate) fn get_or_init(cell: &Cell<Option<Self>>, owner_scope: Scope) -> Self {
        if let Some(existing) = cell.get() {
            return existing;
        }
        let created: Self = owner_scope.enter(Self::create);
        cell.set(Some(created));
        created
    }
}

/// Lazy constructor for `LabSignals`.
impl LabSignals {
    /// Materializes the `/lab` shadcn/ui component gallery and edge-case signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/lab` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            alert_dialog_open: Signal::new(false),
            alert_dialog_confirmed: Signal::new(false),
            collapsible_open: Signal::new(true),
            toggle_group_index: Signal::new(0),
            otp_code: Signal::new(DEFAULT_OTP_CODE.to_string()),
            command_query: Signal::new(String::new()),
            command_selected: Signal::new(Some(0)),
            hover_card_open: Signal::new(false),
            calendar_day: Signal::new(25),
            menubar_active: Signal::new(None),
            carousel_index: Signal::new(0),
            lab_combobox_query: Signal::new(String::new()),
            lab_combobox_selected: Signal::new(0),
            lab_combobox_open: Signal::new(false),
            lab_table_filter: Signal::new(String::new()),
            lab_table_sort_asc: Signal::new(true),
            lab_table_selected: Signal::new(Some(0)),
            lab_date_day: Signal::new(26),
            lab_date_open: Signal::new(false),
            lab_input_group_val: Signal::new(DEFAULT_INPUT_GROUP_VAL.to_string()),
            lab_native_select_idx: Signal::new(0),
            lab_nav_menu_active: Signal::new(None),
            lab_split_ratio: Signal::new(0.45),
            lab_block_scroll_chain: Signal::new(false),
            lab_stop_click_bubble: Signal::new(true),
            lab_parent_clicks: Signal::new(0),
            lab_child_clicks: Signal::new(0),
            lab_resize_preserve_count: Signal::new(1),
            lab_rtl_mode: Signal::new(false),
        }
    }
}

/// Lazy constructor for `MediaSignals`.
impl MediaSignals {
    /// Materializes the `/media` Media Studio playback signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/media` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            media_gif: Signal::new(GifAnimation::default()),
            media_live: Signal::new(LivePhotoAsset::default()),
            media_video: Signal::new(VideoTrack::default()),
            media_audio: Signal::new(AudioTrack::default()),
            media_pdf: Signal::new(PdfDocument::default()),
            media_html_link_log: Signal::new(DEFAULT_MEDIA_LINK_LOG.to_string()),
            media_loading: Signal::new(false),
            media_bg_task: Signal::new(None),
        }
    }
}

/// Lazy constructor for `MarkdownSignals`.
impl MarkdownSignals {
    /// Materializes the `/markdown` Markdown & Code Studio signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/markdown` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            markdown_copy_log: Signal::new(DEFAULT_MD_COPY_LOG.to_string()),
            markdown_link_log: Signal::new(DEFAULT_MD_LINK_LOG.to_string()),
            markdown_tasks_toggled: Signal::new(0),
            markdown_lang_tab: Signal::new(0),
            markdown_selectable: Signal::new(true),
        }
    }
}

/// Lazy constructor for `StressSignals`.
impl StressSignals {
    /// Materializes the `/stress` interactive UI stress benchmark signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/stress` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            stress_results: Signal::new(Vec::new()),
            stress_summary: Signal::new(STRESS_SUMMARY_READY.to_string()),
        }
    }
}

/// Lazy constructor for `ChartsSignals`.
impl ChartsSignals {
    /// Materializes the `/charts` ECharts Studio filter and readout signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/charts` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            charts_category_idx: Signal::new(0),
            charts_event_log: Signal::new(CHARTS_EVENT_READY.to_string()),
        }
    }
}

/// Lazy constructor for `WaterSignals`.
impl WaterSignals {
    /// Materializes the `/water` liquid physics control and telemetry signals on first access.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/water` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        Self {
            fill_pct: Signal::new(FLUID_DEFAULT_FILL_RATIO * 100.0),
            viscosity_idx: Signal::new(0),
            buoyant_enabled: Signal::new(true),
            fullscreen_open: Signal::new(false),
            sensor_perm_status: Signal::new(WATER_PERM_DESKTOP_STATUS.to_string()),
            stats: Signal::new(GyroLiquidStats::default()),
        }
    }
}

/// Lazy scene creation and zero-boot-cost handle accessors for `LazyWaterScene`.
impl LazyWaterScene {
    /// Hydrates `GyroLiquidGameScene` off Frame 0 inside `DeferredGameScene`, binding any registered hardware motion signal and synchronizing initial `/water` controls and telemetry.
    ///
    /// # Arguments
    ///
    /// - `GyroLiquidConfig` - Liquid solver configuration built off Frame 0.
    /// - `Rc<RefCell<Option<GyroLiquidGameScene>>>` - Shared lazy scene handle cell.
    /// - `Rc<Cell<Option<WaterSignals>>>` - Shared lazy `/water` signals cell.
    /// - `Rc<Cell<Option<Signal<DeviceMotionSample>>>>` - Optional hardware motion signal registered by `mount_water_page`.
    /// - `GameAudioSession` - Shared cross-platform procedural game audio session.
    ///
    /// # Returns
    ///
    /// - `Self` - Hydrated liquid scene wrapper ready for simulation and rendering.
    #[must_use]
    pub(crate) fn create_hydrated(
        config: GyroLiquidConfig,
        scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>>,
        signals_cell: Rc<Cell<Option<WaterSignals>>>,
        motion_sig_cell: Rc<Cell<Option<Signal<DeviceMotionSample>>>>,
        game_audio: GameAudioSession,
    ) -> Self {
        let scene: GyroLiquidGameScene = {
            let existing_opt: Option<GyroLiquidGameScene> =
                if let Ok(guard) = scene_cell.try_borrow() {
                    guard.as_ref().cloned()
                } else {
                    None
                };
            if let Some(existing) = existing_opt {
                existing
            } else {
                let created: GyroLiquidGameScene = GyroLiquidGameScene::with_config(config);
                if let Ok(mut slot) = scene_cell.try_borrow_mut() {
                    *slot = Some(created.clone());
                }
                created
            }
        };
        if let Some(motion_sig) = motion_sig_cell.get() {
            scene.bind_device_motion(motion_sig);
        }
        if let Some(sig) = signals_cell.get() {
            let pct: f32 = sig
                .get_fill_pct()
                .get_untracked()
                .clamp(WATER_FILL_MIN_PCT, WATER_FILL_MAX_PCT);
            let target_ratio: f32 = (pct / 100.0).clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
            if (scene.stats().get_fill_ratio() - target_ratio).abs() > 0.005 {
                scene.set_fill_ratio(target_ratio);
            }
            let visc_idx: usize = sig.get_viscosity_idx().get_untracked();
            let (visc, tension): (f32, f32) = match visc_idx {
                1 => (WATER_VISC_SCALE_OIL, WATER_TENSION_OIL),
                2 => (WATER_VISC_SCALE_HONEY, WATER_TENSION_HONEY),
                _ => (WATER_VISC_SCALE_WATER, WATER_TENSION_WATER),
            };
            scene.set_viscosity(visc);
            scene.set_surface_tension(tension);
            let buoyant_on: bool = sig.get_buoyant_enabled().get_untracked();
            let cur_buoyant: bool = scene.stats().get_buoyant_body_count() > 0;
            if cur_buoyant != buoyant_on {
                scene.set_buoyant_bodies_enabled(buoyant_on);
            }
            let _: bool = sig.get_stats().set_if_changed(scene.stats());
        }
        Self::create_deferred(scene_cell, signals_cell, game_audio)
    }

    /// Creates a zero-allocation lazy placeholder bound to shared `scene_cell`, `signals_cell`, and `game_audio`.
    ///
    /// # Arguments
    ///
    /// - `Rc<RefCell<Option<GyroLiquidGameScene>>>` - Shared cell lazily storing the active liquid scene.
    /// - `Rc<Cell<Option<WaterSignals>>>` - Shared cell storing `/water` reactive signals.
    /// - `GameAudioSession` - Shared cross-platform procedural game audio session.
    ///
    /// # Returns
    ///
    /// - `Self` - Uninitialized lazy liquid scene wrapper.
    #[must_use]
    pub(crate) fn create_deferred(
        scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>>,
        signals_cell: Rc<Cell<Option<WaterSignals>>>,
        game_audio: GameAudioSession,
    ) -> Self {
        Self {
            scene_cell,
            signals_cell,
            stats_throttle_tick: Rc::new(Cell::new(0)),
            game_audio,
            audio_bus: Rc::new(RefCell::new(AudioBus::default())),
            prev_tilt_deg: Rc::new(Cell::new(0.0)),
            prev_pointer_down: Rc::new(Cell::new(false)),
            prev_pointer_pos: Rc::new(Cell::new(Point::default())),
            droplet_cooldown: Rc::new(Cell::new(0.0)),
            slosh_cooldown: Rc::new(Cell::new(0.0)),
            water_pointer_state: None,
        }
    }

    /// Publishes `next` into the `/water` telemetry signal immediately when physical state changed, throttling timing-only jitter updates to once every 10 frames.
    ///
    /// # Arguments
    ///
    /// - `GyroLiquidStats` - Latest liquid physics and frame-timing snapshot.
    fn sync_water_stats_throttled(&self, next: GyroLiquidStats) {
        let Some(sig) = self.get_signals_cell().get() else {
            return;
        };
        let stats_sig: Signal<GyroLiquidStats> = sig.get_stats();
        let prev: GyroLiquidStats = stats_sig.get_untracked();
        let state_changed: bool = prev.get_sensor_active() != next.get_sensor_active()
            || prev.get_particle_count() != next.get_particle_count()
            || prev.get_buoyant_body_count() != next.get_buoyant_body_count()
            || prev.get_bubble_count() != next.get_bubble_count()
            || (prev.get_tilt_angle_deg() - next.get_tilt_angle_deg()).abs() > 0.25
            || (prev.get_gravity_x() - next.get_gravity_x()).abs() > 0.15
            || (prev.get_gravity_y() - next.get_gravity_y()).abs() > 0.15
            || (prev.get_fill_ratio() - next.get_fill_ratio()).abs() > 0.005
            || (prev.get_kinetic_energy_mj() - next.get_kinetic_energy_mj()).abs() > 0.08;
        let tick: u8 = self.get_stats_throttle_tick().get().wrapping_add(1);
        if state_changed || tick >= 12 {
            self.get_stats_throttle_tick().set(0);
            let _: bool = stats_sig.set_if_changed(next);
        } else {
            self.get_stats_throttle_tick().set(tick);
        }
    }

    /// Builds the maximum-fidelity SI PBF liquid ocean configuration with 4 substeps, 6 Jacobi solver iterations, full `FLUID_MAX_PARTICLES` density, and buoyant bodies enabled.
    ///
    /// # Returns
    ///
    /// - `GyroLiquidConfig` - Maximum-quality liquid simulation configuration.
    #[must_use]
    pub(crate) fn max_quality_config() -> GyroLiquidConfig {
        let mut config_spec: GyroLiquidConfig = GyroLiquidConfig::default();
        config_spec
            .set_substeps(2)
            .set_solver_iterations(4)
            .set_base_particle_count(480)
            .set_buoyant_bodies_enabled(true);
        config_spec
    }

    /// Returns the active `GyroLiquidGameScene`, initializing it lazily on first access.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lazy water scene reference.
    ///
    /// # Returns
    ///
    /// - `GyroLiquidGameScene` - Active shareable liquid physics scene handle.
    #[must_use]
    pub(crate) fn ensure_scene(&self) -> GyroLiquidGameScene {
        let existing_opt: Option<GyroLiquidGameScene> =
            if let Ok(guard) = self.get_scene_cell().try_borrow() {
                guard.as_ref().cloned()
            } else {
                None
            };
        if let Some(existing) = existing_opt {
            return existing;
        }
        let created: GyroLiquidGameScene =
            GyroLiquidGameScene::with_config(Self::max_quality_config());
        if let Ok(mut slot) = self.get_scene_cell().try_borrow_mut() {
            *slot = Some(created.clone());
        }
        created
    }
}

/// `GameScene` delegation forwarding fixed physics steps and zero-copy optical rendering to the lazily initialized `GyroLiquidGameScene`.
impl GameScene for LazyWaterScene {
    /// Steps the SI PBF liquid simulation and mirrors live `GyroLiquidStats` into `/water` signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lazy water scene wrapper.
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Real-time polled pointer and keyboard input state.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let mut scene: GyroLiquidGameScene = self.ensure_scene();
        let mods: Modifiers = input.get_modifiers();
        let no_mods: bool = !mods.get_ctrl() && !mods.get_meta() && !mods.get_alt();
        let allow_shortcuts: bool =
            no_mods && (EuvOverlayStack::active_count() == 0 || EuvOverlayStack::has_fullscreen());
        let mut splash_triggered: bool = false;
        let mut splash_strength: f32 = 0.0;
        if allow_shortcuts {
            if input.is_key_just_pressed(KeyCode::Character('q'))
                || input.is_key_just_pressed(KeyCode::Character('Q'))
            {
                scene.set_sensor_mode(FluidSensorMode::VirtualTilt);
                scene.rotate_container_by(-PI * 0.5);
                splash_triggered = true;
                splash_strength = 0.72;
            }
            if input.is_key_just_pressed(KeyCode::Character('e'))
                || input.is_key_just_pressed(KeyCode::Character('E'))
            {
                scene.set_sensor_mode(FluidSensorMode::VirtualTilt);
                scene.rotate_container_by(PI * 0.5);
                splash_triggered = true;
                splash_strength = 0.72;
            }
            if (input.is_key_just_pressed(KeyCode::Character('f'))
                || input.is_key_just_pressed(KeyCode::Character('F')))
                && let Some(sig) = self.get_signals_cell().get()
            {
                let fs_sig: Signal<bool> = sig.get_fullscreen_open();
                let next_open: bool = !fs_sig.get_untracked();
                let _: bool = fs_sig.set_if_changed(next_open);
            }
            if input.is_key_just_pressed(KeyCode::Space) {
                scene.apply_shake_impulse(0.0, 14.0);
                splash_triggered = true;
                splash_strength = 0.92;
            }
        }
        scene.fixed_update(dt, input);
        let live_stats: GyroLiquidStats = scene.stats();
        let safe_dt: f32 = dt.clamp(0.004, 0.05);
        let drop_cd: f32 = (self.get_droplet_cooldown().get() - safe_dt).max(0.0);
        let slosh_cd: f32 = (self.get_slosh_cooldown().get() - safe_dt).max(0.0);
        self.get_droplet_cooldown().set(drop_cd);
        self.get_slosh_cooldown().set(slosh_cd);
        let (ptr_down, ptr_pos, pending_water_click): (bool, Point, bool) =
            if let Some(ptr_cell) = self.try_get_water_pointer_state() {
                let mut wp: Game2dPointerState = ptr_cell.get();
                let clicked: bool = wp.get_pending_click();
                if clicked {
                    wp.set_pending_click(false);
                    ptr_cell.set(wp);
                }
                (
                    wp.get_valid() && wp.get_active(),
                    wp.get_position(),
                    clicked,
                )
            } else {
                (
                    input.get_buttons_down().get_mask() != 0,
                    input.get_pointer_position(),
                    false,
                )
            };
        let prev_down: bool = self.get_prev_pointer_down().replace(ptr_down);
        let prev_pos: Point = self.get_prev_pointer_pos().replace(ptr_pos);
        let cur_tilt: f32 = live_stats.get_tilt_angle_deg();
        let prev_tilt: f32 = self.get_prev_tilt_deg().replace(cur_tilt);
        let tilt_rate: f32 = ((cur_tilt - prev_tilt).abs() / safe_dt).clamp(0.0, 240.0);
        let kinetic_norm: f32 = (live_stats.get_kinetic_energy_mj() / 18.0).clamp(0.0, 1.0);
        let mut stir_speed: f32 = 0.0;
        if pending_water_click || (ptr_down && !prev_down) {
            splash_triggered = true;
            splash_strength = splash_strength.max(0.65);
        } else if ptr_down {
            let dx: f32 = ptr_pos.get_x() - prev_pos.get_x();
            let dy: f32 = ptr_pos.get_y() - prev_pos.get_y();
            stir_speed = (dx.hypot(dy) / safe_dt).clamp(0.0, 1_200.0);
        }
        if let Ok(mut bus) = self.get_audio_bus().try_borrow_mut() {
            if splash_triggered {
                bus.play(
                    SoundCue::WaterSplash,
                    splash_strength,
                    0.0,
                    0.95 + kinetic_norm * 0.2,
                );
            }
            if stir_speed > 95.0 && drop_cd <= 0.0 {
                let pitch: f32 = (0.85 + (stir_speed / 900.0) * 0.55).clamp(0.8, 1.5);
                let vol: f32 = (0.28 + (stir_speed / 900.0) * 0.35).clamp(0.25, 0.65);
                bus.play(SoundCue::WaterDroplet, vol, 0.0, pitch);
                self.get_droplet_cooldown().set(0.11);
            }
            if tilt_rate > 38.0 && slosh_cd <= 0.0 {
                let slosh_vol: f32 = (0.35 + (tilt_rate / 180.0) * 0.45).clamp(0.35, 0.80);
                bus.play(
                    SoundCue::WaterSlosh,
                    slosh_vol,
                    0.0,
                    0.9 + kinetic_norm * 0.25,
                );
                self.get_slosh_cooldown().set(0.32);
            }
            let _: usize = self.get_game_audio().ingest_bus(&mut bus);
        }
        let slosh_bed: f32 =
            ((tilt_rate / 120.0) * 0.55 + kinetic_norm * 0.45 + (stir_speed / 800.0) * 0.35)
                .clamp(0.0, 1.0);
        self.get_game_audio()
            .set_continuous_bed(ContinuousAudioBed::water(0.36, slosh_bed));
        let _: usize = self.get_game_audio().pump_frame(safe_dt);
        self.sync_water_stats_throttled(live_stats);
    }

    /// Renders the optical liquid frame into `ctx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lazy water scene wrapper.
    /// - `f32` - Interpolation alpha in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Active viewport draw surface.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let mut scene: GyroLiquidGameScene = self.ensure_scene();
        scene.render(alpha, ctx);
    }
}

/// Lazy constructor for `BlenderStudioSignals`.
impl BlenderStudioSignals {
    /// Materializes all `/blender` Studio & Massive-Asset Streaming Stress Lab reactive signals on first visit.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `/blender` signal group.
    #[must_use]
    pub(crate) fn create() -> Self {
        let mut stress_cam: EuvViewport3DCameraState = EuvViewport3DCameraState::default();
        let _: &mut EuvViewport3DCameraState = stress_cam
            .set_target(Vec3::new(0.0, 1.2, 0.0))
            .set_distance(16.0)
            .set_pitch_rad(-0.36);
        Self {
            active_tab: Signal::new(0),
            preset_idx: Signal::new(0),
            debug_view_idx: Signal::new(0),
            debug_view: Signal::new(EuvViewport3DDebugView::LitPbr),
            camera: Signal::new(EuvViewport3DCameraState::default()),
            stress_camera: Signal::new(stress_cam),
            active_camera: Signal::new(None),
            fullscreen_open: Signal::new(false),
            stress_fullscreen_open: Signal::new(false),
            picked_hit: Signal::new(None),
            selected_node: Signal::new(None),
            scene_summary: Signal::new(EuvViewport3DSceneSummary::default()),
            anim_state: Signal::new(EuvViewport3DAnimState::default()),
            morph_weight: Signal::new(0.25),
            skinning_dqs: Signal::new(false),
            mat_metallic: Signal::new(0.06),
            mat_roughness: Signal::new(0.20),
            mat_clearcoat: Signal::new(0.80),
            mat_emissive: Signal::new(0.0),
            mat_tint_idx: Signal::new(0),
            col_hero_visible: Signal::new(true),
            col_props_visible: Signal::new(true),
            fly_through: Signal::new(false),
            vram_budget_idx: Signal::new(1),
            telemetry: Signal::new(BlenderStudioTelemetry::default()),
            status_line: Signal::new(BLENDER_DEFAULT_STATUS.to_string()),
        }
    }
}

/// Construction, lazy signal accessors, async preloaders, and lifecycle helpers for `ShowcaseState`.
impl ShowcaseState {
    /// Initializes a minimal-boot `ShowcaseState` bound directly to `hub` without allocating discarded hubs or managers.
    ///
    /// # Arguments
    ///
    /// - `DynamicUpdateHub` - Active `App` dynamic update hub to attach directly.
    /// - `bool` - When `true`, offloads heavy `/media`, `/dynamic`, and `/game3d` route payloads onto background worker threads on native targets.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized reactive showcase state with only core shell signals allocated at boot.
    #[must_use]
    pub fn new_with_hub(hub: DynamicUpdateHub, bg_workers: bool) -> Self {
        Self::with_game_audio(hub, bg_workers, GameAudioSession::new())
    }

    /// Installs one audio session shared by all deferred game scenes and their controls.
    ///
    /// # Arguments
    ///
    /// - `DynamicUpdateHub` - Application update coordinator.
    /// - `bool` - Whether to offload CPU-heavy scene preparation.
    /// - `GameAudioSession` - Live output or an explicitly headless mixer.
    ///
    /// # Returns
    ///
    /// - `Self` - Reactive state owning the shared session.
    pub(crate) fn with_game_audio(
        hub: DynamicUpdateHub,
        bg_workers: bool,
        game_audio: GameAudioSession,
    ) -> Self {
        let (state_scope, _): (Scope, ()) = Scope::run(|_: Scope| {});
        let game_playability_stats: Rc<Cell<Game2dPlayabilityStats>> =
            Rc::new(Cell::new(Game2dPlayabilityStats::default()));
        let game_pointer_state: Rc<Cell<Game2dPointerState>> =
            Rc::new(Cell::new(Game2dPointerState::default()));
        let game_stats_install: Rc<Cell<Game2dPlayabilityStats>> = game_playability_stats.clone();
        let game_pointer_install: Rc<Cell<Game2dPointerState>> = game_pointer_state.clone();
        let game_audio_2d: GameAudioSession = game_audio.clone();
        let game_audio_3d: GameAudioSession = game_audio.clone();
        let game_audio_water: GameAudioSession = game_audio.clone();
        let game_fullscreen_open_cell: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
        let fs_cell_2d: Rc<Cell<Option<Signal<bool>>>> = Rc::clone(&game_fullscreen_open_cell);
        let deferred_game2d: DeferredGameScene<DemoPhysicsScene, ()> = DeferredGameScene::new(
            {
                let mut item_val: DeferredSceneConfig =
                    DeferredSceneConfig::new(HUD_2D_LOADING_TITLE);
                let _: &mut DeferredSceneConfig = item_val.set_background_loading(false);
                item_val
            },
            || {},
            move |(): ()| -> DemoPhysicsScene {
                let mut arena: DemoPhysicsScene = DemoPhysicsScene::create_arena();
                arena.set_playability_stats(game_stats_install.clone());
                arena.set_pointer_state(game_pointer_install.clone());
                arena.set_fullscreen_open_cell(fs_cell_2d);
                arena.set_game_audio(game_audio_2d);
                arena
            },
        );
        let game_host: GameEngineHost = GameEngineHost::new(deferred_game2d, 1.0 / 60.0)
            .with_resume_defer_frames(DEFAULT_DEFERRED_RESUME_FRAMES);
        game_host.freeze();
        let engine3d_signals: Rc<Cell<Option<Engine3dSignals>>> = Rc::new(Cell::new(None));
        let bg_workers_enabled: Rc<Cell<bool>> = Rc::new(Cell::new(bg_workers));
        let signals_3d_install: Rc<Cell<Option<Engine3dSignals>>> = Rc::clone(&engine3d_signals);
        let signals_3d_state: Rc<Cell<Option<Engine3dSignals>>> = Rc::clone(&engine3d_signals);
        let deferred_game3d: DeferredGameScene<DemoOpenWorld3DScene, OpenWorldCityBundle3D> =
            DeferredGameScene::new(
                DeferredSceneConfig::new(HUD_3D_LOADING_TITLE),
                DemoOpenWorld3DScene::build_city_bundle,
                move |bundle: OpenWorldCityBundle3D| -> DemoOpenWorld3DScene {
                    DemoOpenWorld3DScene::from_hydrated_bundle(
                        signals_3d_install,
                        state_scope,
                        bundle,
                        game_audio_3d,
                    )
                },
            )
            .with_fast_ready_check(World3D::is_open_world_city_template_ready)
            .with_bg_enabled_flag(Rc::clone(&bg_workers_enabled))
            .with_on_state_change(move |phase: DeferredSceneState| {
                let group: Engine3dSignals =
                    Engine3dSignals::get_or_init(signals_3d_state.as_ref(), state_scope);
                let next_status: &str = match phase {
                    DeferredSceneState::Ready => DEFAULT_ENGINE3D_STATUS,
                    DeferredSceneState::Deferred | DeferredSceneState::Loading => {
                        STATUS_ENGINE3D_LOADING
                    }
                };
                let _: bool = group
                    .get_engine3d_import_status()
                    .set_if_changed(next_status.to_string());
            });
        let game3d_host: GameEngineHost = GameEngineHost::new(deferred_game3d, 1.0 / 60.0)
            .with_resume_defer_frames(DEFAULT_DEFERRED_RESUME_FRAMES);
        game3d_host.freeze();
        let water_scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>> =
            Rc::new(RefCell::new(None));
        let water_signals: Rc<Cell<Option<WaterSignals>>> = Rc::new(Cell::new(None));
        let water_motion_sig: Rc<Cell<Option<Signal<DeviceMotionSample>>>> =
            Rc::new(Cell::new(None));
        let water_pointer_state: Rc<Cell<Game2dPointerState>> =
            Rc::new(Cell::new(Game2dPointerState::default()));
        let water_cell_install: Rc<RefCell<Option<GyroLiquidGameScene>>> =
            Rc::clone(&water_scene_cell);
        let water_sigs_install: Rc<Cell<Option<WaterSignals>>> = Rc::clone(&water_signals);
        let water_motion_install: Rc<Cell<Option<Signal<DeviceMotionSample>>>> =
            Rc::clone(&water_motion_sig);
        let water_ptr_install: Rc<Cell<Game2dPointerState>> = Rc::clone(&water_pointer_state);
        let deferred_water: DeferredGameScene<LazyWaterScene, GyroLiquidConfig> =
            DeferredGameScene::new(
                {
                    let mut item_val: DeferredSceneConfig =
                        DeferredSceneConfig::new(HUD_WATER_LOADING_TITLE);
                    let _: &mut DeferredSceneConfig = item_val.set_background_loading(false);
                    item_val
                },
                LazyWaterScene::max_quality_config,
                move |cfg: GyroLiquidConfig| -> LazyWaterScene {
                    let mut hydrated: LazyWaterScene = LazyWaterScene::create_hydrated(
                        cfg,
                        water_cell_install,
                        water_sigs_install,
                        water_motion_install,
                        game_audio_water,
                    );
                    let _: &mut LazyWaterScene =
                        hydrated.set_water_pointer_state(Some(water_ptr_install));
                    hydrated
                },
            );
        let water_host: GameEngineHost = GameEngineHost::new(deferred_water, 1.0 / 60.0)
            .with_resume_defer_frames(DEFAULT_DEFERRED_RESUME_FRAMES);
        water_host.freeze();
        let blender_runtime_cell: Rc<RefCell<Option<BlenderStudioRuntime>>> =
            Rc::new(RefCell::new(None));
        let blender_handles: BlenderViewportHandles = BlenderViewportHandles {
            studio_world: Rc::new(RefCell::new(World3D::default())),
            stress_world: Rc::new(RefCell::new(World3D::default())),
            upload_belt: Rc::new(RefCell::new(GpuUploadBelt::default())),
            last_pbr_stats: Rc::new(Cell::new(GpuPbrCullStats::default())),
        };
        let blender_obj_metrics_sig: Rc<Cell<Option<Signal<BlenderObjectMetrics>>>> =
            Rc::new(Cell::new(None));
        let blender_signals: Rc<Cell<Option<BlenderStudioSignals>>> = Rc::new(Cell::new(None));
        let blender_rt_install: Rc<RefCell<Option<BlenderStudioRuntime>>> =
            Rc::clone(&blender_runtime_cell);
        let blender_handles_install: BlenderViewportHandles = blender_handles.clone();
        let blender_sigs_install: Rc<Cell<Option<BlenderStudioSignals>>> =
            Rc::clone(&blender_signals);
        let blender_metrics_install: Rc<Cell<Option<Signal<BlenderObjectMetrics>>>> =
            Rc::clone(&blender_obj_metrics_sig);
        let deferred_blender: DeferredGameScene<
            LazyBlenderStudioScene,
            (World3D, Vec<usize>, String, String),
        > = DeferredGameScene::new(
            DeferredSceneConfig::new(HUD_BLENDER_LOADING_TITLE),
            || -> (World3D, Vec<usize>, String, String) {
                build_studio_preset_world_detailed(BlenderStudioPreset::CeramicMug)
            },
            move |prepared: (World3D, Vec<usize>, String, String)| -> LazyBlenderStudioScene {
                let mut init_sync: Option<(
                    EuvViewport3DSceneSummary,
                    String,
                    BlenderStudioTelemetry,
                    BlenderObjectMetrics,
                )> = None;
                if let Ok(mut slot) = blender_rt_install.try_borrow_mut()
                    && slot.is_none()
                {
                    let mut created: BlenderStudioRuntime =
                        BlenderStudioRuntime::from_prepared_into_handles(
                            &blender_handles_install,
                            prepared,
                        );
                    let metrics_snap: BlenderObjectMetrics = created.current_object_metrics();
                    if let Some(metrics_sig) = blender_metrics_install.get() {
                        created.attach_object_metrics_signal(metrics_sig);
                    }
                    let summary: EuvViewport3DSceneSummary =
                        if let Ok(world_guard) = created.get_studio_world().try_borrow() {
                            EuvViewport3DSceneSummary::from_world(&world_guard)
                        } else {
                            EuvViewport3DSceneSummary::default()
                        };
                    let prov: String = created.get_provenance_summary().clone();
                    let tele: BlenderStudioTelemetry = created.get_telemetry();
                    init_sync = Some((summary, prov, tele, metrics_snap));
                    *slot = Some(created);
                }
                if let Some((summary, prov, tele, metrics_snap)) = init_sync {
                    if let Some(metrics_sig) = blender_metrics_install.get() {
                        let _: bool = metrics_sig.set_if_changed(metrics_snap);
                    }
                    if let Some(group) = blender_sigs_install.get() {
                        let _: bool = group.get_scene_summary().set(summary);
                        let _: bool = group.get_status_line().set_if_changed(prov);
                        let _: bool = group.get_telemetry().set_if_changed(tele);
                        apply_studio_camera_preset(
                            group.get_camera(),
                            group.get_active_camera(),
                            blender_handles_install.get_studio_world(),
                            BlenderStudioCameraPreset::HeroThreeQuarter,
                        );
                    }
                    Context::notify_frame_needed();
                }
                LazyBlenderStudioScene::create_deferred(blender_rt_install, blender_sigs_install)
            },
        )
        .with_bg_enabled_flag(Rc::clone(&bg_workers_enabled))
        .with_loading_renderer(|_: &mut GameRenderContext<'_>, _: DeferredSceneState| {});
        let blender_host: GameEngineHost = GameEngineHost::new(deferred_blender, 1.0 / 60.0)
            .with_resume_defer_frames(DEFAULT_DEFERRED_RESUME_FRAMES);
        blender_host.freeze();
        let router: EuvRouter = EuvRouter::new(ROUTE_OVERVIEW)
            .with_default_retention(PageRetention::Freeze)
            .with_dynamic_hub(hub.clone());
        let wasm_registry: RegistryWasmFetcher = RegistryWasmFetcher::default();
        let wasm_manager: WasmDynamicManager = WasmDynamicManager::new(
            hub.clone(),
            Rc::new(wasm_registry.clone()),
            WasmSandboxConfig::default(),
        );
        let guest_mgr: GuestHotSwapManager = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut mgr: GuestHotSwapManager =
                    GuestHotSwapManager::new(GuestRuntimeConfig::default());
                if let Ok(key_raw) = env::var(ENV_SHOWCASE_UPDATE_SIGNING_KEY) {
                    let trimmed: &str = key_raw.trim();
                    if !trimmed.is_empty() {
                        mgr = mgr.with_signature_key(trimmed.as_bytes().to_vec());
                    }
                }
                mgr
            }
            #[cfg(target_arch = "wasm32")]
            {
                GuestHotSwapManager::new(GuestRuntimeConfig::default())
            }
        };
        let guest_hot_swap: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(guest_mgr));
        let mut release_ctrl: ReleaseUpdateController = ReleaseUpdateController::new(
            SHOWCASE_RELEASE_REPO.to_string(),
            SHOWCASE_RELEASE_VERSION.to_string(),
        );
        release_ctrl.set_notification_target(SHOWCASE_UPDATE_NOTIF_TARGET.to_string());
        release_ctrl.bind_guest_hot_swap(Rc::clone(&guest_hot_swap));
        let _: Option<ReleaseUpdateSnapshot> = release_ctrl.restore_persisted_app_wasm();
        let release_update_snapshot: Signal<ReleaseUpdateSnapshot> =
            Signal::new(release_ctrl.snapshot());
        let release_updater: Rc<RefCell<ReleaseUpdateController>> =
            Rc::new(RefCell::new(release_ctrl));
        let (
            default_active_backend,
            default_rec_backend,
            default_cpu_mirror,
            default_timing,
            default_upload,
        ): (&str, &str, bool, &str, &str) =
            Self::default_adaptive_render_profile(Context::current_platform());
        let state: Self = Self {
            route: Signal::new(ROUTE_OVERVIEW.to_string()),
            locale: Signal::new(SHOWCASE_DEFAULT_LOCALE.to_string()),
            state_scope,
            theme: UiThemeState::new_with_preference(
                DesignScheme::default(),
                ThemeModePreference::System,
                false,
            ),
            game_host,
            game3d_host,
            water_host,
            blender_host,
            input_focus_opt_out: Rc::new(Cell::new(false)),
            input_focus_handler_nodes: Rc::new(RefCell::new(Vec::new())),
            primary_game_viewports: Rc::new(RefCell::new(Vec::new())),
            game_playability_stats,
            game_pointer_state,
            water_pointer_state,
            persisted_ctx: Rc::new(RefCell::new(None)),
            saved_settings_cache: Rc::new(Cell::new(ShowcasePersistedSettings::default())),
            engine3d_persist_bound: Rc::new(Cell::new(false)),
            water_persist_bound: Rc::new(Cell::new(false)),
            game_audio,
            game_audio_muted: Signal::new(false),
            blender_runtime_cell,
            blender_handles,
            blender_obj_metrics_sig,
            water_scene_cell,
            water_motion_sig,
            dynamic_hub: hub,
            wasm_registry,
            wasm_manager,
            release_updater,
            guest_hot_swap,
            release_update_snapshot,
            cmd_palette_open: Signal::new(false),
            cmd_palette_query: Signal::new(String::new()),
            auto_hide_chrome: Signal::new(true),
            show_fps_hud: Signal::new(true),
            swipe_routing: Signal::new(true),
            reduced_motion: Signal::new(false),
            adaptive_auto_switch: Signal::new(false),
            adaptive_active_backend: Signal::new(default_active_backend.to_string()),
            adaptive_recommended_backend: Signal::new(default_rec_backend.to_string()),
            adaptive_cpu_mirror_active: Signal::new(default_cpu_mirror),
            adaptive_present_timing_source: Signal::new(default_timing.to_string()),
            adaptive_upload_strategy: Signal::new(default_upload.to_string()),
            adaptive_handoff_attempts: Signal::new(0),
            adaptive_handoff_successes: Signal::new(0),
            adaptive_handoff_aborts: Signal::new(0),
            router,
            router_ready: Rc::new(Cell::new(false)),
            lifecycle_mounts: Signal::new(0),
            lifecycle_freezes: Signal::new(0),
            lifecycle_resumes: Signal::new(0),
            lifecycle_destroys: Signal::new(0),
            lifecycle_last_event: Signal::new(DEFAULT_LIFECYCLE_BOOT.to_string()),
            system_event_log: Signal::new(vec![DEFAULT_SYS_EVENT_LOG.to_string()]),
            system_event_count: Signal::new(0),
            bg_frozen: Signal::new(false),
            bg_freeze_count: Signal::new(0),
            bg_restore_count: Signal::new(0),
            bg_snap_game2d_running: Rc::new(Cell::new(false)),
            bg_snap_game3d_running: Rc::new(Cell::new(false)),
            bg_snap_water_running: Rc::new(Cell::new(false)),
            bg_snap_blender_running: Rc::new(Cell::new(false)),
            bg_snap_gif_playing: Rc::new(Cell::new(false)),
            bg_snap_live_playing: Rc::new(Cell::new(false)),
            bg_snap_video_playing: Rc::new(Cell::new(false)),
            bg_snap_audio_playing: Rc::new(Cell::new(false)),
            media_loaded: Rc::new(Cell::new(false)),
            wasm_registry_loaded: Rc::new(Cell::new(false)),
            stress_loaded: Rc::new(Cell::new(false)),
            charts_loaded: Rc::new(Cell::new(false)),
            bg_workers_enabled,
            default_host_plat_idx: Rc::new(Cell::new(0)),
            system_prefers_dark_cached: Rc::new(Cell::new(false)),
            reactive_signals: Rc::new(Cell::new(None)),
            render_window_signals: Rc::new(Cell::new(None)),
            forms_signals: Rc::new(Cell::new(None)),
            overlays_signals: Rc::new(Cell::new(None)),
            data_signals: Rc::new(Cell::new(None)),
            engine3d_signals,
            dynamic_signals: Rc::new(Cell::new(None)),
            lab_signals: Rc::new(Cell::new(None)),
            media_signals: Rc::new(Cell::new(None)),
            markdown_signals: Rc::new(Cell::new(None)),
            stress_signals: Rc::new(Cell::new(None)),
            stress_queue: Rc::new(RefCell::new(StressSerialQueueState::default())),
            charts_signals: Rc::new(Cell::new(None)),
            water_signals,
            blender_signals,
            game_fullscreen_open_cell,
        };
        state.wire_dynamic_hub_actions();
        state
    }

    /// Records the host platform index without eagerly materializing `/window` signals at boot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `usize` - Host platform index (`0..7`).
    pub fn set_default_host_platform_idx(&self, idx: usize) {
        self.get_default_host_plat_idx().set(idx);
        if let Some(rw) = self.get_render_window_signals().get() {
            let _: bool = rw.get_os_target_platform_idx().set_if_changed(idx);
        }
    }

    /// Enables or disables off-main-thread background worker loading for heavy showcase routes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `bool` - `true` to enable background worker threads on native targets.
    pub fn set_bg_workers_enabled(&self, enabled: bool) {
        self.get_bg_workers_enabled().set(enabled);
    }

    /// Resolves honest baseline adaptive render diagnostics for `platform` without faking unverified GPU direct present or hardware compositor timing.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active host platform classification.
    ///
    /// # Returns
    ///
    /// - `(&'static str, &'static str, bool, &'static str, &'static str)` - `(active_backend, recommended_backend, cpu_mirror_active, timing_source, upload_strategy)`.
    #[must_use]
    fn default_adaptive_render_profile(
        platform: PlatformKind,
    ) -> (&'static str, &'static str, bool, &'static str, &'static str) {
        let config_spec: RenderConfig = RenderConfig::default();
        let direct_gpu: bool = config_spec.get_direct_gpu_present();
        match platform {
            PlatformKind::MacOs | PlatformKind::Ios | PlatformKind::IpadOs => {
                if direct_gpu {
                    (
                        ADAPTIVE_BACKEND_METAL_DIRECT,
                        ADAPTIVE_BACKEND_METAL_DIRECT,
                        false,
                        ADAPTIVE_TIMING_COMPOSITOR,
                        ADAPTIVE_UPLOAD_DIRECT_GPU,
                    )
                } else {
                    (
                        ADAPTIVE_BACKEND_SOFTWARE_CPU,
                        ADAPTIVE_BACKEND_METAL_DIRECT,
                        true,
                        ADAPTIVE_TIMING_PROXY,
                        ADAPTIVE_UPLOAD_MULTI_RECT,
                    )
                }
            }
            PlatformKind::Android | PlatformKind::HarmonyOs => {
                if direct_gpu {
                    (
                        ADAPTIVE_BACKEND_GLES3_DIRECT,
                        ADAPTIVE_BACKEND_GLES3_DIRECT,
                        false,
                        ADAPTIVE_TIMING_COMPOSITOR,
                        ADAPTIVE_UPLOAD_DIRECT_GPU,
                    )
                } else {
                    (
                        ADAPTIVE_BACKEND_SOFTWARE_CPU,
                        ADAPTIVE_BACKEND_GLES3_DIRECT,
                        true,
                        ADAPTIVE_TIMING_PROXY,
                        ADAPTIVE_UPLOAD_MULTI_RECT,
                    )
                }
            }
            PlatformKind::Windows => {
                if direct_gpu {
                    (
                        ADAPTIVE_BACKEND_D3D11_DIRECT,
                        ADAPTIVE_BACKEND_D3D11_DIRECT,
                        false,
                        ADAPTIVE_TIMING_COMPOSITOR,
                        ADAPTIVE_UPLOAD_DIRECT_GPU,
                    )
                } else {
                    (
                        ADAPTIVE_BACKEND_SOFTWARE_CPU,
                        ADAPTIVE_BACKEND_D3D11_DIRECT,
                        true,
                        ADAPTIVE_TIMING_PROXY,
                        ADAPTIVE_UPLOAD_MULTI_RECT,
                    )
                }
            }
            PlatformKind::Linux => {
                if direct_gpu {
                    (
                        ADAPTIVE_BACKEND_VULKAN_DIRECT,
                        ADAPTIVE_BACKEND_VULKAN_DIRECT,
                        false,
                        ADAPTIVE_TIMING_COMPOSITOR,
                        ADAPTIVE_UPLOAD_DIRECT_GPU,
                    )
                } else {
                    (
                        ADAPTIVE_BACKEND_SOFTWARE_CPU,
                        ADAPTIVE_BACKEND_VULKAN_DIRECT,
                        true,
                        ADAPTIVE_TIMING_PROXY,
                        ADAPTIVE_UPLOAD_MULTI_RECT,
                    )
                }
            }
            PlatformKind::Web => (
                ADAPTIVE_BACKEND_WEBGL2_UPLOAD,
                ADAPTIVE_BACKEND_WEBGL2_UPLOAD,
                true,
                ADAPTIVE_TIMING_PROXY,
                ADAPTIVE_UPLOAD_MULTI_RECT,
            ),
            PlatformKind::Terminal | PlatformKind::TerminalCli => (
                ADAPTIVE_BACKEND_TERMINAL,
                ADAPTIVE_BACKEND_TERMINAL,
                false,
                ADAPTIVE_TIMING_UNOBSERVABLE,
                ADAPTIVE_UPLOAD_NONE,
            ),
            PlatformKind::Wearable
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp
            | PlatformKind::Headless => (
                ADAPTIVE_BACKEND_SOFTWARE_CPU,
                ADAPTIVE_BACKEND_SOFTWARE_CPU,
                true,
                ADAPTIVE_TIMING_PROXY,
                ADAPTIVE_UPLOAD_MULTI_RECT,
            ),
        }
    }

    /// Synchronizes live adaptive render router telemetry into reactive `/settings` diagnostics signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&str` - Active backend display label.
    /// - `&str` - Recommended backend display label.
    /// - `bool` - Whether a CPU software mirror is active.
    /// - `&str` - Honest presentation timing source label.
    /// - `&str` - Active upload/submission strategy label.
    /// - `(u64, u64, u64)` - `(attempts, successes, aborts)` handoff counters.
    pub fn sync_adaptive_render_diagnostics(
        &self,
        active_backend: &str,
        recommended_backend: &str,
        cpu_mirror_active: bool,
        timing_source: &str,
        upload_strategy: &str,
        handoff_counts: (u64, u64, u64),
    ) {
        ReactiveRuntime::batch(|| {
            let _: bool = self
                .get_adaptive_active_backend()
                .set_if_changed(active_backend.to_string());
            let _: bool = self
                .get_adaptive_recommended_backend()
                .set_if_changed(recommended_backend.to_string());
            let _: bool = self
                .get_adaptive_cpu_mirror_active()
                .set_if_changed(cpu_mirror_active);
            let _: bool = self
                .get_adaptive_present_timing_source()
                .set_if_changed(timing_source.to_string());
            let _: bool = self
                .get_adaptive_upload_strategy()
                .set_if_changed(upload_strategy.to_string());
            let _: bool = self
                .get_adaptive_handoff_attempts()
                .set_if_changed(handoff_counts.0);
            let _: bool = self
                .get_adaptive_handoff_successes()
                .set_if_changed(handoff_counts.1);
            let _: bool = self
                .get_adaptive_handoff_aborts()
                .set_if_changed(handoff_counts.2);
        });
    }

    /// Formats a human-readable backend label from a `(GraphicsBackend, RenderBackendCandidate)` pair.
    ///
    /// # Arguments
    ///
    /// - `GraphicsBackend` - Active low-level graphics API backend.
    /// - `RenderBackendCandidate` - Active or recommended adaptive render candidate.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical truthful backend label.
    #[must_use]
    fn adaptive_candidate_label(
        backend: GraphicsBackend,
        candidate: RenderBackendCandidate,
    ) -> &'static str {
        match candidate {
            RenderBackendCandidate::GpuDirect => match backend {
                GraphicsBackend::Metal => ADAPTIVE_BACKEND_METAL_DIRECT,
                GraphicsBackend::Vulkan => ADAPTIVE_BACKEND_VULKAN_DIRECT,
                GraphicsBackend::Direct3D11 | GraphicsBackend::Direct3D12 => {
                    ADAPTIVE_BACKEND_D3D11_DIRECT
                }
                GraphicsBackend::OpenGlEs => ADAPTIVE_BACKEND_GLES3_DIRECT,
                GraphicsBackend::WebGpu | GraphicsBackend::WebGl2 => ADAPTIVE_BACKEND_WEBGL2_DIRECT,
                GraphicsBackend::Canvas2d => ADAPTIVE_BACKEND_CANVAS2D,
                GraphicsBackend::SoftwareCpu | GraphicsBackend::Headless => {
                    ADAPTIVE_BACKEND_SOFTWARE_CPU
                }
            },
            RenderBackendCandidate::GpuUpload => match backend {
                GraphicsBackend::Metal => ADAPTIVE_BACKEND_METAL_UPLOAD,
                GraphicsBackend::WebGpu | GraphicsBackend::WebGl2 => ADAPTIVE_BACKEND_WEBGL2_UPLOAD,
                GraphicsBackend::Vulkan => ADAPTIVE_BACKEND_VULKAN_DIRECT,
                GraphicsBackend::Direct3D11 | GraphicsBackend::Direct3D12 => {
                    ADAPTIVE_BACKEND_D3D11_DIRECT
                }
                GraphicsBackend::OpenGlEs => ADAPTIVE_BACKEND_GLES3_DIRECT,
                GraphicsBackend::Canvas2d => ADAPTIVE_BACKEND_CANVAS2D,
                GraphicsBackend::SoftwareCpu | GraphicsBackend::Headless => {
                    ADAPTIVE_BACKEND_SOFTWARE_CPU
                }
            },
            RenderBackendCandidate::Hybrid => ADAPTIVE_BACKEND_HYBRID_SPARSE,
            RenderBackendCandidate::Software => {
                if backend == GraphicsBackend::Canvas2d {
                    ADAPTIVE_BACKEND_CANVAS2D
                } else {
                    ADAPTIVE_BACKEND_SOFTWARE_CPU
                }
            }
            RenderBackendCandidate::Terminal => ADAPTIVE_BACKEND_TERMINAL,
        }
    }

    /// Synchronizes `/settings` adaptive rollout toggle into `app`'s live `AdaptiveRenderRouter` and mirrors real `AdaptiveFrameMetrics` back into reactive signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&mut App` - Active application owning the live `Renderer` and `AdaptiveRenderRouter`.
    pub fn sync_adaptive_from_app(&self, app: &mut App) {
        let desired_mode: AdaptiveSwitchMode = if self.get_adaptive_auto_switch().get_untracked() {
            AdaptiveSwitchMode::AutoSwitch
        } else {
            AdaptiveSwitchMode::RecommendOnly
        };
        if app.adaptive_switch_mode() != desired_mode {
            app.set_adaptive_switch_mode(desired_mode);
        }
        let metrics: AdaptiveFrameMetrics = app.adaptive_frame_metrics();
        let snap: AdaptiveRouterSnapshot = metrics.get_adaptive_router();
        let backend: GraphicsBackend = app.get_renderer().get_active_backend();
        let active_label: &str =
            Self::adaptive_candidate_label(backend, snap.get_active_candidate());
        let rec_label: &str =
            Self::adaptive_candidate_label(backend, snap.get_recommended_candidate());
        let timing_label: &str = match metrics.get_present_timing_source() {
            PresentTimingSource::CompositorMeasured => ADAPTIVE_TIMING_COMPOSITOR,
            PresentTimingSource::SubmissionProxy => ADAPTIVE_TIMING_PROXY,
            PresentTimingSource::Unobservable => ADAPTIVE_TIMING_UNOBSERVABLE,
        };
        let upload_label: &str = match metrics.get_upload_strategy() {
            UploadStrategy::DirectGpu => ADAPTIVE_UPLOAD_DIRECT_GPU,
            UploadStrategy::MultiRect => ADAPTIVE_UPLOAD_MULTI_RECT,
            UploadStrategy::MergedBbox => ADAPTIVE_UPLOAD_MERGED_BBOX,
            UploadStrategy::FullFrame => ADAPTIVE_UPLOAD_FULL_FRAME,
            UploadStrategy::None => ADAPTIVE_UPLOAD_NONE,
        };
        let successes: u64 = snap.get_seamless_handoff_successes();
        let aborts: u64 = snap.get_handoff_aborts();
        let attempts: u64 = successes.saturating_add(aborts);
        self.sync_adaptive_render_diagnostics(
            active_label,
            rec_label,
            metrics.get_cpu_mirror_active(),
            timing_label,
            upload_label,
            (attempts, successes, aborts),
        );
    }

    /// Synchronizes `/settings` adaptive rollout toggle into `app`'s live `AdaptiveRenderRouter` and combines it with live Web dual-canvas handoff and `SubmissionProxy` telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&mut App` - Active WebAssembly application owning the live `Renderer` and `AdaptiveRenderRouter`.
    /// - `&ShowcaseWebDualCanvasCoordinator` - Live stacked dual-canvas coordinator snapshot.
    pub fn sync_adaptive_from_web_coordinator(
        &self,
        app: &mut App,
        coord: &ShowcaseWebDualCanvasCoordinator,
    ) {
        let desired_mode: AdaptiveSwitchMode = if self.get_adaptive_auto_switch().get_untracked() {
            AdaptiveSwitchMode::AutoSwitch
        } else {
            AdaptiveSwitchMode::RecommendOnly
        };
        if app.adaptive_switch_mode() != desired_mode {
            app.set_adaptive_switch_mode(desired_mode);
        }
        let active_path: ShowcaseWebPresentationPath = coord.get_active().get_path();
        let active_label: &str = match active_path {
            ShowcaseWebPresentationPath::GpuDirect => ADAPTIVE_BACKEND_WEBGL2_DIRECT,
            ShowcaseWebPresentationPath::GpuUpload => ADAPTIVE_BACKEND_WEBGL2_UPLOAD,
            ShowcaseWebPresentationPath::Canvas2d => ADAPTIVE_BACKEND_CANVAS2D,
        };
        let upload_label: &str = match active_path {
            ShowcaseWebPresentationPath::GpuDirect => ADAPTIVE_UPLOAD_DIRECT_GPU,
            ShowcaseWebPresentationPath::GpuUpload => ADAPTIVE_UPLOAD_MULTI_RECT,
            ShowcaseWebPresentationPath::Canvas2d => ADAPTIVE_UPLOAD_FULL_FRAME,
        };
        let timing_label: &str = match coord.get_timing_source() {
            ShowcaseWebTimingSource::SubmissionProxy => ADAPTIVE_TIMING_PROXY,
            ShowcaseWebTimingSource::Unobservable => ADAPTIVE_TIMING_UNOBSERVABLE,
        };
        let snap: AdaptiveRouterSnapshot = app.adaptive_router_snapshot();
        let successes: u64 = snap
            .get_seamless_handoff_successes()
            .saturating_add(coord.get_completed_swaps());
        let aborts: u64 = snap
            .get_handoff_aborts()
            .saturating_add(coord.get_aborted_swaps());
        let attempts: u64 = successes.saturating_add(aborts);
        self.sync_adaptive_render_diagnostics(
            active_label,
            active_label,
            coord.get_cpu_mirror_active(),
            timing_label,
            upload_label,
            (attempts, successes, aborts),
        );
    }

    /// Captures a snapshot of the five persisted showcase shell and runtime preferences without subscribing to signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `ShowcasePersistedSettings` - Current showcase settings snapshot.
    #[must_use]
    pub fn snapshot_persisted_settings(&self) -> ShowcasePersistedSettings {
        let mut snap: ShowcasePersistedSettings = self.get_saved_settings_cache().get();
        let _: &mut ShowcasePersistedSettings = snap
            .set_auto_hide_chrome(self.get_auto_hide_chrome().get_untracked())
            .set_show_fps_hud(self.get_show_fps_hud().get_untracked())
            .set_swipe_routing(self.get_swipe_routing().get_untracked())
            .set_reduced_motion(self.get_reduced_motion().get_untracked())
            .set_adaptive_auto_switch(self.get_adaptive_auto_switch().get_untracked())
            .set_game_audio_muted(self.get_game_audio_muted().get_untracked());
        if let Some(e3d) = self.get_engine3d_signals().get() {
            let scale_u16: u16 = e3d
                .get_engine3d_res_scale()
                .get_untracked()
                .round()
                .clamp(40.0, 125.0) as u16;
            let _: &mut ShowcasePersistedSettings = snap
                .set_engine3d_preset_idx(e3d.get_engine3d_preset_idx().get_untracked().min(4))
                .set_engine3d_rt_idx(e3d.get_engine3d_rt_idx().get_untracked().min(3))
                .set_engine3d_tsr_idx(e3d.get_engine3d_tsr_idx().get_untracked().min(2))
                .set_engine3d_res_scale_pct(scale_u16)
                .set_engine3d_vehicle_idx(e3d.get_engine3d_vehicle_idx().get_untracked().min(1))
                .set_engine3d_time_preset_idx(e3d.get_engine3d_time_preset_idx().get_untracked())
                .set_engine3d_weather_idx(e3d.get_engine3d_weather_idx().get_untracked())
                .set_engine3d_camera_mode(e3d.get_engine3d_camera_mode().get_untracked());
        }
        if let Some(water) = self.get_water_signals().get() {
            let fill_u8: u8 = water
                .get_fill_pct()
                .get_untracked()
                .round()
                .clamp(15.0, 90.0) as u8;
            let _: &mut ShowcasePersistedSettings = snap
                .set_water_fill_pct(fill_u8)
                .set_water_viscosity_idx(water.get_viscosity_idx().get_untracked().min(2))
                .set_water_buoyant_enabled(water.get_buoyant_enabled().get_untracked());
        }
        snap
    }

    /// Applies a `ShowcasePersistedSettings` snapshot to all reactive showcase preference signals in a single batch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `ShowcasePersistedSettings` - Settings snapshot to apply.
    pub fn apply_persisted_settings(&self, settings: ShowcasePersistedSettings) {
        self.get_saved_settings_cache().set(settings);
        ReactiveRuntime::batch(|| {
            let _: bool = self
                .get_auto_hide_chrome()
                .set_if_changed(settings.get_auto_hide_chrome());
            let _: bool = self
                .get_show_fps_hud()
                .set_if_changed(settings.get_show_fps_hud());
            let _: bool = self
                .get_swipe_routing()
                .set_if_changed(settings.get_swipe_routing());
            let _: bool = self
                .get_reduced_motion()
                .set_if_changed(settings.get_reduced_motion());
            let _: bool = self
                .get_adaptive_auto_switch()
                .set_if_changed(settings.get_adaptive_auto_switch());
            let _: bool = self
                .get_game_audio_muted()
                .set_if_changed(settings.get_game_audio_muted());
            if let Some(e3d) = self.get_engine3d_signals().get() {
                let _: bool = e3d
                    .get_engine3d_preset_idx()
                    .set_if_changed(settings.get_engine3d_preset_idx());
                let _: bool = e3d
                    .get_engine3d_rt_idx()
                    .set_if_changed(settings.get_engine3d_rt_idx());
                let _: bool = e3d
                    .get_engine3d_tsr_idx()
                    .set_if_changed(settings.get_engine3d_tsr_idx());
                let _: bool = e3d
                    .get_engine3d_res_scale()
                    .set_if_changed(f32::from(settings.get_engine3d_res_scale_pct()));
                let _: bool = e3d
                    .get_engine3d_vehicle_idx()
                    .set_if_changed(settings.get_engine3d_vehicle_idx());
                let _: bool = e3d
                    .get_engine3d_time_preset_idx()
                    .set_if_changed(settings.get_engine3d_time_preset_idx());
                let _: bool = e3d
                    .get_engine3d_weather_idx()
                    .set_if_changed(settings.get_engine3d_weather_idx());
                let _: bool = e3d
                    .get_engine3d_camera_mode()
                    .set_if_changed(settings.get_engine3d_camera_mode());
            }
            if let Some(water) = self.get_water_signals().get() {
                let _: bool = water
                    .get_fill_pct()
                    .set_if_changed(f32::from(settings.get_water_fill_pct()));
                let _: bool = water
                    .get_viscosity_idx()
                    .set_if_changed(settings.get_water_viscosity_idx());
                let _: bool = water
                    .get_buoyant_enabled()
                    .set_if_changed(settings.get_water_buoyant_enabled());
            }
        });
        ThemeTokens::set_reduced_motion(settings.get_reduced_motion());
        self.get_game_audio()
            .set_muted(settings.get_game_audio_muted());
    }

    /// Saves `next` to the bound persistence context when its fields differ from the cached snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `ShowcasePersistedSettings` - Updated settings snapshot.
    fn save_persisted_settings_if_changed(&self, next: ShowcasePersistedSettings) {
        if self.get_saved_settings_cache().replace(next) != next
            && let Ok(ctx_guard) = self.get_persisted_ctx().try_borrow()
            && let Some(persist_ctx) = ctx_guard.as_ref()
        {
            let _: bool = next.save_to_context(persist_ctx, SHOWCASE_SETTINGS_PREFS_KEY);
        }
    }

    /// Registers a reactive persistence effect for `/game3d` signals once materialized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `Engine3dSignals` - Materialized `/game3d` signal group.
    fn bind_engine3d_persistence(&self, e3d: Engine3dSignals) {
        if self.get_engine3d_persist_bound().replace(true) {
            return;
        }
        let state_ref: ShowcaseState = self.clone();
        self.get_state_scope().enter(move || {
            let _: Effect = Effect::new(move || {
                let preset_idx: usize = e3d.get_engine3d_preset_idx().get().min(4);
                let rt_idx: usize = e3d.get_engine3d_rt_idx().get().min(3);
                let tsr_idx: usize = e3d.get_engine3d_tsr_idx().get().min(2);
                let scale_pct: u16 = e3d
                    .get_engine3d_res_scale()
                    .get()
                    .round()
                    .clamp(40.0, 125.0) as u16;
                let vehicle_idx: usize = e3d.get_engine3d_vehicle_idx().get().min(1);
                let time_preset: u8 = e3d.get_engine3d_time_preset_idx().get();
                let weather_idx: u8 = e3d.get_engine3d_weather_idx().get();
                let cam_mode: u8 = e3d.get_engine3d_camera_mode().get();
                let mut next: ShowcasePersistedSettings =
                    state_ref.get_saved_settings_cache().get();
                let _: &mut ShowcasePersistedSettings = next
                    .set_engine3d_preset_idx(preset_idx)
                    .set_engine3d_rt_idx(rt_idx)
                    .set_engine3d_tsr_idx(tsr_idx)
                    .set_engine3d_res_scale_pct(scale_pct)
                    .set_engine3d_vehicle_idx(vehicle_idx)
                    .set_engine3d_time_preset_idx(time_preset)
                    .set_engine3d_weather_idx(weather_idx)
                    .set_engine3d_camera_mode(cam_mode);
                state_ref.save_persisted_settings_if_changed(next);
            });
        });
    }

    /// Registers a reactive persistence effect for `/water` signals once materialized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `WaterSignals` - Materialized `/water` signal group.
    fn bind_water_persistence(&self, water: WaterSignals) {
        if self.get_water_persist_bound().replace(true) {
            return;
        }
        let state_ref: ShowcaseState = self.clone();
        self.get_state_scope().enter(move || {
            let _: Effect = Effect::new(move || {
                let fill_pct: u8 = water.get_fill_pct().get().round().clamp(15.0, 90.0) as u8;
                let visc_idx: usize = water.get_viscosity_idx().get().min(2);
                let buoyant: bool = water.get_buoyant_enabled().get();
                let mut next: ShowcasePersistedSettings =
                    state_ref.get_saved_settings_cache().get();
                let _: &mut ShowcasePersistedSettings = next
                    .set_water_fill_pct(fill_pct)
                    .set_water_viscosity_idx(visc_idx)
                    .set_water_buoyant_enabled(buoyant);
                state_ref.save_persisted_settings_if_changed(next);
            });
        });
    }

    /// Loads persisted theme and showcase settings from `ctx`, binds live OS appearance tracking, and registers reactive persistence effects in the current scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&Context` - Active framework mounting context.
    pub fn bind_persistence(&self, ctx: &Context) {
        if let Ok(mut slot) = self.get_persisted_ctx().try_borrow_mut() {
            *slot = Some(ctx.clone());
        }
        let (_theme_prefs, _theme_fx): (UiPersistedPrefs, Effect) = self
            .get_theme()
            .enable_persistence(ctx, SHOWCASE_THEME_PREFS_KEY);
        if let Some(saved_settings) =
            ShowcasePersistedSettings::load_from_context(ctx, SHOWCASE_SETTINGS_PREFS_KEY)
        {
            self.apply_persisted_settings(saved_settings);
        }
        let sys_dark_sig: Signal<bool> = ctx.get_system_prefers_dark();
        let sys_dark_cache: Rc<Cell<bool>> = Rc::clone(self.get_system_prefers_dark_cached());
        sys_dark_cache.set(sys_dark_sig.get_untracked());
        let _: Effect = Effect::new(move || {
            sys_dark_cache.set(sys_dark_sig.get());
        });
        let auto_hide_sig: Signal<bool> = self.get_auto_hide_chrome();
        let show_fps_sig: Signal<bool> = self.get_show_fps_hud();
        let swipe_sig: Signal<bool> = self.get_swipe_routing();
        let reduced_sig: Signal<bool> = self.get_reduced_motion();
        let adaptive_sig: Signal<bool> = self.get_adaptive_auto_switch();
        let audio_muted_sig: Signal<bool> = self.get_game_audio_muted();
        let audio_session: GameAudioSession = self.get_game_audio().clone();
        let state_persist: ShowcaseState = self.clone();
        let _: Effect = Effect::new(move || {
            let muted: bool = audio_muted_sig.get();
            audio_session.set_muted(muted);
            let mut next: ShowcasePersistedSettings =
                state_persist.get_saved_settings_cache().get();
            let _: &mut ShowcasePersistedSettings = next
                .set_auto_hide_chrome(auto_hide_sig.get())
                .set_show_fps_hud(show_fps_sig.get())
                .set_swipe_routing(swipe_sig.get())
                .set_reduced_motion(reduced_sig.get())
                .set_adaptive_auto_switch(adaptive_sig.get())
                .set_game_audio_muted(muted);
            ThemeTokens::set_reduced_motion(next.get_reduced_motion());
            state_persist.save_persisted_settings_if_changed(next);
        });
        if let Some(e3d) = self.get_engine3d_signals().get() {
            self.bind_engine3d_persistence(e3d);
        }
        if let Some(water) = self.get_water_signals().get() {
            self.bind_water_persistence(water);
        }
    }

    /// Sets the showcase theme mode preference (`System`, `Light`, or `Dark`) and resolves effective `ThemeMode`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `ThemeModePreference` - Desired appearance mode preference.
    /// - `bool` - Current host OS dark-mode flag.
    pub fn set_theme_mode_preference(&self, pref: ThemeModePreference, system_prefers_dark: bool) {
        self.get_theme()
            .set_mode_preference(pref, system_prefers_dark);
    }

    /// Resets all reactive shell and runtime preferences to canonical showcase defaults.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    pub fn reset_preferences_to_defaults(&self) {
        let sys_dark: bool = self.get_system_prefers_dark_cached().get();
        let defaults: ShowcasePersistedSettings = ShowcasePersistedSettings::default();
        ReactiveRuntime::batch(|| {
            self.apply_persisted_settings(defaults);
            let _: bool = self
                .get_theme()
                .get_scheme()
                .set_if_changed(DesignScheme::default());
            self.get_theme()
                .set_mode_preference(ThemeModePreference::System, sys_dark);
        });
        if let Ok(ctx_guard) = self.get_persisted_ctx().try_borrow()
            && let Some(persist_ctx) = ctx_guard.as_ref()
        {
            let _: bool = defaults.save_to_context(persist_ctx, SHOWCASE_SETTINGS_PREFS_KEY);
        }
    }

    /// Returns the lazily initialized `/reactive` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `ReactiveSignals` - Active `/reactive` signal group.
    fn reactive_group(&self) -> ReactiveSignals {
        if let Some(existing) = self.get_reactive_signals().get() {
            return existing;
        }
        let created: ReactiveSignals = self.get_state_scope().enter(ReactiveSignals::create);
        self.get_reactive_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/render` and `/window` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `RenderWindowSignals` - Active `/render` and `/window` signal group.
    fn render_window_group(&self) -> RenderWindowSignals {
        if let Some(existing) = self.get_render_window_signals().get() {
            return existing;
        }
        let default_plat: usize = self.get_default_host_plat_idx().get();
        let created: RenderWindowSignals = self
            .get_state_scope()
            .enter(|| RenderWindowSignals::create(default_plat));
        self.get_render_window_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/forms` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `FormsSignals` - Active `/forms` signal group.
    fn forms_group(&self) -> FormsSignals {
        if let Some(existing) = self.get_forms_signals().get() {
            return existing;
        }
        let created: FormsSignals = self.get_state_scope().enter(FormsSignals::create);
        self.get_forms_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/overlays` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `OverlaysSignals` - Active `/overlays` signal group.
    fn overlays_group(&self) -> OverlaysSignals {
        if let Some(existing) = self.get_overlays_signals().get() {
            return existing;
        }
        let created: OverlaysSignals = self.get_state_scope().enter(OverlaysSignals::create);
        self.get_overlays_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/data` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `DataSignals` - Active `/data` signal group.
    fn data_group(&self) -> DataSignals {
        if let Some(existing) = self.get_data_signals().get() {
            return existing;
        }
        let created: DataSignals = self.get_state_scope().enter(DataSignals::create);
        self.get_data_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/game3d` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Engine3dSignals` - Active `/game3d` signal group.
    fn engine3d_group(&self) -> Engine3dSignals {
        if let Some(existing) = self.get_engine3d_signals().get() {
            return existing;
        }
        let created: Engine3dSignals = Engine3dSignals::get_or_init(
            self.get_engine3d_signals().as_ref(),
            self.get_state_scope(),
        );
        let saved: ShowcasePersistedSettings = self.get_saved_settings_cache().get();
        ReactiveRuntime::batch(|| {
            let _: bool = created
                .get_engine3d_preset_idx()
                .set_if_changed(saved.get_engine3d_preset_idx());
            let _: bool = created
                .get_engine3d_rt_idx()
                .set_if_changed(saved.get_engine3d_rt_idx());
            let _: bool = created
                .get_engine3d_tsr_idx()
                .set_if_changed(saved.get_engine3d_tsr_idx());
            let _: bool = created
                .get_engine3d_res_scale()
                .set_if_changed(f32::from(saved.get_engine3d_res_scale_pct()));
            let _: bool = created
                .get_engine3d_vehicle_idx()
                .set_if_changed(saved.get_engine3d_vehicle_idx());
            let _: bool = created
                .get_engine3d_time_preset_idx()
                .set_if_changed(saved.get_engine3d_time_preset_idx());
            let _: bool = created
                .get_engine3d_weather_idx()
                .set_if_changed(saved.get_engine3d_weather_idx());
            let _: bool = created
                .get_engine3d_camera_mode()
                .set_if_changed(saved.get_engine3d_camera_mode());
        });
        self.bind_engine3d_persistence(created);
        created
    }

    /// Returns the lazily initialized `/dynamic` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `DynamicSignals` - Active `/dynamic` signal group.
    fn dynamic_group(&self) -> DynamicSignals {
        DynamicSignals::get_or_init(self.get_dynamic_signals().as_ref(), self.get_state_scope())
    }

    /// Returns the lazily initialized `/lab` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `LabSignals` - Active `/lab` signal group.
    fn lab_group(&self) -> LabSignals {
        if let Some(existing) = self.get_lab_signals().get() {
            return existing;
        }
        let created: LabSignals = self.get_state_scope().enter(LabSignals::create);
        self.get_lab_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/media` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `MediaSignals` - Active `/media` signal group.
    fn media_group(&self) -> MediaSignals {
        if let Some(existing) = self.get_media_signals().get() {
            return existing;
        }
        let created: MediaSignals = self.get_state_scope().enter(MediaSignals::create);
        self.get_media_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/markdown` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `MarkdownSignals` - Active `/markdown` signal group.
    fn markdown_group(&self) -> MarkdownSignals {
        if let Some(existing) = self.get_markdown_signals().get() {
            return existing;
        }
        let created: MarkdownSignals = self.get_state_scope().enter(MarkdownSignals::create);
        self.get_markdown_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/stress` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `StressSignals` - Active `/stress` signal group.
    fn stress_group(&self) -> StressSignals {
        if let Some(existing) = self.get_stress_signals().get() {
            return existing;
        }
        let created: StressSignals = self.get_state_scope().enter(StressSignals::create);
        self.get_stress_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/charts` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `ChartsSignals` - Active `/charts` signal group.
    fn charts_group(&self) -> ChartsSignals {
        if let Some(existing) = self.get_charts_signals().get() {
            return existing;
        }
        let created: ChartsSignals = self.get_state_scope().enter(ChartsSignals::create);
        self.get_charts_signals().set(Some(created));
        created
    }

    /// Returns the lazily initialized `/water` signal group.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `WaterSignals` - Active `/water` signal group.
    fn water_group(&self) -> WaterSignals {
        if let Some(existing) = self.get_water_signals().get() {
            return existing;
        }
        let created: WaterSignals = self.get_state_scope().enter(WaterSignals::create);
        self.get_water_signals().set(Some(created));
        let saved: ShowcasePersistedSettings = self.get_saved_settings_cache().get();
        ReactiveRuntime::batch(|| {
            let _: bool = created
                .get_fill_pct()
                .set_if_changed(f32::from(saved.get_water_fill_pct()));
            let _: bool = created
                .get_viscosity_idx()
                .set_if_changed(saved.get_water_viscosity_idx());
            let _: bool = created
                .get_buoyant_enabled()
                .set_if_changed(saved.get_water_buoyant_enabled());
        });
        self.bind_water_persistence(created);
        created
    }

    /// Returns `true` when the `/water` `GyroLiquidGameScene` has been lazily initialized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the liquid simulation handle is materialized.
    #[must_use]
    pub fn has_water_scene_initialized(&self) -> bool {
        if let Ok(guard) = self.get_water_scene_cell().try_borrow() {
            guard.is_some()
        } else {
            false
        }
    }

    /// Returns the shared `GyroLiquidGameScene`, materializing it lazily on first `/water` visit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `GyroLiquidGameScene` - Active shareable liquid physics scene handle.
    #[must_use]
    pub fn get_or_init_water_scene(&self) -> GyroLiquidGameScene {
        let existing_opt: Option<GyroLiquidGameScene> =
            if let Ok(guard) = self.get_water_scene_cell().try_borrow() {
                guard.as_ref().cloned()
            } else {
                None
            };
        if let Some(existing) = existing_opt {
            return existing;
        }
        let created: GyroLiquidGameScene =
            GyroLiquidGameScene::with_config(LazyWaterScene::max_quality_config());
        if let Ok(mut slot) = self.get_water_scene_cell().try_borrow_mut() {
            *slot = Some(created.clone());
        }
        let _: bool = self
            .water_group()
            .get_stats()
            .set_if_changed(created.stats());
        created
    }

    /// Returns the lazily materialized `/blender` signal group, creating it inside `state_scope` on first access.
    ///
    /// # Returns
    ///
    /// - `BlenderStudioSignals` - Active `/blender` Studio & Stress Lab signal group.
    #[must_use]
    pub(crate) fn blender_group(&self) -> BlenderStudioSignals {
        if let Some(existing) = self.get_blender_signals().get() {
            return existing;
        }
        let created: BlenderStudioSignals =
            self.get_state_scope().enter(BlenderStudioSignals::create);
        self.get_blender_signals().set(Some(created));
        created
    }

    /// Returns `true` when the `/blender` `BlenderStudioRuntime` has been lazily initialized.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the Blender Studio & Stress Lab runtime is materialized.
    #[must_use]
    pub fn has_blender_studio_initialized(&self) -> bool {
        if let Ok(guard) = self.get_blender_runtime_cell().try_borrow() {
            guard.is_some()
        } else {
            false
        }
    }

    /// Lazily initializes `BlenderStudioRuntime` on first `/blender` visit and returns shared viewport handles for Tab 1 and Tab 2.
    ///
    /// # Returns
    ///
    /// - `BlenderViewportHandles` - Shared studio world, stress world, upload belt, and PBR stats tap.
    #[must_use]
    pub fn ensure_blender_studio_ready(&self) -> BlenderViewportHandles {
        let mut init_sync: Option<(
            EuvViewport3DSceneSummary,
            String,
            BlenderStudioTelemetry,
            BlenderObjectMetrics,
        )> = None;
        let handles: BlenderViewportHandles = self.get_blender_handles().clone();
        if let Ok(mut slot) = self.get_blender_runtime_cell().try_borrow_mut()
            && slot.is_none()
        {
            let prepared: (World3D, Vec<usize>, String, String) =
                build_studio_preset_world_detailed(BlenderStudioPreset::CeramicMug);
            let mut created: BlenderStudioRuntime =
                BlenderStudioRuntime::from_prepared_into_handles(&handles, prepared);
            let metrics_snap: BlenderObjectMetrics = created.current_object_metrics();
            if let Some(metrics_sig) = self.get_blender_obj_metrics_sig().get() {
                created.attach_object_metrics_signal(metrics_sig);
            }
            let summary: EuvViewport3DSceneSummary =
                if let Ok(world_guard) = created.get_studio_world().try_borrow() {
                    EuvViewport3DSceneSummary::from_world(&world_guard)
                } else {
                    EuvViewport3DSceneSummary::default()
                };
            let prov: String = created.get_provenance_summary().clone();
            let tele: BlenderStudioTelemetry = created.get_telemetry();
            init_sync = Some((summary, prov, tele, metrics_snap));
            *slot = Some(created);
        }
        if let Some((summary, prov, tele, metrics_snap)) = init_sync {
            if let Some(metrics_sig) = self.get_blender_obj_metrics_sig().get() {
                let _: bool = metrics_sig.set_if_changed(metrics_snap);
            }
            let group: BlenderStudioSignals = self.blender_group();
            let _: bool = group.get_scene_summary().set(summary);
            let _: bool = group.get_status_line().set_if_changed(prov);
            let _: bool = group.get_telemetry().set_if_changed(tele);
        }
        handles
    }

    /// Switches Tab 1 (`Blender 3D Studio`) to `preset_idx` and refreshes reactive summary and status signals.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target preset index (`0=RiggedMech, 1=PrincipledShowcase, 2=ArchitecturalMultiCam`).
    pub fn switch_blender_preset(&self, preset_idx: usize) {
        let _: BlenderViewportHandles = self.ensure_blender_studio_ready();
        let updated: Option<(EuvViewport3DSceneSummary, String)> = {
            if let Ok(mut slot) = self.get_blender_runtime_cell().try_borrow_mut() {
                slot.as_mut()
                    .map(|rt: &mut BlenderStudioRuntime| rt.switch_preset(preset_idx))
            } else {
                None
            }
        };
        if let Some((summary, provenance)) = updated {
            let group: BlenderStudioSignals = self.blender_group();
            let _: bool = group.get_scene_summary().set(summary);
            let _: bool = group.get_status_line().set_if_changed(provenance);
            let _: bool = group.get_picked_hit().set_if_changed(None);
            let _: bool = group.get_selected_node().set_if_changed(None);
        }
    }

    /// Lazily initializes Tab 2's 256-entity Stress Lab world and `.euvpak` archive and publishes initial telemetry.
    pub fn ensure_blender_stress_lab_ready(&self) {
        let _: BlenderViewportHandles = self.ensure_blender_studio_ready();
        let tele_opt: Option<BlenderStudioTelemetry> = {
            if let Ok(mut slot) = self.get_blender_runtime_cell().try_borrow_mut() {
                slot.as_mut().map(|runtime: &mut BlenderStudioRuntime| {
                    runtime.ensure_stress_lab_ready();
                    runtime.get_telemetry()
                })
            } else {
                None
            }
        };
        if let Some(telemetry_snap) = tele_opt {
            let _: bool = self
                .blender_group()
                .get_telemetry()
                .set_if_changed(telemetry_snap);
        }
    }

    /// Updates Tab 2's VRAM budget mode (`0=64MB, 1=256MB, 2=512MB`) and immediately publishes refreshed telemetry.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target VRAM budget mode index (`0..=2`).
    pub fn set_blender_vram_budget_mode(&self, mode_idx: usize) {
        let _: BlenderViewportHandles = self.ensure_blender_studio_ready();
        let tele_opt: Option<BlenderStudioTelemetry> = {
            if let Ok(mut slot) = self.get_blender_runtime_cell().try_borrow_mut() {
                slot.as_mut().map(|rt: &mut BlenderStudioRuntime| {
                    rt.set_vram_budget_mode(mode_idx);
                    rt.get_telemetry()
                })
            } else {
                None
            }
        };
        if let Some(tele) = tele_opt {
            let _: bool = self.blender_group().get_telemetry().set_if_changed(tele);
        }
    }

    /// Triggers a full 1,024-texture + 256-mesh `.euvpak` live streaming burst and immediately updates the Telemetry HUD.
    pub fn trigger_blender_streaming_burst(&self) {
        let _: BlenderViewportHandles = self.ensure_blender_studio_ready();
        let tele_opt: Option<BlenderStudioTelemetry> = {
            if let Ok(mut slot) = self.get_blender_runtime_cell().try_borrow_mut() {
                slot.as_mut().map(|rt: &mut BlenderStudioRuntime| {
                    rt.trigger_massive_burst();
                    rt.get_telemetry()
                })
            } else {
                None
            }
        };
        if let Some(tele) = tele_opt {
            let _: bool = self.blender_group().get_telemetry().set_if_changed(tele);
        }
        Context::notify_frame_needed();
    }

    /// Returns the `/blender` active tab index signal (`0=Studio, 1=Streaming Stress Lab`).
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Active tab index signal.
    #[must_use]
    pub fn get_blender_active_tab(&self) -> Signal<usize> {
        self.blender_group().get_active_tab()
    }

    /// Returns the `/blender` live streaming & GPU telemetry HUD snapshot signal.
    ///
    /// # Returns
    ///
    /// - `Signal<BlenderStudioTelemetry>` - Live streaming telemetry snapshot signal.
    #[must_use]
    pub fn get_blender_telemetry(&self) -> Signal<BlenderStudioTelemetry> {
        self.blender_group().get_telemetry()
    }

    /// Returns the `/blender` latest raycast picking result signal.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<ScenePickHit3D>>` - Raycast pick hit signal.
    #[must_use]
    pub fn get_blender_picked_hit(&self) -> Signal<Option<ScenePickHit3D>> {
        self.blender_group().get_picked_hit()
    }

    /// Returns the `/blender` active hardware PBR debug shading view signal.
    ///
    /// # Returns
    ///
    /// - `Signal<EuvViewport3DDebugView>` - Debug shading view signal.
    #[must_use]
    pub fn get_blender_debug_view(&self) -> Signal<EuvViewport3DDebugView> {
        self.blender_group().get_debug_view()
    }

    /// Returns the `/blender` Tab 1 fullscreen toggle signal.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Fullscreen portal visibility signal.
    #[must_use]
    pub fn get_blender_fullscreen_open(&self) -> Signal<bool> {
        self.blender_group().get_fullscreen_open()
    }

    /// Returns the `/blender` active Tab 1 scene preset selector signal.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Scene preset index signal (`0..=2`).
    #[must_use]
    pub fn get_blender_preset_idx(&self) -> Signal<usize> {
        self.blender_group().get_preset_idx()
    }

    /// Returns the `/blender` Tab 2 VRAM budget mode selector signal (`0=64MB, 1=256MB, 2=512MB`).
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - VRAM budget mode index signal.
    #[must_use]
    pub fn get_blender_vram_budget_idx(&self) -> Signal<usize> {
        self.blender_group().get_vram_budget_idx()
    }

    /// Returns the `/blender` Tab 2 camera fly-through prefetcher toggle signal.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Camera fly-through toggle signal.
    #[must_use]
    pub fn get_blender_fly_through(&self) -> Signal<bool> {
        self.blender_group().get_fly_through()
    }

    /// Returns the `/water` liquid fill percentage signal (`25.0..=80.0`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Fill level percentage signal handle.
    #[must_use]
    pub fn get_water_fill_pct(&self) -> Signal<f32> {
        self.water_group().get_fill_pct()
    }

    /// Returns the `/water` viscosity preset index signal (`0=Water`, `1=Light Oil`, `2=Honey`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Viscosity preset index signal handle.
    #[must_use]
    pub fn get_water_viscosity_idx(&self) -> Signal<usize> {
        self.water_group().get_viscosity_idx()
    }

    /// Returns the `/water` buoyant floating bodies toggle signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Buoyant bodies toggle signal handle.
    #[must_use]
    pub fn get_water_buoyant_enabled(&self) -> Signal<bool> {
        self.water_group().get_buoyant_enabled()
    }

    /// Returns the `/water` fullscreen portal open signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Fullscreen portal open signal handle.
    #[must_use]
    pub fn get_water_fullscreen_open(&self) -> Signal<bool> {
        self.water_group().get_fullscreen_open()
    }

    /// Returns the `/water` motion sensor permission status message signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Motion sensor status signal handle.
    #[must_use]
    pub fn get_water_sensor_perm_status(&self) -> Signal<String> {
        self.water_group().get_sensor_perm_status()
    }

    /// Returns the `/water` live physics telemetry snapshot signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<GyroLiquidStats>` - Live liquid physics telemetry signal handle.
    #[must_use]
    pub fn get_water_stats(&self) -> Signal<GyroLiquidStats> {
        self.water_group().get_stats()
    }

    /// Returns the interactive counter signal for `/reactive`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<i32>` - Counter signal handle.
    #[must_use]
    pub fn get_counter(&self) -> Signal<i32> {
        self.reactive_group().get_counter()
    }

    /// Returns the derived `counter * 2` memo for `/reactive`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Memo<i32>` - Doubled counter memo handle.
    #[must_use]
    pub fn get_doubled(&self) -> Memo<i32> {
        self.reactive_group().get_doubled()
    }

    /// Returns the component-scoped demo render pipeline preview index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Render mode index signal handle.
    #[must_use]
    pub fn get_render_mode_index(&self) -> Signal<usize> {
        self.render_window_group().get_render_mode_index()
    }

    /// Returns the component-scoped demo FPS cap index signal on `/window`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - FPS cap index signal handle.
    #[must_use]
    pub fn get_demo_fps_cap_index(&self) -> Signal<usize> {
        self.render_window_group().get_demo_fps_cap_index()
    }

    /// Returns the controlled fullscreen toggle signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Fullscreen signal handle.
    #[must_use]
    pub fn get_fullscreen(&self) -> Signal<bool> {
        self.render_window_group().get_fullscreen()
    }

    /// Returns the Dynamic Island active state signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Island active signal handle.
    #[must_use]
    pub fn get_island_active(&self) -> Signal<bool> {
        self.render_window_group().get_island_active()
    }

    /// Returns the Dynamic Island progress signal (`0..=100`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u8>` - Island progress signal handle.
    #[must_use]
    pub fn get_island_progress(&self) -> Signal<u8> {
        self.render_window_group().get_island_progress()
    }

    /// Returns the camera permission status readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Camera permission status signal handle.
    #[must_use]
    pub fn get_camera_perm_status(&self) -> Signal<String> {
        self.render_window_group().get_camera_perm_status()
    }

    /// Returns the protocol registration status readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Protocol status signal handle.
    #[must_use]
    pub fn get_protocol_status(&self) -> Signal<String> {
        self.render_window_group().get_protocol_status()
    }

    /// Returns the accessibility live announcement counter signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Accessibility counter signal handle.
    #[must_use]
    pub fn get_a11y_announcements(&self) -> Signal<u32> {
        self.render_window_group().get_a11y_announcements()
    }

    /// Returns the haptic pulse counter signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Haptic counter signal handle.
    #[must_use]
    pub fn get_haptic_pulses(&self) -> Signal<u32> {
        self.render_window_group().get_haptic_pulses()
    }

    /// Returns the simulated target platform index signal on `/window`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Target platform index signal handle.
    #[must_use]
    pub fn get_os_target_platform_idx(&self) -> Signal<usize> {
        self.render_window_group().get_os_target_platform_idx()
    }

    /// Returns the Dynamic Island presentation mode index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Island presentation mode index signal handle.
    #[must_use]
    pub fn get_island_mode_idx(&self) -> Signal<usize> {
        self.render_window_group().get_island_mode_idx()
    }

    /// Returns the live system notifications stack signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<(String, String)>>` - System notifications signal handle.
    #[must_use]
    pub fn get_system_notifications(&self) -> Signal<Vec<(String, String)>> {
        self.render_window_group().get_system_notifications()
    }

    /// Returns the per-permission status vector signal on `/window`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<PermissionStatus>>` - Permission statuses signal handle.
    #[must_use]
    pub fn get_permission_statuses(&self) -> Signal<Vec<PermissionStatus>> {
        self.render_window_group().get_permission_statuses()
    }

    /// Returns the per-permission acquired capability info vector signal on `/window`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<String>>` - Acquired permission info snapshots signal handle.
    #[must_use]
    pub fn get_permission_info_snapshots(&self) -> Signal<Vec<String>> {
        self.render_window_group().get_permission_info_snapshots()
    }

    /// Returns the controlled username input signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Username signal handle.
    #[must_use]
    pub fn get_username(&self) -> Signal<String> {
        self.forms_group().get_username()
    }

    /// Returns the controlled multi-line bio textarea signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Bio signal handle.
    #[must_use]
    pub fn get_bio(&self) -> Signal<String> {
        self.forms_group().get_bio()
    }

    /// Returns the controlled numeric stepper signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<i64>` - Stepper value signal handle.
    #[must_use]
    pub fn get_stepper_value(&self) -> Signal<i64> {
        self.forms_group().get_stepper_value()
    }

    /// Returns the controlled radio group selection index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Radio index signal handle.
    #[must_use]
    pub fn get_radio_index(&self) -> Signal<usize> {
        self.forms_group().get_radio_index()
    }

    /// Returns the controlled continuous slider value signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Slider value signal handle.
    #[must_use]
    pub fn get_slider_value(&self) -> Signal<f32> {
        self.forms_group().get_slider_value()
    }

    /// Returns the controlled select dropdown index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Select index signal handle.
    #[must_use]
    pub fn get_select_index(&self) -> Signal<usize> {
        self.forms_group().get_select_index()
    }

    /// Returns the controlled select dropdown open flag signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Select open signal handle.
    #[must_use]
    pub fn get_select_open(&self) -> Signal<bool> {
        self.forms_group().get_select_open()
    }

    /// Returns the controlled star rating value signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Rating value signal handle.
    #[must_use]
    pub fn get_rating_value(&self) -> Signal<usize> {
        self.forms_group().get_rating_value()
    }

    /// Returns the controlled toggle pill pressed state signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Pin toggled signal handle.
    #[must_use]
    pub fn get_pin_toggled(&self) -> Signal<bool> {
        self.forms_group().get_pin_toggled()
    }

    /// Returns the controlled hardware acceleration toggle switch signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Hardware acceleration signal handle.
    #[must_use]
    pub fn get_hardware_accel(&self) -> Signal<bool> {
        self.forms_group().get_hardware_accel()
    }

    /// Returns the controlled terms checkbox signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Terms checkbox signal handle.
    #[must_use]
    pub fn get_agree_terms(&self) -> Signal<bool> {
        self.forms_group().get_agree_terms()
    }

    /// Returns the controlled tab bar index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Active tab signal handle.
    #[must_use]
    pub fn get_active_tab(&self) -> Signal<usize> {
        self.forms_group().get_active_tab()
    }

    /// Returns the controlled pagination page number signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Page index signal handle.
    #[must_use]
    pub fn get_page_index(&self) -> Signal<usize> {
        self.forms_group().get_page_index()
    }

    /// Returns the controlled steps indicator index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Step index signal handle.
    #[must_use]
    pub fn get_step_index(&self) -> Signal<usize> {
        self.forms_group().get_step_index()
    }

    /// Returns the controlled accordion expanded index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<usize>>` - Accordion open index signal handle.
    #[must_use]
    pub fn get_accordion_open(&self) -> Signal<Option<usize>> {
        self.forms_group().get_accordion_open()
    }

    /// Returns the controlled accent color picker signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Color>` - Picker color signal handle.
    #[must_use]
    pub fn get_picker_color(&self) -> Signal<Color> {
        self.forms_group().get_picker_color()
    }

    /// Returns the controlled 24-hour time picker signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<(u8, u8)>` - Picker time signal handle.
    #[must_use]
    pub fn get_picker_time(&self) -> Signal<(u8, u8)> {
        self.forms_group().get_picker_time()
    }

    /// Returns the controlled dynamic tag input list signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<String>>` - Tag items signal handle.
    #[must_use]
    pub fn get_tag_items(&self) -> Signal<Vec<String>> {
        self.forms_group().get_tag_items()
    }

    /// Returns the controlled interactive tree selected label signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<String>>` - Tree selection signal handle.
    #[must_use]
    pub fn get_tree_selected(&self) -> Signal<Option<String>> {
        self.forms_group().get_tree_selected()
    }

    /// Returns the controlled breadcrumb active index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Breadcrumb index signal handle.
    #[must_use]
    pub fn get_breadcrumb_active(&self) -> Signal<usize> {
        self.forms_group().get_breadcrumb_active()
    }

    /// Returns the controlled modal open signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Modal open signal handle.
    #[must_use]
    pub fn get_modal_open(&self) -> Signal<bool> {
        self.overlays_group().get_modal_open()
    }

    /// Returns the controlled drawer open signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Drawer open signal handle.
    #[must_use]
    pub fn get_drawer_open(&self) -> Signal<bool> {
        self.overlays_group().get_drawer_open()
    }

    /// Returns the controlled sheet open signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Sheet open signal handle.
    #[must_use]
    pub fn get_sheet_open(&self) -> Signal<bool> {
        self.overlays_group().get_sheet_open()
    }

    /// Returns the controlled popover open signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Popover open signal handle.
    #[must_use]
    pub fn get_popover_open(&self) -> Signal<bool> {
        self.overlays_group().get_popover_open()
    }

    /// Returns the controlled dropdown open signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Dropdown open signal handle.
    #[must_use]
    pub fn get_dropdown_open(&self) -> Signal<bool> {
        self.overlays_group().get_dropdown_open()
    }

    /// Returns the controlled dropdown selected index signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<usize>>` - Dropdown selected index signal handle.
    #[must_use]
    pub fn get_dropdown_selected(&self) -> Signal<Option<usize>> {
        self.overlays_group().get_dropdown_selected()
    }

    /// Returns the controlled toast banner visibility signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Toast visibility signal handle.
    #[must_use]
    pub fn get_toast_visible(&self) -> Signal<bool> {
        self.overlays_group().get_toast_visible()
    }

    /// Returns the controlled notification visibility signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Notification visibility signal handle.
    #[must_use]
    pub fn get_notif_visible(&self) -> Signal<bool> {
        self.overlays_group().get_notif_visible()
    }

    /// Returns the controlled loading overlay active signal on `/overlays`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Loading active signal handle.
    #[must_use]
    pub fn get_loading_active(&self) -> Signal<bool> {
        self.overlays_group().get_loading_active()
    }

    /// Returns the vertical scroll offset signal driving the 10,000-row virtualized list on `/data`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Virtual list scroll offset signal handle.
    #[must_use]
    pub fn get_list_scroll_y(&self) -> Signal<f32> {
        self.data_group().get_list_scroll_y()
    }

    /// Returns the live 3D quality and ray-tracing configuration signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<RenderQualityConfig>` - 3D quality configuration signal handle.
    #[must_use]
    pub fn get_engine3d_quality(&self) -> Signal<RenderQualityConfig> {
        self.engine3d_group().get_engine3d_quality()
    }

    /// Returns the live 3D quality preset index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - 3D quality preset index signal handle.
    #[must_use]
    pub fn get_engine3d_preset_idx(&self) -> Signal<usize> {
        self.engine3d_group().get_engine3d_preset_idx()
    }

    /// Returns the live 3D ray-tracing mode index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - 3D ray-tracing mode index signal handle.
    #[must_use]
    pub fn get_engine3d_rt_idx(&self) -> Signal<usize> {
        self.engine3d_group().get_engine3d_rt_idx()
    }

    /// Returns the live 3D internal resolution scale percentage signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - 3D resolution scale signal handle.
    #[must_use]
    pub fn get_engine3d_res_scale(&self) -> Signal<f32> {
        self.engine3d_group().get_engine3d_res_scale()
    }

    /// Returns the live 3D sun time-of-day signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - 3D time-of-day signal handle.
    #[must_use]
    pub fn get_engine3d_time_of_day(&self) -> Signal<f32> {
        self.engine3d_group().get_engine3d_time_of_day()
    }

    /// Returns the monotonic 3D model import request signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - 3D import queue signal handle.
    #[must_use]
    pub fn get_engine3d_import_queue(&self) -> Signal<u64> {
        self.engine3d_group().get_engine3d_import_queue()
    }

    /// Returns the live 3D model import status readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - 3D import status signal handle.
    #[must_use]
    pub fn get_engine3d_import_status(&self) -> Signal<String> {
        self.engine3d_group().get_engine3d_import_status()
    }

    /// Returns the active 3D camera mode signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u8>` - 3D camera mode signal handle.
    #[must_use]
    pub fn get_engine3d_camera_mode(&self) -> Signal<u8> {
        self.engine3d_group().get_engine3d_camera_mode()
    }

    /// Returns the active 3D TSR upscaling mode index signal.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - 3D TSR mode index signal (`0=Native, 1=TSR 67%, 2=TSR 50%`).
    #[must_use]
    pub fn get_engine3d_tsr_idx(&self) -> Signal<usize> {
        self.engine3d_group().get_engine3d_tsr_idx()
    }

    /// Returns the active 3D atmosphere mood preset index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - 3D atmosphere preset signal (`0=Sunset, 1=Rainy Night, 2=Noon, 3=Midnight`).
    #[must_use]
    pub fn get_engine3d_atmosphere_idx(&self) -> Signal<usize> {
        self.engine3d_group().get_engine3d_atmosphere_idx()
    }

    /// Returns the active 3D time-of-day preset index signal (`0=MorningSunrise, 1=BrightNoon, 2=GoldenSunset, 3=NeonMidnight`).
    ///
    /// # Returns
    ///
    /// - `Signal<u8>` - 3D time-of-day preset index signal.
    #[must_use]
    pub fn get_engine3d_time_preset_idx(&self) -> Signal<u8> {
        self.engine3d_group().get_engine3d_time_preset_idx()
    }

    /// Returns the active 3D weather preset index signal (`0=ClearSunny, 1=PartlyCloudy, 2=MistyFog, 3=Rainstorm`).
    ///
    /// # Returns
    ///
    /// - `Signal<u8>` - 3D weather preset index signal.
    #[must_use]
    pub fn get_engine3d_weather_idx(&self) -> Signal<u8> {
        self.engine3d_group().get_engine3d_weather_idx()
    }

    /// Returns the `/game3d` fullscreen portal visibility toggle signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - 3D fullscreen portal visibility signal handle.
    #[must_use]
    pub fn get_engine3d_fullscreen_open(&self) -> Signal<bool> {
        self.engine3d_group().get_engine3d_fullscreen_open()
    }

    /// Returns the `/game3d` hero supercar selection index signal (`0=Aventador V12, 1=Shelby Cobra`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Active hero supercar selection index signal handle.
    #[must_use]
    pub fn get_engine3d_vehicle_idx(&self) -> Signal<usize> {
        self.engine3d_group().get_engine3d_vehicle_idx()
    }

    /// Returns the `/game3d` touch/pointer nitro boost trigger signal.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Touch nitro boost held-state signal handle.
    #[must_use]
    pub fn get_engine3d_touch_boost(&self) -> Signal<bool> {
        self.engine3d_group().get_engine3d_touch_boost()
    }

    /// Returns the `/game3d` touch/pointer handbrake drift trigger signal.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Touch handbrake drift held-state signal handle.
    #[must_use]
    pub fn get_engine3d_touch_drift(&self) -> Signal<bool> {
        self.engine3d_group().get_engine3d_touch_drift()
    }

    /// Returns the `/game3d` quantized live vehicle speed signal in kilometers per hour.
    ///
    /// # Returns
    ///
    /// - `Signal<u16>` - Live player vehicle speed in km/h.
    #[must_use]
    pub fn get_engine3d_speed_kmh(&self) -> Signal<u16> {
        self.engine3d_group().get_engine3d_speed_kmh()
    }

    /// Returns the `/game3d` quantized nitro boost charge percentage signal (`0..=100`).
    ///
    /// # Returns
    ///
    /// - `Signal<u8>` - Remaining nitro boost percentage.
    #[must_use]
    pub fn get_engine3d_boost_pct(&self) -> Signal<u8> {
        self.engine3d_group().get_engine3d_boost_pct()
    }

    /// Returns the `/game3d` active driving state bitmask signal (`0=Cruise, 1=Boost, 2=Drift, 3=Boost+Drift`).
    ///
    /// # Returns
    ///
    /// - `Signal<u8>` - Active driving mode bitmask.
    #[must_use]
    pub fn get_engine3d_drive_state(&self) -> Signal<u8> {
        self.engine3d_group().get_engine3d_drive_state()
    }

    /// Returns the lazily initialized `/game` 2D fullscreen portal visibility toggle signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - 2D game fullscreen portal visibility signal handle.
    #[must_use]
    pub fn get_game_fullscreen_open(&self) -> Signal<bool> {
        if let Some(existing) = self.get_game_fullscreen_open_cell().get() {
            return existing;
        }
        let created: Signal<bool> = self.get_state_scope().enter(|| Signal::new(false));
        self.get_game_fullscreen_open_cell().set(Some(created));
        created
    }

    /// Returns the preserved sibling counter signal on `/dynamic`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<i32>` - Sibling counter signal handle.
    #[must_use]
    pub fn get_sibling_counter(&self) -> Signal<i32> {
        self.dynamic_group().get_sibling_counter()
    }

    /// Returns the latest dynamic OTA action log readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Dynamic action log signal handle.
    #[must_use]
    pub fn get_dynamic_action_log(&self) -> Signal<String> {
        self.dynamic_group().get_dynamic_action_log()
    }

    /// Returns the simulated offline mode toggle signal for dynamic WASM tests.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - WASM offline flag signal handle.
    #[must_use]
    pub fn get_wasm_offline(&self) -> Signal<bool> {
        self.dynamic_group().get_wasm_offline()
    }

    /// Returns the live dynamic WASM download and fault readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - WASM fault status signal handle.
    #[must_use]
    pub fn get_wasm_fault_status(&self) -> Signal<String> {
        self.dynamic_group().get_wasm_fault_status()
    }

    /// Returns the `EuvAlertDialog` open state signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Alert dialog open signal handle.
    #[must_use]
    pub fn get_alert_dialog_open(&self) -> Signal<bool> {
        self.lab_group().get_alert_dialog_open()
    }

    /// Returns the `EuvAlertDialog` confirmed flag signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Alert dialog confirmed signal handle.
    #[must_use]
    pub fn get_alert_dialog_confirmed(&self) -> Signal<bool> {
        self.lab_group().get_alert_dialog_confirmed()
    }

    /// Returns the `EuvCollapsible` expanded flag signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Collapsible open signal handle.
    #[must_use]
    pub fn get_collapsible_open(&self) -> Signal<bool> {
        self.lab_group().get_collapsible_open()
    }

    /// Returns the `EuvToggleGroup` active option index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Toggle group index signal handle.
    #[must_use]
    pub fn get_toggle_group_index(&self) -> Signal<usize> {
        self.lab_group().get_toggle_group_index()
    }

    /// Returns the `EuvInputOtp` passcode string signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - OTP code signal handle.
    #[must_use]
    pub fn get_otp_code(&self) -> Signal<String> {
        self.lab_group().get_otp_code()
    }

    /// Returns the `EuvCommand` query string signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Command query signal handle.
    #[must_use]
    pub fn get_command_query(&self) -> Signal<String> {
        self.lab_group().get_command_query()
    }

    /// Returns the `EuvCommand` selected index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<usize>>` - Command selected index signal handle.
    #[must_use]
    pub fn get_command_selected(&self) -> Signal<Option<usize>> {
        self.lab_group().get_command_selected()
    }

    /// Returns the `EuvHoverCard` open flag signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Hover card open signal handle.
    #[must_use]
    pub fn get_hover_card_open(&self) -> Signal<bool> {
        self.lab_group().get_hover_card_open()
    }

    /// Returns the `EuvCalendar` selected day signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Calendar day signal handle.
    #[must_use]
    pub fn get_calendar_day(&self) -> Signal<u32> {
        self.lab_group().get_calendar_day()
    }

    /// Returns the `EuvMenubar` active menu index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<usize>>` - Menubar active index signal handle.
    #[must_use]
    pub fn get_menubar_active(&self) -> Signal<Option<usize>> {
        self.lab_group().get_menubar_active()
    }

    /// Returns the `EuvCarousel` active slide index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Carousel index signal handle.
    #[must_use]
    pub fn get_carousel_index(&self) -> Signal<usize> {
        self.lab_group().get_carousel_index()
    }

    /// Returns the `EuvCombobox` search query signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Combobox query signal handle.
    #[must_use]
    pub fn get_lab_combobox_query(&self) -> Signal<String> {
        self.lab_group().get_lab_combobox_query()
    }

    /// Returns the `EuvCombobox` selected index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Combobox selected index signal handle.
    #[must_use]
    pub fn get_lab_combobox_selected(&self) -> Signal<usize> {
        self.lab_group().get_lab_combobox_selected()
    }

    /// Returns the `EuvCombobox` open flag signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Combobox open signal handle.
    #[must_use]
    pub fn get_lab_combobox_open(&self) -> Signal<bool> {
        self.lab_group().get_lab_combobox_open()
    }

    /// Returns the `EuvDataTable` filter string signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Data table filter signal handle.
    #[must_use]
    pub fn get_lab_table_filter(&self) -> Signal<String> {
        self.lab_group().get_lab_table_filter()
    }

    /// Returns the `EuvDataTable` ascending sort flag signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Data table sort flag signal handle.
    #[must_use]
    pub fn get_lab_table_sort_asc(&self) -> Signal<bool> {
        self.lab_group().get_lab_table_sort_asc()
    }

    /// Returns the `EuvDataTable` selected row index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<usize>>` - Data table selected row signal handle.
    #[must_use]
    pub fn get_lab_table_selected(&self) -> Signal<Option<usize>> {
        self.lab_group().get_lab_table_selected()
    }

    /// Returns the `EuvDatePicker` selected day signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Date picker day signal handle.
    #[must_use]
    pub fn get_lab_date_day(&self) -> Signal<u32> {
        self.lab_group().get_lab_date_day()
    }

    /// Returns the `EuvDatePicker` open flag signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Date picker open signal handle.
    #[must_use]
    pub fn get_lab_date_open(&self) -> Signal<bool> {
        self.lab_group().get_lab_date_open()
    }

    /// Returns the `EuvInputGroup` domain input value signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Input group value signal handle.
    #[must_use]
    pub fn get_lab_input_group_val(&self) -> Signal<String> {
        self.lab_group().get_lab_input_group_val()
    }

    /// Returns the `EuvNativeSelect` selected index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Native select index signal handle.
    #[must_use]
    pub fn get_lab_native_select_idx(&self) -> Signal<usize> {
        self.lab_group().get_lab_native_select_idx()
    }

    /// Returns the `EuvNavigationMenu` active dropdown index signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<usize>>` - Navigation menu active index signal handle.
    #[must_use]
    pub fn get_lab_nav_menu_active(&self) -> Signal<Option<usize>> {
        self.lab_group().get_lab_nav_menu_active()
    }

    /// Returns the `EuvResizable` split ratio signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<f32>` - Split ratio signal handle.
    #[must_use]
    pub fn get_lab_split_ratio(&self) -> Signal<f32> {
        self.lab_group().get_lab_split_ratio()
    }

    /// Returns the nested scroll-chaining block toggle signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Scroll chain toggle signal handle.
    #[must_use]
    pub fn get_lab_block_scroll_chain(&self) -> Signal<bool> {
        self.lab_group().get_lab_block_scroll_chain()
    }

    /// Returns the click event bubbling stop toggle signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Click bubble toggle signal handle.
    #[must_use]
    pub fn get_lab_stop_click_bubble(&self) -> Signal<bool> {
        self.lab_group().get_lab_stop_click_bubble()
    }

    /// Returns the outer parent card click counter signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Parent click counter signal handle.
    #[must_use]
    pub fn get_lab_parent_clicks(&self) -> Signal<u32> {
        self.lab_group().get_lab_parent_clicks()
    }

    /// Returns the inner child button click counter signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Child click counter signal handle.
    #[must_use]
    pub fn get_lab_child_clicks(&self) -> Signal<u32> {
        self.lab_group().get_lab_child_clicks()
    }

    /// Returns the resize state-preservation counter signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Resize preserve counter signal handle.
    #[must_use]
    pub fn get_lab_resize_preserve_count(&self) -> Signal<u32> {
        self.lab_group().get_lab_resize_preserve_count()
    }

    /// Returns the RTL direction mode toggle signal on `/lab`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - RTL mode signal handle.
    #[must_use]
    pub fn get_lab_rtl_mode(&self) -> Signal<bool> {
        self.lab_group().get_lab_rtl_mode()
    }

    /// Returns the animated GIF playback signal on `/media`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<GifAnimation>` - GIF animation signal handle.
    #[must_use]
    pub fn get_media_gif(&self) -> Signal<GifAnimation> {
        self.media_group().get_media_gif()
    }

    /// Returns the LIVE Photo asset signal on `/media`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<LivePhotoAsset>` - LIVE Photo signal handle.
    #[must_use]
    pub fn get_media_live(&self) -> Signal<LivePhotoAsset> {
        self.media_group().get_media_live()
    }

    /// Returns the cross-platform video track signal on `/media`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<VideoTrack>` - Video track signal handle.
    #[must_use]
    pub fn get_media_video(&self) -> Signal<VideoTrack> {
        self.media_group().get_media_video()
    }

    /// Returns the WAV audio waveform track signal on `/media`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AudioTrack>` - Audio track signal handle.
    #[must_use]
    pub fn get_media_audio(&self) -> Signal<AudioTrack> {
        self.media_group().get_media_audio()
    }

    /// Returns the multi-page PDF document signal on `/media`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<PdfDocument>` - PDF document signal handle.
    #[must_use]
    pub fn get_media_pdf(&self) -> Signal<PdfDocument> {
        self.media_group().get_media_pdf()
    }

    /// Returns the Media Studio HTML link click log signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Media HTML link log signal handle.
    #[must_use]
    pub fn get_media_html_link_log(&self) -> Signal<String> {
        self.media_group().get_media_html_link_log()
    }

    /// Returns the Media Studio background-decode loading state signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Media loading state signal handle.
    #[must_use]
    pub fn get_media_loading(&self) -> Signal<bool> {
        self.media_group().get_media_loading()
    }

    /// Returns the Markdown code block copy telemetry signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Markdown copy log signal handle.
    #[must_use]
    pub fn get_markdown_copy_log(&self) -> Signal<String> {
        self.markdown_group().get_markdown_copy_log()
    }

    /// Returns the Markdown hyperlink click telemetry signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Markdown link log signal handle.
    #[must_use]
    pub fn get_markdown_link_log(&self) -> Signal<String> {
        self.markdown_group().get_markdown_link_log()
    }

    /// Returns the Markdown GFM task toggle counter signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u32>` - Markdown tasks toggled signal handle.
    #[must_use]
    pub fn get_markdown_tasks_toggled(&self) -> Signal<u32> {
        self.markdown_group().get_markdown_tasks_toggled()
    }

    /// Returns the Markdown code example language tab index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Markdown language tab signal handle.
    #[must_use]
    pub fn get_markdown_lang_tab(&self) -> Signal<usize> {
        self.markdown_group().get_markdown_lang_tab()
    }

    /// Returns the Markdown selectable text toggle signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Markdown selectable signal handle.
    #[must_use]
    pub fn get_markdown_selectable(&self) -> Signal<bool> {
        self.markdown_group().get_markdown_selectable()
    }

    /// Returns the Stress Lab benchmark results list signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Vec<StressCaseResult>>` - Stress results signal handle.
    #[must_use]
    pub fn get_stress_results(&self) -> Signal<Vec<StressCaseResult>> {
        self.stress_group().get_stress_results()
    }

    /// Returns the Stress Lab summary readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Stress summary signal handle.
    #[must_use]
    pub fn get_stress_summary(&self) -> Signal<String> {
        self.stress_group().get_stress_summary()
    }

    /// Returns the ECharts Studio category filter index signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<usize>` - Charts category index signal handle.
    #[must_use]
    pub fn get_charts_category_idx(&self) -> Signal<usize> {
        self.charts_group().get_charts_category_idx()
    }

    /// Returns the ECharts Studio live interaction readout signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Charts event log signal handle.
    #[must_use]
    pub fn get_charts_event_log(&self) -> Signal<String> {
        self.charts_group().get_charts_event_log()
    }

    /// Lazily hydrates Media Studio sample assets on first `/media` visit, using a background worker thread on interactive native apps.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    pub fn ensure_media_loaded(&self) {
        if self.get_media_loaded().replace(true) {
            return;
        }
        if self.get_bg_workers_enabled().get() {
            let group: MediaSignals = self.media_group();
            let _: bool = group.get_media_loading().set_if_changed(true);
            let task: BackgroundTask<MediaSampleBundle> =
                BackgroundTask::spawn(Self::build_media_sample_bundle);
            let _: bool = group.get_media_bg_task().set(Some(task));
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let group: MediaSignals = self.media_group();
            let _: bool = group.get_media_loading().set_if_changed(true);
            Context::notify_frame_needed();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let bundle: MediaSampleBundle = Self::build_media_sample_bundle();
            self.commit_media_sample_bundle(bundle);
        }
    }

    /// Builds the complete Media Studio sample codec bundle (GIF89a, LIVE Photo, MP4, WAV, PDF).
    ///
    /// # Returns
    ///
    /// - `MediaSampleBundle` - Decoded sample media assets ready for signal commit.
    fn build_media_sample_bundle() -> MediaSampleBundle {
        MediaSampleBundle {
            gif: Self::build_decoded_sample_gif(),
            live: LivePhotoAsset::sample_live_photo(),
            video: Self::build_decoded_sample_mp4(),
            audio: AudioTrack::sample_synth_wav(),
            pdf: PdfDocument::sample_pdf(),
        }
    }

    /// Commits a decoded `MediaSampleBundle` into the reactive Media Studio signals on the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `MediaSampleBundle` - Decoded sample media assets.
    fn commit_media_sample_bundle(&self, bundle: MediaSampleBundle) {
        let group: MediaSignals = self.media_group();
        let MediaSampleBundle {
            gif,
            live,
            video,
            audio,
            pdf,
        } = bundle;
        let _: bool = group.get_media_gif().set(gif);
        let _: bool = group.get_media_live().set(live);
        let _: bool = group.get_media_video().set(video);
        let _: bool = group.get_media_audio().set(audio);
        let _: bool = group.get_media_pdf().set(pdf);
        let _: bool = group.get_media_loading().set_if_changed(false);
    }

    /// Advances single-threaded `wasm32` Media Studio hydration by strictly one sample asset per frame tick to stay within guest fuel budgets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&MediaSignals` - Active Media Studio signal group.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a staged asset committed or loading completed on this tick.
    #[cfg(target_arch = "wasm32")]
    fn step_staged_media_load(&self, media: &MediaSignals) -> bool {
        if media
            .get_media_gif()
            .get_untracked()
            .get_frames()
            .is_empty()
        {
            let gif: GifAnimation = Self::build_decoded_sample_gif();
            let _: bool = media.get_media_gif().set(gif);
            Context::notify_frame_needed();
            return true;
        }
        if media
            .get_media_live()
            .get_untracked()
            .get_motion_frames()
            .is_empty()
        {
            let live: LivePhotoAsset = LivePhotoAsset::sample_live_photo();
            let _: bool = media.get_media_live().set(live);
            Context::notify_frame_needed();
            return true;
        }
        if media
            .get_media_video()
            .get_untracked()
            .get_frames()
            .is_empty()
        {
            let video: VideoTrack = Self::build_decoded_sample_mp4();
            let _: bool = media.get_media_video().set(video);
            Context::notify_frame_needed();
            return true;
        }
        if media
            .get_media_audio()
            .get_untracked()
            .get_samples()
            .is_empty()
        {
            let audio: AudioTrack = AudioTrack::sample_synth_wav();
            let _: bool = media.get_media_audio().set(audio);
            Context::notify_frame_needed();
            return true;
        }
        if media.get_media_pdf().get_untracked().get_pages().is_empty() {
            let pdf: PdfDocument = PdfDocument::sample_pdf();
            let _: bool = media.get_media_pdf().set(pdf);
            let _: bool = media.get_media_loading().set_if_changed(false);
            return true;
        }
        let _: bool = media.get_media_loading().set_if_changed(false);
        true
    }

    /// Encodes and decodes a real LZW-compressed GIF89a sample stream through `GifEncoder` and `MediaCodecRegistry::decode_gif`.
    ///
    /// # Returns
    ///
    /// - `GifAnimation` - Decoded animated GIF ready for Media Studio playback.
    fn build_decoded_sample_gif() -> GifAnimation {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let (width, height, frame_count, band_start, band_end): (
            u16,
            u16,
            usize,
            usize,
            usize,
        ) = (128, 72, 4, 24, 48);
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let (width, height, frame_count, band_start, band_end): (
            u16,
            u16,
            usize,
            usize,
            usize,
        ) = (220, 124, 8, 42, 82);
        let palette: [[u8; 3]; 8] = [
            [17, 24, 39],
            [30, 41, 59],
            [56, 189, 248],
            [168, 85, 247],
            [244, 63, 94],
            [52, 211, 153],
            [226, 232, 240],
            [15, 23, 42],
        ];
        let pixel_count: usize = (width as usize) * (height as usize);
        let mut inputs: Vec<GifEncodeFrameInput> = Vec::with_capacity(frame_count);
        for frame_idx in 0..frame_count {
            let accent_idx: u8 = (2 + (frame_idx % 4)) as u8;
            let bar_x: usize = (frame_idx * 24) % (width as usize);
            let mut indices: Vec<u8> = vec![0u8; pixel_count];
            for pos_y in 0..(height as usize) {
                let row_off: usize = pos_y * (width as usize);
                let is_band: bool = (band_start..band_end).contains(&pos_y);
                for pos_x in 0..(width as usize) {
                    let dist: usize = pos_x.abs_diff(bar_x);
                    let color_idx: u8 = if is_band && dist < 18 {
                        accent_idx
                    } else if (pos_x / 16 + pos_y / 16 + frame_idx) % 2 == 0 {
                        1
                    } else {
                        7
                    };
                    indices[row_off + pos_x] = color_idx;
                }
            }
            let mut frame: GifEncodeFrameInput = GifEncodeFrameInput::default();
            frame
                .set_width(width)
                .set_height(height)
                .set_disposal(GifDisposalMethod::Keep)
                .set_delay_cs(12)
                .set_indices(indices);
            inputs.push(frame);
        }
        let encoded: Vec<u8> = GifEncoder::encode(width, height, &palette, Some(0), &inputs);
        MediaCodecRegistry::decode_gif(&encoded, MEDIA_GIF_TITLE)
            .unwrap_or_else(|_: String| GifAnimation::sample_neon_gif())
    }

    /// Builds and decodes a real ISOBMFF MP4 stream through `Mp4ContainerBuilder` and `VideoTrack::from_mp4_bytes`.
    ///
    /// # Returns
    ///
    /// - `VideoTrack` - Decoded HDR MP4 video track ready for Media Studio playback.
    fn build_decoded_sample_mp4() -> VideoTrack {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let (width, height, frame_count): (u32, u32, usize) = (160, 90, 4);
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let (width, height, frame_count): (u32, u32, usize) = (280, 158, 12);
        let accents: [Color; 4] = [
            Color::hex(0x22D3EE),
            Color::hex(0x6366F1),
            Color::hex(0xEC4899),
            Color::hex(0x10B981),
        ];
        let mut samples: Vec<Mp4BuilderSample> = Vec::with_capacity(frame_count);
        for idx in 0..frame_count {
            let img: ImageBuffer = MediaCodecRegistry::synthesize_frame(
                width,
                height,
                Color::hex(0x090D16),
                accents[idx % accents.len()],
                idx + 1,
            );
            let payload: Vec<u8> =
                SoftwareVideoDecoder::encode_intra_rgba_packet(width, height, img.get_pixels());
            let mut sample: Mp4BuilderSample = Mp4BuilderSample::default();
            sample
                .set_duration_ticks(1_000)
                .set_composition_offset_ticks(0)
                .set_is_keyframe(idx % 4 == 0)
                .set_payload(payload);
            samples.push(sample);
        }
        let mp4_bytes: Vec<u8> = Mp4ContainerBuilder::build_video_mp4(
            width,
            height,
            1_000,
            VideoCodec::H264,
            VideoColorInfo::hdr10_bt2020_pq(1000, 400),
            &samples,
        );
        match VideoTrack::from_mp4_bytes(mp4_bytes, MEDIA_VIDEO_TITLE) {
            Ok(mut track) => {
                let captions: Vec<String> = MEDIA_VIDEO_CAPTIONS
                    .iter()
                    .map(|line: &&str| (*line).to_string())
                    .collect();
                track.set_captions(captions);
                track
            }
            Err(_) => VideoTrack::sample_hdr_video(),
        }
    }

    /// Lazily populates the in-memory `.wasm` OTA registry on first `/dynamic` visit, offloading payload assembly to a background worker on interactive native apps.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    pub fn ensure_wasm_registry_loaded(&self) {
        if self.get_wasm_registry_loaded().replace(true) {
            return;
        }
        if self.get_bg_workers_enabled().get() {
            let group: DynamicSignals = self.dynamic_group();
            let _: bool = group
                .get_wasm_fault_status()
                .set_if_changed(STATUS_WASM_LOADING.to_string());
            let task: BackgroundTask<WasmSampleBundle> =
                BackgroundTask::spawn(Self::build_wasm_sample_bundle);
            let _: bool = group.get_wasm_bg_task().set(Some(task));
            return;
        }
        Self::populate_wasm_registry(self.get_wasm_registry());
    }

    /// Commits any pending in-flight background WASM registry build synchronously so interactive clicks never race the worker.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    pub fn ensure_wasm_registry_ready_now(&self) {
        self.ensure_wasm_registry_loaded();
        if let Some(group) = self.get_dynamic_signals().get()
            && let Some(task) = group.get_wasm_bg_task().get_untracked()
            && let Some(bundle) = task.take_blocking()
        {
            Self::commit_wasm_sample_bundle(self.get_wasm_registry(), bundle);
            let _: bool = group.get_wasm_bg_task().set(None);
            let _: bool = group
                .get_wasm_fault_status()
                .set_if_changed(DEFAULT_WASM_STATUS.to_string());
        }
    }

    /// Polls any active background worker tasks (`/media`, `/dynamic`) and commits finished payloads atomically onto the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if any background payload committed on this frame.
    pub fn poll_async_loads(&self) -> bool {
        let mut committed: bool = false;
        if let Some(media) = self.get_media_signals().get()
            && let Some(task) = media.get_media_bg_task().get_untracked()
            && let Some(bundle) = task.try_take()
        {
            let _: bool = media.get_media_bg_task().set(None);
            self.commit_media_sample_bundle(bundle);
            committed = true;
        }
        #[cfg(target_arch = "wasm32")]
        if !committed
            && let Some(media) = self.get_media_signals().get()
            && media.get_media_bg_task().get_untracked().is_none()
            && media.get_media_loading().get_untracked()
            && self.step_staged_media_load(&media)
        {
            committed = true;
        }
        if let Some(dyn_group) = self.get_dynamic_signals().get()
            && let Some(task) = dyn_group.get_wasm_bg_task().get_untracked()
            && let Some(bundle) = task.try_take()
        {
            let _: bool = dyn_group.get_wasm_bg_task().set(None);
            Self::commit_wasm_sample_bundle(self.get_wasm_registry(), bundle);
            let _: bool = dyn_group
                .get_wasm_fault_status()
                .set_if_changed(DEFAULT_WASM_STATUS.to_string());
            committed = true;
        }
        if poll_stress_queue(self) {
            committed = true;
        }
        let next_release_snap: Option<ReleaseUpdateSnapshot> =
            self.get_release_updater().try_borrow_mut().ok().and_then(
                |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                    ctrl.poll(Some(self.get_wasm_manager()), RELEASE_HOT_UPDATE_SLOT)
                },
            );
        if let Some(snap) = next_release_snap {
            let _: bool = self.get_release_update_snapshot().set(snap);
            committed = true;
        }
        committed
    }

    /// Returns `true` when any background asset loader or serial Stress Lab benchmark worker is still in progress.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while background or queued serial work remains pending.
    #[must_use]
    pub fn has_pending_async_work(&self) -> bool {
        let media_busy: bool = self
            .get_media_signals()
            .get()
            .is_some_and(|media: MediaSignals| {
                let bg_active: bool = media.get_media_bg_task().get_untracked().is_some();
                #[cfg(target_arch = "wasm32")]
                {
                    bg_active || media.get_media_loading().get_untracked()
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    bg_active
                }
            });
        let wasm_busy: bool =
            self.get_dynamic_signals()
                .get()
                .is_some_and(|dyn_group: DynamicSignals| {
                    dyn_group.get_wasm_bg_task().get_untracked().is_some()
                });
        let updater_busy: bool = self.get_release_update_snapshot().get_untracked().is_busy();
        let core_busy: bool = media_busy || wasm_busy;
        let async_busy: bool = core_busy || updater_busy;
        async_busy || is_stress_queue_busy(self)
    }

    /// Starts an asynchronous GitHub Releases check for a newer showcase version (or forwards the command to the host when running inside `guest-wasm`).
    pub fn start_release_update_check(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::CheckRelease);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                        let _: bool = ctrl.start_check();
                        ctrl.snapshot()
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Starts downloading the matched dynamic `.wasm` patch or native installer for the latest release.
    ///
    /// # Arguments
    ///
    /// - `ReleaseUpdateKind` - Artifact kind to download.
    pub fn start_release_download(&self, kind: ReleaseUpdateKind) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::DownloadRelease {
                    kind,
                });
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                        let _: bool = ctrl.start_download(kind);
                        ctrl.snapshot()
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Cancels any active release check or download and clears its OS notification.
    pub fn cancel_release_download(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool = GuestSdkHost::host_send_updater_command(
                &GuestUpdaterCommand::CancelReleaseDownload,
            );
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                        let _: bool = ctrl.cancel();
                        ctrl.snapshot()
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Launches the OS installer for a downloaded `ReadyToInstall` package.
    pub fn install_ready_release(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::InstallReadyRelease);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                        let _: bool = ctrl.install_ready_package();
                        ctrl.snapshot()
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Manually switches or rolls back the active Full-App Dynamic WASM runtime to an installed historical version by its lowercase SHA-256 digest.
    ///
    /// # Arguments
    ///
    /// - `&str` - Lowercase SHA-256 hex digest from `ReleaseUpdateSnapshot::get_version_history`.
    pub fn switch_release_wasm_version(&self, sha256: &str) {
        let target_sha: String = sha256.trim().to_string();
        if target_sha.is_empty() {
            return;
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::SwitchVersion {
                    sha256: target_sha,
                });
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| match ctrl
                        .switch_to_version(&target_sha)
                    {
                        Ok(snap) => snap,
                        Err(_) => ctrl.snapshot(),
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Rolls back an active Full-App Dynamic WASM release to the previous warm last-known-good module.
    pub fn rollback_release_app_wasm(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::RollbackWasm);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                        let _: Option<ReleaseUpdateSnapshot> = ctrl.rollback_app_wasm();
                        ctrl.snapshot()
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Unmounts any applied release `.wasm` dynamic patch or full-app guest update and restores built-in content.
    pub fn restore_release_wasm(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::RestoreBuiltin);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            self.get_wasm_manager()
                .unmount_partial(RELEASE_HOT_UPDATE_SLOT);
            let next_snap: Option<ReleaseUpdateSnapshot> =
                self.get_release_updater().try_borrow_mut().ok().map(
                    |mut ctrl: RefMut<'_, ReleaseUpdateController>| {
                        ctrl.clear_app_wasm();
                        ctrl.clear_wasm_update();
                        ctrl.snapshot()
                    },
                );
            if let Some(snap) = next_snap {
                let _: bool = self.get_release_update_snapshot().set(snap);
            }
        }
    }

    /// Connects the unified update hub to a hot-update server and optional HTTP forward proxy.
    ///
    /// # Arguments
    ///
    /// - `&str` - Hot-update server base URL.
    /// - `&str` - Optional HTTP forward proxy URL (empty for direct).
    /// - `&str` - Target release channel name.
    pub fn connect_hot_update_proxy(&self, server_url: &str, proxy_url: &str, channel: &str) {
        let clean_server: String = server_url.trim().to_string();
        if clean_server.is_empty() {
            return;
        }
        let clean_proxy: String = proxy_url.trim().to_string();
        let clean_channel: String = if channel.trim().is_empty() {
            DEFAULT_HOT_UPDATE_CHANNEL.to_string()
        } else {
            channel.trim().to_string()
        };
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::ConnectProxy {
                    server_url: clean_server,
                    proxy_url: clean_proxy,
                    channel: clean_channel,
                });
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let env_cfg: HotUpdateProxyConfig = UpdateClientConfig::resolve_proxy_env();
            let proxy_opt: Option<String> = (!clean_proxy.is_empty()).then_some(clean_proxy);
            let mut cfg: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
                clean_server,
                proxy_opt,
                None,
                clean_channel,
                true,
                DEFAULT_POLL_FALLBACK_SECS,
            );
            let _: &mut HotUpdateProxyConfig =
                cfg.set_cache_dir(env_cfg.cache_dir_path().map(Path::to_path_buf));
            let client_cfg: UpdateClientConfig = cfg.to_full_app_client_config(
                DYNAMIC_PROXY_PROJECT.to_string(),
                WASM_SHOWCASE_SIGNING_KEY.as_bytes().to_vec(),
            );
            let _: Result<(), DynamicReleaseError> =
                self.get_dynamic_hub().connect_hot_updates(client_cfg);
        }
    }

    /// Disconnects the live hot-update server / proxy session.
    pub fn disconnect_hot_update_proxy(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool =
                GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::DisconnectProxy);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            self.get_dynamic_hub().disconnect_hot_updates();
        }
    }

    /// Triggers an immediate manifest reconciliation pull on the connected hot-update server / proxy session.
    pub fn pull_hot_update_proxy(&self) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: bool = GuestSdkHost::host_send_updater_command(&GuestUpdaterCommand::PullProxy);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: bool = self.get_dynamic_hub().request_hot_update_reconcile();
        }
    }

    /// Executes a `GuestUpdaterCommand` received from an active Full-App WASM guest on the real host controller and hub.
    ///
    /// # Arguments
    ///
    /// - `GuestUpdaterCommand` - Command emitted by guest updater UI.
    pub fn execute_guest_updater_command(&self, cmd: GuestUpdaterCommand) {
        match cmd {
            GuestUpdaterCommand::CheckRelease => self.start_release_update_check(),
            GuestUpdaterCommand::DownloadRelease { kind } => self.start_release_download(kind),
            GuestUpdaterCommand::CancelReleaseDownload => self.cancel_release_download(),
            GuestUpdaterCommand::InstallReadyRelease => self.install_ready_release(),
            GuestUpdaterCommand::SwitchVersion { sha256 } => {
                self.switch_release_wasm_version(&sha256);
            }
            GuestUpdaterCommand::RollbackWasm => self.rollback_release_app_wasm(),
            GuestUpdaterCommand::RestoreBuiltin => self.restore_release_wasm(),
            GuestUpdaterCommand::ConnectProxy {
                server_url,
                proxy_url,
                channel,
            } => self.connect_hot_update_proxy(&server_url, &proxy_url, &channel),
            GuestUpdaterCommand::DisconnectProxy => self.disconnect_hot_update_proxy(),
            GuestUpdaterCommand::PullProxy => self.pull_hot_update_proxy(),
        }
    }

    /// Returns the active Full-App guest WASM SHA-256 hex digest, or an empty string when built-in native UI is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared showcase state reference.
    ///
    /// # Returns
    ///
    /// - `String` - Active guest SHA-256 digest when swapped, or empty string.
    #[must_use]
    pub fn active_guest_sha256(&self) -> String {
        if let Ok(mgr) = self.get_guest_hot_swap().try_borrow() {
            return mgr.active_sha256().to_string();
        }
        String::new()
    }

    /// Builds a synchronized `GuestUpdaterSyncState` snapshot combining host GitHub Releases, version history, and Proxy live status.
    ///
    /// # Returns
    ///
    /// - `GuestUpdaterSyncState` - Combined updater snapshot ready to push to the active guest.
    #[must_use]
    pub fn build_guest_updater_sync_state(&self) -> GuestUpdaterSyncState {
        GuestUpdaterSyncState::new(
            self.get_release_update_snapshot().get_untracked(),
            self.get_dynamic_hub()
                .hot_update_status_signal()
                .get_untracked(),
        )
    }

    /// Captures a serializable `ShowcaseHotSwapStateV1` snapshot without forcing unvisited lazy signals to materialize.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `ShowcaseHotSwapStateV1` - Current showcase navigation, theme, locale, form, counter, and scroll snapshot.
    #[must_use]
    pub fn capture_hot_swap_state(&self) -> ShowcaseHotSwapStateV1 {
        let mut snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
        let scheme: DesignScheme = self.get_theme().get_scheme().get_untracked();
        let pref: ThemeModePreference = self.get_theme().get_mode_preference().get_untracked();
        let _: &mut ShowcaseHotSwapStateV1 = snap
            .set_route(self.get_route().get_untracked())
            .set_theme_scheme_idx(ShowcaseHotSwapStateV1::scheme_index(scheme))
            .set_theme_mode_pref(ShowcaseHotSwapStateV1::mode_pref_to_u8(pref))
            .set_locale(self.get_locale().get_untracked())
            .set_auto_hide_chrome(self.get_auto_hide_chrome().get_untracked())
            .set_show_fps_hud(self.get_show_fps_hud().get_untracked())
            .set_swipe_routing(self.get_swipe_routing().get_untracked())
            .set_reduced_motion(self.get_reduced_motion().get_untracked())
            .set_adaptive_auto_switch(self.get_adaptive_auto_switch().get_untracked());
        if let Some(reactive) = self.get_reactive_signals().get() {
            let _: &mut ShowcaseHotSwapStateV1 =
                snap.set_reactive_counter(reactive.get_counter().get_untracked());
        }
        if let Some(dyn_group) = self.get_dynamic_signals().get() {
            let _: &mut ShowcaseHotSwapStateV1 =
                snap.set_sibling_counter(dyn_group.get_sibling_counter().get_untracked());
        }
        if let Some(forms) = self.get_forms_signals().get() {
            let _: &mut ShowcaseHotSwapStateV1 = snap
                .set_forms_username(forms.get_username().get_untracked())
                .set_forms_bio(forms.get_bio().get_untracked())
                .set_forms_stepper(forms.get_stepper_value().get_untracked());
        }
        if let Some(data) = self.get_data_signals().get() {
            let _: &mut ShowcaseHotSwapStateV1 =
                snap.set_list_scroll_y(data.get_list_scroll_y().get_untracked());
        }
        snap
    }

    /// Applies a decoded `ShowcaseHotSwapStateV1` snapshot into live reactive showcase signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&ShowcaseHotSwapStateV1` - Snapshot to restore.
    pub fn apply_hot_swap_state(&self, snap: &ShowcaseHotSwapStateV1) {
        if !snap.get_route().is_empty() {
            let _: bool = self.get_route().set_if_changed(snap.get_route().clone());
        }
        let target_scheme: DesignScheme =
            ShowcaseHotSwapStateV1::scheme_from_index(snap.get_theme_scheme_idx());
        let _: bool = self.get_theme().get_scheme().set_if_changed(target_scheme);
        if let Ok(pref) = ShowcaseHotSwapStateV1::u8_to_mode_pref(snap.get_theme_mode_pref()) {
            let sys_dark: bool = self.get_system_prefers_dark_cached().get();
            self.set_theme_mode_preference(pref, sys_dark);
        }
        if !snap.get_locale().is_empty() {
            let _: bool = self.get_locale().set_if_changed(snap.get_locale().clone());
        }
        let _: bool = self
            .get_auto_hide_chrome()
            .set_if_changed(snap.get_auto_hide_chrome());
        let _: bool = self
            .get_show_fps_hud()
            .set_if_changed(snap.get_show_fps_hud());
        let _: bool = self
            .get_swipe_routing()
            .set_if_changed(snap.get_swipe_routing());
        let _: bool = self
            .get_reduced_motion()
            .set_if_changed(snap.get_reduced_motion());
        let _: bool = self
            .get_adaptive_auto_switch()
            .set_if_changed(snap.get_adaptive_auto_switch());
        if self.get_reactive_signals().get().is_some()
            || snap.get_reactive_counter() != GUEST_DEFAULT_REACTIVE_COUNTER
        {
            let _: bool = self
                .get_counter()
                .set_if_changed(snap.get_reactive_counter());
        }
        if self.get_dynamic_signals().get().is_some() || snap.get_sibling_counter() != 0 {
            let _: bool = self
                .get_sibling_counter()
                .set_if_changed(snap.get_sibling_counter());
        }
        let forms_dirty: bool = self.get_forms_signals().get().is_some()
            || snap.get_forms_username() != GUEST_DEFAULT_USERNAME
            || snap.get_forms_bio() != GUEST_DEFAULT_BIO
            || snap.get_forms_stepper() != GUEST_DEFAULT_FORMS_STEPPER;
        if forms_dirty {
            let _: bool = self
                .get_username()
                .set_if_changed(snap.get_forms_username().clone());
            let _: bool = self.get_bio().set_if_changed(snap.get_forms_bio().clone());
            let _: bool = self
                .get_stepper_value()
                .set_if_changed(snap.get_forms_stepper());
        }
        if self.get_data_signals().get().is_some()
            || (snap.get_list_scroll_y() - GUEST_DEFAULT_SCROLL_Y).abs() > 0.01
        {
            let _: bool = self
                .get_list_scroll_y()
                .set_if_changed(snap.get_list_scroll_y());
        }
    }

    /// Returns the live effective semantic version string (tracking active hot-swapped WASM releases reactively and falling back to `SHOWCASE_RELEASE_VERSION`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `String` - Effective semantic version without leading `"v"` prefix.
    #[must_use]
    pub fn effective_release_version(&self) -> String {
        let snap: ReleaseUpdateSnapshot = self.get_release_update_snapshot().get();
        let raw: &str = snap.effective_version().trim().trim_start_matches('v');
        if raw.is_empty() {
            SHOWCASE_RELEASE_VERSION.trim_start_matches('v').to_string()
        } else {
            raw.to_string()
        }
    }

    /// Serializes the active showcase state into a versioned `GuestSwapEnvelope` for `App` native-to-guest swaps.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Wire-ready state handoff envelope.
    #[must_use]
    pub fn snapshot_hot_swap_envelope(&self) -> GuestSwapEnvelope {
        let ver: String = self
            .get_release_update_snapshot()
            .get_untracked()
            .effective_version()
            .to_string();
        let active_ver: &str = if ver.is_empty() {
            SHOWCASE_RELEASE_VERSION
        } else {
            ver.as_str()
        };
        self.capture_hot_swap_state().to_swap_envelope(active_ver)
    }

    /// Restores a `GuestSwapEnvelope` produced by a guest WASM module back into native showcase signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    /// - `&GuestSwapEnvelope` - Incoming swap state envelope.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` on valid v1 snapshot decode, or ABI error.
    pub fn restore_hot_swap_envelope(
        &self,
        envelope: &GuestSwapEnvelope,
    ) -> Result<(), GuestAbiError> {
        let decoded: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::from_swap_envelope(envelope)?;
        self.apply_hot_swap_state(&decoded);
        Ok(())
    }

    /// Lazily initializes the Stress Lab workload descriptors on first `/stress` visit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    pub fn ensure_stress_loaded(&self) {
        if self.get_stress_loaded().replace(true) {
            return;
        }
        let _: bool = self.get_stress_results().set(default_stress_results());
    }

    /// Lazily marks ECharts Studio hydrated on first `/charts` visit so Frame 1 incurs zero chart option allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    pub fn ensure_charts_loaded(&self) {
        let _: bool = self.get_charts_loaded().replace(true);
    }

    /// Assembles all genuine executable partial, global, and fault-case `.wasm` binary entries into a `Send` bundle.
    ///
    /// # Returns
    ///
    /// - `WasmSampleBundle` - Pre-built `.wasm` registry entries.
    fn build_wasm_sample_bundle() -> WasmSampleBundle {
        let p_v1: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(TITLE_WASM_PARTIAL_V1, 1, 0x2563EB);
        let p_v2: Vec<u8> =
            WasmSandboxConfig::build_partial_widget_wasm(WASM_TITLE_PARTIAL_V2, 2, 0x7C3AED);
        let g_v1: Vec<u8> = WasmSandboxConfig::build_global_app_wasm(WASM_TITLE_GLOBAL_V1, 1);
        let g_v2: Vec<u8> = WasmSandboxConfig::build_global_app_wasm(WASM_TITLE_GLOBAL_V2, 2);
        let entries: Vec<WasmRegistryEntry> = vec![
            WasmRegistryEntry {
                url: URL_WASM_PARTIAL_V1.to_string(),
                bytes: p_v1.clone(),
                etag: WASM_ETAG_P1.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_PARTIAL_V2.to_string(),
                bytes: p_v2,
                etag: WASM_ETAG_P2.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_GLOBAL_V1.to_string(),
                bytes: g_v1,
                etag: WASM_ETAG_G1.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_GLOBAL_V2.to_string(),
                bytes: g_v2,
                etag: WASM_ETAG_G2.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_TIMEOUT_RETRY.to_string(),
                bytes: p_v1.clone(),
                etag: WASM_ETAG_RETRY.to_string(),
                fault: WasmFaultKind::TimeoutOnceThenSucceed,
            },
            WasmRegistryEntry {
                url: URL_WASM_HTTP_500.to_string(),
                bytes: p_v1.clone(),
                etag: WASM_ETAG_500.to_string(),
                fault: WasmFaultKind::Http500,
            },
            WasmRegistryEntry {
                url: URL_WASM_CORRUPTED.to_string(),
                bytes: WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::CorruptedMagic),
                etag: WASM_ETAG_CORRUPT.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_TAMPERED.to_string(),
                bytes: p_v1,
                etag: WASM_ETAG_TAMPER.to_string(),
                fault: WasmFaultKind::TamperedChecksum,
            },
            WasmRegistryEntry {
                url: URL_WASM_BAD_ABI.to_string(),
                bytes: WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::AbiMismatch),
                etag: WASM_ETAG_ABI.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_MISSING_EXPORT.to_string(),
                bytes: WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::MissingExport),
                etag: WASM_ETAG_NOEXP.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_FUEL_BOMB.to_string(),
                bytes: WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::InfiniteLoopOutOfFuel),
                etag: WASM_ETAG_FUEL.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_TRAP.to_string(),
                bytes: WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::ExecutionTrap),
                etag: WASM_ETAG_TRAP.to_string(),
                fault: WasmFaultKind::None,
            },
            WasmRegistryEntry {
                url: URL_WASM_OVERSIZED.to_string(),
                bytes: WasmSandboxConfig::build_faulty_wasm(WasmFaultKind::OversizedBinary),
                etag: WASM_ETAG_BIG.to_string(),
                fault: WasmFaultKind::None,
            },
        ];
        WasmSampleBundle { entries }
    }

    /// Commits a pre-built `WasmSampleBundle` into `registry`.
    ///
    /// # Arguments
    ///
    /// - `&RegistryWasmFetcher` - Target CDN registry fetcher.
    /// - `WasmSampleBundle` - Pre-built registry entries.
    fn commit_wasm_sample_bundle(registry: &RegistryWasmFetcher, bundle: WasmSampleBundle) {
        let WasmSampleBundle { entries } = bundle;
        for entry in entries.into_iter() {
            let WasmRegistryEntry {
                url,
                bytes,
                etag,
                fault,
            } = entry;
            registry.register(url, bytes, etag, fault);
        }
    }

    /// Registers genuine executable partial, global, and fault-case `.wasm` binaries into `registry`.
    ///
    /// # Arguments
    ///
    /// - `&RegistryWasmFetcher` - Target CDN registry fetcher.
    pub fn populate_wasm_registry(registry: &RegistryWasmFetcher) {
        let bundle: WasmSampleBundle = Self::build_wasm_sample_bundle();
        Self::commit_wasm_sample_bundle(registry, bundle);
    }

    /// Formats a concise single-line top navbar title for `route`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active route path.
    ///
    /// # Returns
    ///
    /// - `String` - Concise 1-2 word page title for the top navigation bar.
    #[must_use]
    pub fn breadcrumb_for_route(route: &str) -> String {
        SHOWCASE_ROUTES
            .iter()
            .find(|spec: &&ShowcaseRouteSpec| spec.get_path() == route)
            .map(|spec: &ShowcaseRouteSpec| spec.get_title())
            .unwrap_or(route)
            .to_string()
    }

    /// Registers dynamic OTA and WASM event handlers on `self.dynamic_hub` without eagerly allocating `/dynamic` signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    fn wire_dynamic_hub_actions(&self) {
        let route_sig: Signal<String> = self.get_route();
        let dyn_cell: Rc<Cell<Option<DynamicSignals>>> = self.get_dynamic_signals().clone();
        let owner_scope: Scope = self.get_state_scope();
        let mgr_act: WasmDynamicManager = self.get_wasm_manager().clone();
        self.get_dynamic_hub()
            .on_action(move |ui_event: &DynamicActionEvent| {
                let dyn_group: DynamicSignals =
                    DynamicSignals::get_or_init(dyn_cell.as_ref(), owner_scope);
                let action_log: Signal<String> = dyn_group.get_dynamic_action_log();
                let wasm_status: Signal<String> = dyn_group.get_wasm_fault_status();
                let summary: String = format!(
                    "{} from {} ({})",
                    ui_event.get_action(),
                    ui_event.get_source_id(),
                    ui_event.get_payload()
                );
                let _: bool = action_log.set_if_changed(summary);
                if let Some(target_route) = ui_event.get_action().strip_prefix("navigate:") {
                    let _: bool = route_sig.set_if_changed(target_route.to_string());
                } else if ui_event.get_action().as_str() == "return_dynamic" {
                    let _: bool = route_sig.set_if_changed(ROUTE_DYNAMIC.to_string());
                } else if ui_event.get_action().as_str() == "wasm_interact" {
                    let target_slot: String = if ui_event.get_source_id().trim().is_empty() {
                        SLOT_WASM_WIDGET.to_string()
                    } else {
                        ui_event.get_source_id().clone()
                    };
                    let scope: WasmDynamicScope = WasmDynamicScope::Partial {
                        slot_id: target_slot,
                    };
                    match mgr_act.dispatch_wasm_event(&scope, 1) {
                        Ok(next_st) => {
                            let _: bool = wasm_status.set(format!(
                                "WASM euv_on_event executed inside sandbox -> next_state={next_st} (native UI re-rendered)"
                            ));
                        }
                        Err(err) => {
                            let _: bool = wasm_status.set(format!("WASM event error: {err}"));
                        }
                    }
                } else if ui_event.get_action().as_str() == "global_wasm_action" {
                    match mgr_act.dispatch_wasm_event(&WasmDynamicScope::Global, 1) {
                        Ok(next_st) => {
                            let _: bool = wasm_status.set(format!(
                                "Global WASM euv_on_event executed live -> state={next_st} (full shell re-rendered)"
                            ));
                        }
                        Err(err) => {
                            let _: bool =
                                wasm_status.set(format!("Global WASM event error: {err}"));
                        }
                    }
                } else if ui_event.get_action().as_str() == "global_wasm_rollback" {
                    match mgr_act.rollback_global("user rollback") {
                        Ok(ver) => {
                            let _: bool = wasm_status.set(format!(
                                "Rolled back Global WASM shell to v{ver} (0 = native shell)"
                            ));
                        }
                        Err(_) => {
                            mgr_act.restore_native_global();
                            let _: bool =
                                wasm_status.set(STATUS_RESTORED_NATIVE_SHELL.to_string());
                        }
                    }
                } else if ui_event.get_action().as_str() == "global_wasm_restore" {
                    mgr_act.restore_native_global();
                    let _: bool = wasm_status.set(STATUS_RESTORED_NATIVE_SHELL.to_string());
                }
            });
    }

    /// Rebinds `hub` onto this state and updates `wasm_manager` and router integration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable showcase state.
    /// - `DynamicUpdateHub` - Shared dynamic update hub owned by `App`.
    pub fn attach_dynamic_hub(&mut self, hub: DynamicUpdateHub) {
        let wasm_mgr: WasmDynamicManager = WasmDynamicManager::new(
            hub.clone(),
            Rc::new(self.get_wasm_registry().clone()),
            WasmSandboxConfig::default(),
        );
        let Self {
            dynamic_hub,
            wasm_manager,
            router,
            ..
        } = self;
        let _: EuvRouter = router.clone().with_dynamic_hub(hub.clone());
        *dynamic_hub = hub;
        *wasm_manager = wasm_mgr;
        self.wire_dynamic_hub_actions();
    }

    /// Builds `AiAppHooks` bridging route, theme, and 3D/2D game engine telemetry and controls to AI Schema v1 without eagerly allocating `/game3d` signals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state reference.
    ///
    /// # Returns
    ///
    /// - `AiAppHooks` - Configured AI automation hooks bound to this state.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub fn build_ai_hooks(&self) -> AiAppHooks {
        let route_get: Signal<String> = self.get_route();
        let route_set: Signal<String> = self.get_route();
        let theme_get: UiThemeState = self.get_theme().clone();
        let theme_set: UiThemeState = self.get_theme().clone();
        let e3d_stats_cell: Rc<Cell<Option<Engine3dSignals>>> = self.get_engine3d_signals().clone();
        let e3d_ctrl_cell: Rc<Cell<Option<Engine3dSignals>>> = self.get_engine3d_signals().clone();
        let owner_scope: Scope = self.get_state_scope();
        AiAppHooks::new()
            .on_route(move || route_get.get_untracked())
            .on_scheme(move || theme_get.get_scheme().get_untracked().as_str().to_string())
            .on_game_stats(move || {
                let green_val: Engine3dSignals =
                    Engine3dSignals::get_or_init(e3d_stats_cell.as_ref(), owner_scope);
                let raw: String = format!(
                    "{{\"preset_idx\":{},\"rt_idx\":{},\"resolution_scale_pct\":{:.1},\"time_of_day\":{:.2},\"camera_mode\":{},\"import_status\":{:?}}}",
                    green_val.get_engine3d_preset_idx().get_untracked(),
                    green_val.get_engine3d_rt_idx().get_untracked(),
                    green_val.get_engine3d_res_scale().get_untracked(),
                    green_val.get_engine3d_time_of_day().get_untracked(),
                    green_val.get_engine3d_camera_mode().get_untracked(),
                    green_val.get_engine3d_import_status().get_untracked()
                );
                AiSchemaProtocol::parse_json_value(&raw)
            })
            .on_navigate(move |target: &str| {
                let _: bool = route_set.set_if_changed(target.to_string());
                Ok(())
            })
            .on_set_theme(move |scheme_opt: Option<&str>, mode_opt: Option<&str>| {
                if let Some(s_name) = scheme_opt {
                    let matched: Option<DesignScheme> = DesignScheme::all()
                        .into_iter()
                        .find(|ds: &DesignScheme| ds.as_str().eq_ignore_ascii_case(s_name));
                    match matched {
                        Some(ds) => theme_set.select_scheme(ds),
                        None => return Err(format!("Unknown design scheme: {s_name}")),
                    }
                }
                if let Some(m_name) = mode_opt {
                    let (next_pref, next_dark): (ThemeModePreference, bool) =
                        if m_name.eq_ignore_ascii_case(THEME_MODE_DARK) {
                            (ThemeModePreference::Dark, true)
                        } else if m_name.eq_ignore_ascii_case(THEME_MODE_LIGHT) {
                            (ThemeModePreference::Light, false)
                        } else {
                            return Err(format!("Unknown theme mode: {m_name}"));
                        };
                    theme_set.set_mode_preference(next_pref, next_dark);
                }
                Ok(())
            })
            .on_game_control(move |cmd: &str, payload: &Value| {
                let geometry_val: Engine3dSignals =
                    Engine3dSignals::get_or_init(e3d_ctrl_cell.as_ref(), owner_scope);
                let num_val: f64 = payload
                    .as_f64()
                    .or_else(|| payload.get("value").and_then(|item_val: &Value| item_val.as_f64()))
                    .unwrap_or(0.0);
                match cmd {
                    "camera_mode" => {
                        let next_cam: u8 = (num_val.round() as u8).min(10);
                        let _: bool = geometry_val.get_engine3d_camera_mode().set_if_changed(next_cam);
                        Ok(AiSchemaProtocol::parse_json_value(&format!(
                            "{{\"camera_mode\":{next_cam}}}"
                        )))
                    }
                    "preset" => {
                        let next_p: usize = (num_val.round() as usize).min(4);
                        let _: bool = geometry_val.get_engine3d_preset_idx().set_if_changed(next_p);
                        Ok(AiSchemaProtocol::parse_json_value(&format!(
                            "{{\"preset_idx\":{next_p}}}"
                        )))
                    }
                    "ray_tracing" => {
                        let next_rt: usize = (num_val.round() as usize).min(3);
                        let _: bool = geometry_val.get_engine3d_rt_idx().set_if_changed(next_rt);
                        Ok(AiSchemaProtocol::parse_json_value(&format!(
                            "{{\"rt_idx\":{next_rt}}}"
                        )))
                    }
                    "resolution_scale" => {
                        let next_s: f32 = (num_val as f32).clamp(40.0, 125.0);
                        let _: bool = geometry_val.get_engine3d_res_scale().set_if_changed(next_s);
                        Ok(AiSchemaProtocol::parse_json_value(&format!(
                            "{{\"resolution_scale_pct\":{next_s:.1}}}"
                        )))
                    }
                    "time_of_day" => {
                        let next_t: f32 = (num_val as f32).clamp(6.0, 23.0);
                        let _: bool = geometry_val.get_engine3d_time_of_day().set_if_changed(next_t);
                        Ok(AiSchemaProtocol::parse_json_value(&format!(
                            "{{\"time_of_day\":{next_t:.2}}}"
                        )))
                    }
                    "import_model" => {
                        let next_q: u64 = geometry_val
                            .get_engine3d_import_queue()
                            .get_untracked()
                            .saturating_add(1);
                        let _: bool = geometry_val.get_engine3d_import_queue().set_if_changed(next_q);
                        Ok(AiSchemaProtocol::parse_json_value(&format!(
                            "{{\"import_queue\":{next_q}}}"
                        )))
                    }
                    other => Err(format!("Unknown game control command: {other}")),
                }
            })
            .on_set_config({
                let node_style: ShowcaseState = self.clone();
                move |key: &str, value: &Value| {
                    let as_bool = move |flag_val: &Value| -> Result<bool, String> {
                        flag_val
                            .as_bool()
                            .ok_or_else(|| format!("Config key '{key}' expects a boolean value"))
                    };
                    let as_usize = move |int_val: &Value| -> Result<usize, String> {
                        int_val
                            .as_u64()
                            .map(|item_count: u64| item_count as usize)
                            .ok_or_else(|| format!("Config key '{key}' expects an unsigned integer"))
                    };
                    let parse_float = move |sample_val: &Value| -> Result<f32, String> {
                        sample_val
                            .as_f64()
                            .map(|node_entry: f64| node_entry as f32)
                            .ok_or_else(|| format!("Config key '{key}' expects a numeric value"))
                    };
                    match key {
                        "route" => {
                            let target: &str = value.as_str().ok_or_else(|| {
                                "Config key 'route' expects a string path".to_string()
                            })?;
                            let _: bool = node_style.get_route().set_if_changed(target.to_string());
                            Ok(Value::String(target.to_string()))
                        }
                        "theme.scheme" => {
                            let s_name: &str = value.as_str().ok_or_else(|| {
                                "Config key 'theme.scheme' expects a string".to_string()
                            })?;
                            let matched: Option<DesignScheme> = DesignScheme::all()
                                .into_iter()
                                .find(|ds: &DesignScheme| ds.as_str().eq_ignore_ascii_case(s_name));
                            match matched {
                                Some(ds) => {
                                    node_style.get_theme().select_scheme(ds);
                                    Ok(Value::String(ds.as_str().to_string()))
                                }
                                None => Err(format!("Unknown design scheme: {s_name}")),
                            }
                        }
                        "theme.mode" => {
                            let m_name: &str = value.as_str().ok_or_else(|| {
                                "Config key 'theme.mode' expects 'Light' or 'Dark'".to_string()
                            })?;
                            let next_pref: ThemeModePreference =
                                if m_name.eq_ignore_ascii_case(THEME_MODE_DARK) {
                                    ThemeModePreference::Dark
                                } else if m_name.eq_ignore_ascii_case(THEME_MODE_LIGHT) {
                                    ThemeModePreference::Light
                                } else {
                                    return Err(format!("Unknown theme mode: {m_name}"));
                                };
                            let sys_dark: bool =
                                node_style.get_system_prefers_dark_cached().get();
                            node_style.set_theme_mode_preference(next_pref, sys_dark);
                            let next_mode: ThemeMode = next_pref.resolve(sys_dark);
                            Ok(Value::String(
                                if next_mode == ThemeMode::Dark {
                                    THEME_MODE_DARK
                                } else {
                                    THEME_MODE_LIGHT
                                }
                                .to_string(),
                            ))
                        }
                        "shell.auto_hide_chrome" => {
                            let flag_value: bool = as_bool(value)?;
                            let _: bool = node_style.get_auto_hide_chrome().set_if_changed(flag_value);
                            Ok(Value::Bool(flag_value))
                        }
                        "shell.show_fps_hud" => {
                            let is_matched: bool = as_bool(value)?;
                            let _: bool = node_style.get_show_fps_hud().set_if_changed(is_matched);
                            Ok(Value::Bool(is_matched))
                        }
                        "shell.swipe_routing" => {
                            let blue_val: bool = as_bool(value)?;
                            let _: bool = node_style.get_swipe_routing().set_if_changed(blue_val);
                            Ok(Value::Bool(blue_val))
                        }
                        "shell.reduced_motion" => {
                            let byte_val: bool = as_bool(value)?;
                            let _: bool = node_style.get_reduced_motion().set_if_changed(byte_val);
                            Ok(Value::Bool(byte_val))
                        }
                        "shell.cmd_palette_open" => {
                            let bounds_val: bool = as_bool(value)?;
                            let _: bool = node_style.get_cmd_palette_open().set_if_changed(bounds_val);
                            Ok(Value::Bool(bounds_val))
                        }
                        "render.adaptive_auto_switch" => {
                            let second_val: bool = as_bool(value)?;
                            let _: bool = node_style.get_adaptive_auto_switch().set_if_changed(second_val);
                            Ok(Value::Bool(second_val))
                        }
                        "render.mode_index" => {
                            let idx: usize = if let Some(source_val) = value.as_str() {
                                if source_val.eq_ignore_ascii_case("Software") {
                                    1
                                } else if source_val.eq_ignore_ascii_case("Hardware") {
                                    2
                                } else if source_val.eq_ignore_ascii_case("Hybrid") {
                                    3
                                } else {
                                    0
                                }
                            } else {
                                as_usize(value)?.min(3)
                            };
                            let _: bool = node_style.get_render_mode_index().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "window.fullscreen" => {
                            let flag_value_primary: bool = as_bool(value)?;
                            let _: bool = node_style.get_fullscreen().set_if_changed(flag_value_primary);
                            Ok(Value::Bool(flag_value_primary))
                        }
                        "window.demo_fps_cap_index" => {
                            let idx: usize = as_usize(value)?.min(6);
                            let _: bool = node_style.get_demo_fps_cap_index().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "markdown.selectable" => {
                            let flag_value_secondary: bool = as_bool(value)?;
                            let _: bool = node_style.get_markdown_selectable().set_if_changed(flag_value_secondary);
                            Ok(Value::Bool(flag_value_secondary))
                        }
                        "markdown.lang_tab" => {
                            let idx: usize = as_usize(value)?.min(3);
                            let _: bool = node_style.get_markdown_lang_tab().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "charts.category_idx" => {
                            let idx: usize = as_usize(value)?.min(5);
                            let _: bool = node_style.get_charts_category_idx().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "lab.rtl" => {
                            let flag_value_next: bool = as_bool(value)?;
                            let _: bool = node_style.get_lab_rtl_mode().set_if_changed(flag_value_next);
                            Ok(Value::Bool(flag_value_next))
                        }
                        "lab.block_scroll_chain" => {
                            let flag_value_alt: bool = as_bool(value)?;
                            let _: bool = node_style.get_lab_block_scroll_chain().set_if_changed(flag_value_alt);
                            Ok(Value::Bool(flag_value_alt))
                        }
                        "lab.stop_click_bubble" => {
                            let flag_value_inner: bool = as_bool(value)?;
                            let _: bool = node_style.get_lab_stop_click_bubble().set_if_changed(flag_value_inner);
                            Ok(Value::Bool(flag_value_inner))
                        }
                        "overlays.modal_open" => {
                            let flag_value_local: bool = as_bool(value)?;
                            let _: bool = node_style.get_modal_open().set_if_changed(flag_value_local);
                            Ok(Value::Bool(flag_value_local))
                        }
                        "overlays.drawer_open" => {
                            let flag_value_cur: bool = as_bool(value)?;
                            let _: bool = node_style.get_drawer_open().set_if_changed(flag_value_cur);
                            Ok(Value::Bool(flag_value_cur))
                        }
                        "overlays.sheet_open" => {
                            let flag_value_slot: bool = as_bool(value)?;
                            let _: bool = node_style.get_sheet_open().set_if_changed(flag_value_slot);
                            Ok(Value::Bool(flag_value_slot))
                        }
                        "overlays.popover_open" => {
                            let flag_value_2: bool = as_bool(value)?;
                            let _: bool = node_style.get_popover_open().set_if_changed(flag_value_2);
                            Ok(Value::Bool(flag_value_2))
                        }
                        "overlays.toast_visible" => {
                            let flag_value_3: bool = as_bool(value)?;
                            let _: bool = node_style.get_toast_visible().set_if_changed(flag_value_3);
                            Ok(Value::Bool(flag_value_3))
                        }
                        "overlays.loading_active" => {
                            let flag_value_4: bool = as_bool(value)?;
                            let _: bool = node_style.get_loading_active().set_if_changed(flag_value_4);
                            Ok(Value::Bool(flag_value_4))
                        }
                        "water.fill_pct" => {
                            let pct: f32 = parse_float(value)?.clamp(25.0, 80.0);
                            let _: bool = node_style.get_water_fill_pct().set_if_changed(pct);
                            Ok(Value::from(pct))
                        }
                        "water.viscosity_idx" => {
                            let idx: usize = as_usize(value)?.min(2);
                            let _: bool = node_style.get_water_viscosity_idx().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "water.buoyant_enabled" => {
                            let flag_value_5: bool = as_bool(value)?;
                            let _: bool = node_style.get_water_buoyant_enabled().set_if_changed(flag_value_5);
                            Ok(Value::Bool(flag_value_5))
                        }
                        "engine3d.preset_idx" => {
                            let idx: usize = as_usize(value)?.min(4);
                            let _: bool = node_style.get_engine3d_preset_idx().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "engine3d.rt_idx" => {
                            let idx: usize = as_usize(value)?.min(3);
                            let _: bool = node_style.get_engine3d_rt_idx().set_if_changed(idx);
                            Ok(Value::from(idx as u64))
                        }
                        "engine3d.res_scale" => {
                            let scale: f32 = parse_float(value)?.clamp(40.0, 125.0);
                            let _: bool = node_style.get_engine3d_res_scale().set_if_changed(scale);
                            Ok(Value::from(scale))
                        }
                        "engine3d.time_of_day" => {
                            let tod: f32 = parse_float(value)?.clamp(6.0, 23.0);
                            let _: bool = node_style.get_engine3d_time_of_day().set_if_changed(tod);
                            Ok(Value::from(tod))
                        }
                        "engine3d.camera_mode" => {
                            let mode: u8 = (as_usize(value)? as u8).min(10);
                            let _: bool = node_style.get_engine3d_camera_mode().set_if_changed(mode);
                            Ok(Value::from(mode))
                        }
                        "reset_defaults" => {
                            let flag_value_6: bool = as_bool(value)?;
                            if flag_value_6 {
                                node_style.reset_preferences_to_defaults();
                            }
                            Ok(Value::Bool(flag_value_6))
                        }
                        other => Err(format!("Unknown showcase config key: {other}")),
                    }
                }
            })
            .on_get_config({
                let active_style: ShowcaseState = self.clone();
                move |_keys: &[String]| {
                    let mode_str: &str = if active_style.get_theme().get_mode().get_untracked()
                        == ThemeMode::Dark
                    {
                        THEME_MODE_DARK
                    } else {
                        THEME_MODE_LIGHT
                    };
                    let mut parts: Vec<String> = vec![
                        format!("\"route\":{:?}", active_style.get_route().get_untracked()),
                        format!(
                            "\"theme.scheme\":{:?}",
                            active_style.get_theme().get_scheme().get_untracked().as_str()
                        ),
                        format!("\"theme.mode\":{:?}", mode_str),
                        format!(
                            "\"shell.auto_hide_chrome\":{}",
                            active_style.get_auto_hide_chrome().get_untracked()
                        ),
                        format!(
                            "\"shell.show_fps_hud\":{}",
                            active_style.get_show_fps_hud().get_untracked()
                        ),
                        format!(
                            "\"shell.swipe_routing\":{}",
                            active_style.get_swipe_routing().get_untracked()
                        ),
                        format!(
                            "\"shell.reduced_motion\":{}",
                            active_style.get_reduced_motion().get_untracked()
                        ),
                        format!(
                            "\"shell.cmd_palette_open\":{}",
                            active_style.get_cmd_palette_open().get_untracked()
                        ),
                        format!(
                            "\"render.adaptive_auto_switch\":{}",
                            active_style.get_adaptive_auto_switch().get_untracked()
                        ),
                    ];
                    if let Some(rw) = active_style.get_render_window_signals().get() {
                        parts.push(format!(
                            "\"render.mode_index\":{}",
                            rw.get_render_mode_index().get_untracked()
                        ));
                        parts.push(format!(
                            "\"window.fullscreen\":{}",
                            rw.get_fullscreen().get_untracked()
                        ));
                        parts.push(format!(
                            "\"window.demo_fps_cap_index\":{}",
                            rw.get_demo_fps_cap_index().get_untracked()
                        ));
                    }
                    if let Some(md) = active_style.get_markdown_signals().get() {
                        parts.push(format!(
                            "\"markdown.selectable\":{}",
                            md.get_markdown_selectable().get_untracked()
                        ));
                        parts.push(format!(
                            "\"markdown.lang_tab\":{}",
                            md.get_markdown_lang_tab().get_untracked()
                        ));
                    }
                    if let Some(ch) = active_style.get_charts_signals().get() {
                        parts.push(format!(
                            "\"charts.category_idx\":{}",
                            ch.get_charts_category_idx().get_untracked()
                        ));
                    }
                    if let Some(lab) = active_style.get_lab_signals().get() {
                        parts.push(format!(
                            "\"lab.rtl\":{}",
                            lab.get_lab_rtl_mode().get_untracked()
                        ));
                        parts.push(format!(
                            "\"lab.block_scroll_chain\":{}",
                            lab.get_lab_block_scroll_chain().get_untracked()
                        ));
                        parts.push(format!(
                            "\"lab.stop_click_bubble\":{}",
                            lab.get_lab_stop_click_bubble().get_untracked()
                        ));
                    }
                    if let Some(overflow_mode) = active_style.get_overlays_signals().get() {
                        parts.push(format!(
                            "\"overlays.modal_open\":{}",
                            overflow_mode.get_modal_open().get_untracked()
                        ));
                        parts.push(format!(
                            "\"overlays.drawer_open\":{}",
                            overflow_mode.get_drawer_open().get_untracked()
                        ));
                        parts.push(format!(
                            "\"overlays.sheet_open\":{}",
                            overflow_mode.get_sheet_open().get_untracked()
                        ));
                    }
                    if let Some(width_val) = active_style.get_water_signals().get() {
                        parts.push(format!(
                            "\"water.fill_pct\":{:.1}",
                            width_val.get_fill_pct().get_untracked()
                        ));
                        parts.push(format!(
                            "\"water.viscosity_idx\":{}",
                            width_val.get_viscosity_idx().get_untracked()
                        ));
                        parts.push(format!(
                            "\"water.buoyant_enabled\":{}",
                            width_val.get_buoyant_enabled().get_untracked()
                        ));
                    }
                    if let Some(e3d) = active_style.get_engine3d_signals().get() {
                        parts.push(format!(
                            "\"engine3d.preset_idx\":{}",
                            e3d.get_engine3d_preset_idx().get_untracked()
                        ));
                        parts.push(format!(
                            "\"engine3d.rt_idx\":{}",
                            e3d.get_engine3d_rt_idx().get_untracked()
                        ));
                        parts.push(format!(
                            "\"engine3d.res_scale\":{:.1}",
                            e3d.get_engine3d_res_scale().get_untracked()
                        ));
                        parts.push(format!(
                            "\"engine3d.time_of_day\":{:.2}",
                            e3d.get_engine3d_time_of_day().get_untracked()
                        ));
                        parts.push(format!(
                            "\"engine3d.camera_mode\":{}",
                            e3d.get_engine3d_camera_mode().get_untracked()
                        ));
                    }
                    AiSchemaProtocol::parse_json_value(&format!("{{{}}}", parts.join(",")))
                }
            })
    }

    /// Returns the categorized sidebar navigation items grouped in Linear/Vercel/shadcn hierarchy.
    ///
    /// # Returns
    ///
    /// - `Vec<EuvNavItem>` - Categorized list of showcase routes.
    #[must_use]
    pub fn nav_items() -> Vec<EuvNavItem> {
        SHOWCASE_ROUTES
            .iter()
            .map(|spec: &ShowcaseRouteSpec| {
                EuvNavItem::new(spec.get_path().to_string(), spec.get_label().to_string())
                    .section(spec.get_section())
            })
            .collect()
    }

    /// Resolves the currently selected component-scoped demo `RenderMode` from `render_mode_index`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - State reference.
    ///
    /// # Returns
    ///
    /// - `RenderMode` - Component-scoped demo render pipeline mode.
    #[must_use]
    pub fn selected_render_mode(&self) -> RenderMode {
        match self.get_render_mode_index().get_untracked() {
            1 => RenderMode::Software,
            2 => RenderMode::Hardware,
            3 => RenderMode::Hybrid,
            _ => RenderMode::Auto,
        }
    }

    /// Resolves the currently selected component-scoped demo FPS cap from `demo_fps_cap_index`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - State reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Demo card FPS target (`None` = Native Uncapped).
    #[must_use]
    pub fn selected_demo_fps_cap(&self) -> Option<u32> {
        match self.get_demo_fps_cap_index().get_untracked() {
            1 => Some(30),
            2 => Some(60),
            3 => Some(120),
            4 => Some(144),
            5 => Some(240),
            6 => Some(360),
            _ => None,
        }
    }

    /// Cycles to the next `DesignScheme` in `DesignScheme::all()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - State reference.
    pub fn next_scheme(&self) {
        let all: [DesignScheme; 17] = DesignScheme::all();
        let current: DesignScheme = self.get_theme().get_scheme().get_untracked();
        let pos: usize = all
            .iter()
            .position(|source_val: &DesignScheme| *source_val == current)
            .unwrap_or(0);
        let next: DesignScheme = all[(pos + 1) % all.len()];
        let _: bool = self.get_theme().get_scheme().set_if_changed(next);
    }

    /// Toggles between explicit light and dark theme modes, overriding `System` follow mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - State reference.
    pub fn toggle_theme_mode(&self) {
        self.get_theme().toggle_mode();
    }

    /// Resolves the recorded primary viewport node for a game-like route.
    ///
    /// # Arguments
    ///
    /// - `&str` - Route path to resolve.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Recorded viewport node when present.
    pub(crate) fn primary_game_viewport(&self, route: &str) -> Option<NodeId> {
        if let Ok(items) = self.get_primary_game_viewports().try_borrow() {
            items
                .iter()
                .find(|(candidate, _): &&(&'static str, NodeId)| *candidate == route)
                .map(|(_, node_id): &(&'static str, NodeId)| *node_id)
        } else {
            None
        }
    }

    /// Records the primary interactive viewport node for a game-like showcase route.
    ///
    /// # Arguments
    ///
    /// - `&'static str` - Route path owning the viewport.
    /// - `NodeId` - Mounted interactive canvas node.
    pub(crate) fn record_primary_game_viewport(&self, route: &'static str, node: NodeId) {
        if let Ok(mut items) = self.get_primary_game_viewports().try_borrow_mut() {
            if let Some((_, slot)) = items
                .iter_mut()
                .find(|(candidate, _): &&mut (&'static str, NodeId)| *candidate == route)
            {
                *slot = node;
            } else {
                items.push((route, node));
            }
        }
    }

    /// Records an accessible canvas by label, preferring a visible inline or fullscreen surface.
    ///
    /// # Arguments
    ///
    /// - `&'static str` - Route path owning the viewport.
    /// - `&str` - Accessible canvas label to resolve.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a matching canvas was found and recorded.
    pub(crate) fn record_visible_game_viewport(&self, route: &'static str, label: &str) -> bool {
        let ctx: Context = Context::current();
        let target: Option<NodeId> = ctx.get_scene().with_read(
            |tree: &SceneTree| {
                let mut first_any: Option<NodeId> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let node_id: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let matches_label: bool = node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_label() == label);
                    if !matches_label || !matches!(node.get_kind(), NodeKind::Canvas(_)) {
                        continue;
                    }
                    if first_any.is_none() {
                        first_any = Some(node_id);
                    }
                    if tree.is_node_visible(node_id) {
                        return Some(node_id);
                    }
                }
                first_any
            },
            None,
        );
        if let Some(node_id) = target {
            self.record_primary_game_viewport(route, node_id);
            true
        } else {
            false
        }
    }

    /// Focuses a route's recorded primary viewport unless an Input was explicitly clicked.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active route path.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether viewport focus was applied.
    pub(crate) fn focus_primary_game_viewport(&self, route: &str) -> bool {
        let ctx: Context = Context::current();
        self.focus_primary_game_viewport_with_context(route, &ctx)
    }

    /// Focuses a route's recorded primary viewport in an explicit scene context.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active route path.
    /// - `&Context` - Scene context that must receive focus.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether viewport focus was applied.
    pub(crate) fn focus_primary_game_viewport_with_context(
        &self,
        route: &str,
        ctx: &Context,
    ) -> bool {
        if self.get_input_focus_opt_out().get() {
            return false;
        }
        let target: Option<NodeId> = self.primary_game_viewport(route);
        let Some(node_id): Option<NodeId> = target else {
            return false;
        };
        let (should_focus, callbacks): (bool, Vec<(EventHandler, Event)>) =
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let focused_input: bool = tree
                        .get_focus()
                        .focused_node()
                        .and_then(|focused_id: NodeId| tree.get_node(focused_id))
                        .is_some_and(|node: &SceneNode| {
                            matches!(node.get_kind(), NodeKind::Input(_))
                        });
                    if focused_input || tree.get_node(node_id).is_none() {
                        return (false, Vec::new());
                    }
                    (true, tree.update_focus(Some(node_id)))
                },
                (false, Vec::new()),
            );
        if !should_focus {
            return false;
        }
        for (callback, event) in callbacks {
            if let Ok(mut handler_fn) = callback.try_borrow_mut() {
                handler_fn(&event);
            }
        }
        self.get_input_focus_opt_out().set(false);
        true
    }

    /// Snapshots active running/playing state across all 15 showcase pages and freezes 2D/3D engines and media players for background.
    ///
    /// # Arguments
    ///
    /// - `&Self` - State reference.
    pub fn freeze_for_background(&self) {
        if self.get_bg_frozen().get_untracked() {
            return;
        }
        let game2d_running: bool = !self.get_game_host().is_paused();
        self.get_bg_snap_game2d_running().set(game2d_running);
        self.get_game_host().freeze();
        let game3d_running: bool = !self.get_game3d_host().is_paused();
        self.get_bg_snap_game3d_running().set(game3d_running);
        self.get_game3d_host().freeze();
        if let Some(e3d) = self.get_engine3d_signals().get() {
            let _: bool = e3d.get_engine3d_touch_boost().set_if_changed(false);
            let _: bool = e3d.get_engine3d_touch_drift().set_if_changed(false);
        }
        let water_running: bool = !self.get_water_host().is_paused();
        self.get_bg_snap_water_running().set(water_running);
        self.get_water_host().freeze();
        self.get_game_audio().silence_and_pause();
        let blender_running: bool = !self.get_blender_host().is_paused();
        self.get_bg_snap_blender_running().set(blender_running);
        self.get_blender_host().freeze();
        if self.get_media_loaded().get() {
            let gif_playing: bool = self.get_media_gif().get_untracked().get_playing();
            self.get_bg_snap_gif_playing().set(gif_playing);
            if gif_playing {
                let _: bool = {
                    if let Some(mut updated_value) = (self.get_media_gif()).try_get_untracked() {
                        {
                            let gif: &mut GifAnimation = &mut updated_value;
                            gif.set_playing(false);
                        }
                        (self.get_media_gif()).set(updated_value)
                    } else {
                        false
                    }
                };
            }
            let live_playing: bool = self.get_media_live().get_untracked().get_active_motion();
            self.get_bg_snap_live_playing().set(live_playing);
            if live_playing {
                let _: bool = {
                    if let Some(mut updated_value) = (self.get_media_live()).try_get_untracked() {
                        {
                            let live: &mut LivePhotoAsset = &mut updated_value;
                            live.set_motion_playing(false);
                        }
                        (self.get_media_live()).set(updated_value)
                    } else {
                        false
                    }
                };
            }
            let video_playing: bool =
                self.get_media_video().get_untracked().get_state() == PlaybackState::Playing;
            self.get_bg_snap_video_playing().set(video_playing);
            if video_playing {
                let _: bool = {
                    if let Some(mut updated_value) = (self.get_media_video()).try_get_untracked() {
                        {
                            let video: &mut VideoTrack = &mut updated_value;
                            video.set_state(PlaybackState::Paused);
                        }
                        (self.get_media_video()).set(updated_value)
                    } else {
                        false
                    }
                };
            }
            let audio_playing: bool =
                self.get_media_audio().get_untracked().get_state() == PlaybackState::Playing;
            self.get_bg_snap_audio_playing().set(audio_playing);
            if audio_playing {
                let _: bool = {
                    if let Some(mut updated_value) = (self.get_media_audio()).try_get_untracked() {
                        {
                            let audio: &mut AudioTrack = &mut updated_value;
                            audio.set_state(PlaybackState::Paused);
                        }
                        (self.get_media_audio()).set(updated_value)
                    } else {
                        false
                    }
                };
            }
        }
        if let Ok(mut ctrl) = self.get_release_updater().try_borrow_mut() {
            ctrl.on_background();
        }
        let _: bool = self.get_bg_frozen().set_if_changed(true);
        let _: bool = {
            if let Some(mut updated_value) = (self.get_bg_freeze_count()).try_get_untracked() {
                {
                    let count: &mut u32 = &mut updated_value;
                    *count = count.saturating_add(1);
                }
                (self.get_bg_freeze_count()).set(updated_value)
            } else {
                false
            }
        };
    }

    /// Restores the exact pre-background running/playing flags across all showcase game hosts and media players on foreground return.
    ///
    /// # Arguments
    ///
    /// - `&Self` - State reference.
    pub fn restore_from_foreground(&self) {
        if !self.get_bg_frozen().get_untracked() {
            return;
        }
        let active_route: String = self.get_route().get_untracked();
        if self.get_bg_snap_game2d_running().replace(false) && active_route == ROUTE_GAME {
            self.get_game_host().resume_clean();
        }
        if self.get_bg_snap_game3d_running().replace(false) && active_route == ROUTE_GAME_3D {
            self.get_game3d_host().resume_clean();
        }
        if self.get_bg_snap_water_running().replace(false) && active_route == ROUTE_WATER {
            self.get_water_host().resume_clean();
        }
        if active_route == ROUTE_GAME
            || active_route == ROUTE_GAME_3D
            || active_route == ROUTE_WATER
        {
            self.get_game_audio().resume();
        }
        if self.get_bg_snap_blender_running().replace(false) && active_route == ROUTE_BLENDER {
            self.get_blender_host().resume_clean();
        }
        if self.get_bg_snap_gif_playing().replace(false) {
            let _: bool = {
                if let Some(mut updated_value) = (self.get_media_gif()).try_get_untracked() {
                    {
                        let gif: &mut GifAnimation = &mut updated_value;
                        gif.set_playing(true);
                    }
                    (self.get_media_gif()).set(updated_value)
                } else {
                    false
                }
            };
        }
        if self.get_bg_snap_live_playing().replace(false) {
            let _: bool = {
                if let Some(mut updated_value) = (self.get_media_live()).try_get_untracked() {
                    {
                        let live: &mut LivePhotoAsset = &mut updated_value;
                        live.set_motion_playing(true);
                    }
                    (self.get_media_live()).set(updated_value)
                } else {
                    false
                }
            };
        }
        if self.get_bg_snap_video_playing().replace(false) {
            let _: bool = {
                if let Some(mut updated_value) = (self.get_media_video()).try_get_untracked() {
                    {
                        let video: &mut VideoTrack = &mut updated_value;
                        video.set_state(PlaybackState::Playing);
                    }
                    (self.get_media_video()).set(updated_value)
                } else {
                    false
                }
            };
        }
        if self.get_bg_snap_audio_playing().replace(false) {
            let _: bool = {
                if let Some(mut updated_value) = (self.get_media_audio()).try_get_untracked() {
                    {
                        let audio: &mut AudioTrack = &mut updated_value;
                        audio.set_state(PlaybackState::Playing);
                    }
                    (self.get_media_audio()).set(updated_value)
                } else {
                    false
                }
            };
        }
        if let Ok(mut ctrl) = self.get_release_updater().try_borrow_mut()
            && let Some(snap) = ctrl.on_foreground()
        {
            let _: bool = self.get_release_update_snapshot().set(snap);
            Context::notify_frame_needed();
        }
        let _: bool = self.get_bg_frozen().set_if_changed(false);
        let _: bool = {
            if let Some(mut updated_value) = (self.get_bg_restore_count()).try_get_untracked() {
                {
                    let count: &mut u32 = &mut updated_value;
                    *count = count.saturating_add(1);
                }
                (self.get_bg_restore_count()).set(updated_value)
            } else {
                false
            }
        };
    }
}

/// Default `ShowcaseState` using a fresh `DynamicUpdateHub` and synchronous lazy route hydration.
impl Default for ShowcaseState {
    /// Creates a default `ShowcaseState`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized state.
    fn default() -> Self {
        Self::new_with_hub(DynamicUpdateHub::default(), false)
    }
}

/// Arena setup and gameplay helper methods for `DemoPhysicsScene`.
impl DemoPhysicsScene {
    /// Creates an empty zero-allocation 2D arena placeholder that hydrates lazily on first active tick or render.
    ///
    /// # Returns
    ///
    /// - `Self` - Uninitialized lazy arena placeholder.
    #[must_use]
    pub fn create_lazy_arena() -> Self {
        Self::create_lazy_arena_with_fullscreen(Rc::new(Cell::new(None)))
    }

    /// Creates an empty zero-allocation 2D arena placeholder bound to a shared fullscreen toggle signal cell.
    ///
    /// # Arguments
    ///
    /// - `Rc<Cell<Option<Signal<bool>>>>` - Shared lazy fullscreen toggle signal cell.
    ///
    /// # Returns
    ///
    /// - `Self` - Uninitialized lazy arena placeholder.
    #[must_use]
    pub(crate) fn create_lazy_arena_with_fullscreen(
        fullscreen_open_cell: Rc<Cell<Option<Signal<bool>>>>,
    ) -> Self {
        Self {
            world: GameWorld::default(),
            physics: PhysicsWorld2D::default(),
            camera: Camera2D::default(),
            particles: ParticleSystem::default(),
            tilemap: TileMap::empty(0, 0, 48.0),
            actions: ActionMap::default(),
            audio: AudioBus::default(),
            game_audio: GameAudioSession::new(),
            combo_streak: 0,
            player_id: EntityId::default(),
            fire_cooldown: 0.0,
            dash_cooldown: 0.0,
            score: 0,
            wave: 1,
            show_colliders: false,
            paused: false,
            smoothed_fps: 0.0,
            fps_window_secs: 0.0,
            fps_window_frames: 0,
            fps_wake_discarded: false,
            ticks: 0,
            viewport_size: Size::new(820.0, 340.0),
            initialized: false,
            snapshots: DoubleBufferedSnapshot::new(World2DSnapshot::default()),
            to_despawn_scratch: Vec::new(),
            last_sampled_tick: u64::MAX,
            last_sampled_alpha_milli: i32::MIN,
            cached_interp: None,
            shockwaves: [(0.0, 0.0, 0.0, 0.0); 16],
            fullscreen_open_cell,
            playability_stats: Rc::new(Cell::new(Game2dPlayabilityStats::default())),
            pointer_state: Rc::new(Cell::new(Game2dPointerState::default())),
        }
    }

    /// Hydrates the full 2D arena tilemap, entities, and particle pool once on first active simulation or render.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena scene.
    fn ensure_initialized(&mut self) {
        if self.get_initialized() {
            return;
        }
        let fs_cell: Rc<Cell<Option<Signal<bool>>>> = self.get_fullscreen_open_cell().clone();
        let audio_session: GameAudioSession = self.get_game_audio().clone();
        let mut hydrated: Self = Self::create_arena();
        hydrated.set_fullscreen_open_cell(fs_cell);
        hydrated.set_game_audio(audio_session);
        *self = hydrated;
    }

    /// Mirrors current arena pose and lifecycle state into the zero-allocation playability cell.
    fn sync_playability_stats(&self) {
        let mut stats: Game2dPlayabilityStats = self.get_playability_stats().get();
        let ticks: u64 = self.get_ticks();
        let paused: bool = self.get_paused();
        stats.set_ticks(ticks);
        stats.set_paused(paused);
        if let Some(player) = self.get_world().get_entity(self.get_player_id()) {
            let position: Point = player.get_transform().get_position();
            let aim_rad: f32 = player.get_transform().get_rotation_rad();
            stats.set_player_x(position.get_x());
            stats.set_player_y(position.get_y());
            stats.set_aim_rad(aim_rad);
        }
        self.get_playability_stats().set(stats);
    }

    /// Resets the 2D physics arena back to wave 1, score 0, centered player ship, and unpaused state while preserving fullscreen portal wiring.
    pub fn reset_arena(&mut self) {
        let fs_cell: Rc<Cell<Option<Signal<bool>>>> = self.get_fullscreen_open_cell().clone();
        let audio_session: GameAudioSession = self.get_game_audio().clone();
        let vp_size: Size = self.get_viewport_size();
        let stats_cell: Rc<Cell<Game2dPlayabilityStats>> = self.get_playability_stats().clone();
        let pointer_cell: Rc<Cell<Game2dPointerState>> = self.get_pointer_state().clone();
        let mut stats: Game2dPlayabilityStats = stats_cell.get();
        let reset_count: u64 = stats.get_reset_count().saturating_add(1);
        let fire_count: u64 = stats.get_fire_count();
        let dash_count: u64 = stats.get_dash_count();
        let pause_transitions: u64 = stats.get_pause_transitions();
        let mut fresh: Self = Self::create_arena();
        fresh.set_fullscreen_open_cell(fs_cell);
        fresh.set_game_audio(audio_session);
        fresh.set_viewport_size(vp_size);
        fresh.set_playability_stats(stats_cell);
        fresh.set_pointer_state(pointer_cell);
        stats = Game2dPlayabilityStats {
            reset_count,
            fire_count,
            dash_count,
            pause_transitions,
            ..Game2dPlayabilityStats::default()
        };
        fresh.get_playability_stats().set(stats);
        *self = fresh;
    }

    /// Builds a playable 1280x720 tiled neon arena with player ship, obstacles, and initial enemy wave.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized playable arena scene.
    #[must_use]
    pub fn create_arena() -> Self {
        let mut tilemap: TileMap = TileMap::empty(24, 14, 48.0);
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
        for row in 0..tilemap.get_rows() {
            for col in 0..tilemap.get_columns() {
                let is_border: bool = row == 0
                    || col == 0
                    || row + 1 == tilemap.get_rows()
                    || col + 1 == tilemap.get_columns();
                let tid: u16 = if is_border {
                    wall_tile
                } else if (row + col) % 2 == 0 {
                    floor_a
                } else {
                    floor_b
                };
                tilemap.set_tile(col, row, tid);
            }
        }
        let world_rect: Rect = tilemap.world_bounds();
        let inner_arena: Rect = Rect::new(
            78.0,
            78.0,
            (world_rect.get_width() - 156.0).max(200.0),
            (world_rect.get_height() - 156.0).max(200.0),
        );
        let mut world: GameWorld = GameWorld::with_capacity(512);
        let center: Point = Point::new(world_rect.get_width() * 0.5, world_rect.get_height() * 0.5);
        let player_id: EntityId = world.spawn(EntityTag::Player, center);
        if let Some(player) = world.get_entity_mut(player_id) {
            player.set_body(Some(RigidBody2D::dynamic(1.0, 0.4, 3.2)));
            player.set_collider(Some(Collider2D::circle(
                14.0,
                COLLISION_LAYER_PLAYER,
                COLLISION_MASK_PLAYER_DEFAULT,
                false,
            )));
            player.set_sprite(Some(Sprite2D::new(
                EntityVisualShape::Triangle,
                Size::new(30.0, 26.0),
                Color::hex(0x38BDF8),
                Color::hex(0xE0F2FE),
                10,
                0.0,
                true,
            )));
        }
        let pillars: [(f32, f32); 4] = [
            (368.0, 224.0),
            (784.0, 224.0),
            (368.0, 448.0),
            (784.0, 448.0),
        ];
        for (px, py) in pillars.into_iter() {
            let pid: EntityId = world.spawn(EntityTag::Obstacle, Point::new(px, py));
            if let Some(obs) = world.get_entity_mut(pid) {
                obs.set_body(Some(RigidBody2D::static_body(0.85)));
                obs.set_collider(Some(Collider2D::axis_aligned_box(
                    52.0,
                    52.0,
                    COLLISION_LAYER_WORLD,
                    COLLISION_LAYER_ALL,
                    false,
                )));
                obs.set_sprite(Some(Sprite2D::new(
                    EntityVisualShape::Rect,
                    Size::new(52.0, 52.0),
                    Color::hex(0x1E293B),
                    Color::hex(0x6366F1),
                    2,
                    8.0,
                    true,
                )));
            }
        }
        let bumper_specs: [(f32, f32, f32, f32); 4] = [
            (464.0, 266.0, 58.0, -44.0),
            (688.0, 266.0, -52.0, 48.0),
            (464.0, 406.0, 46.0, 54.0),
            (688.0, 406.0, -60.0, -38.0),
        ];
        for (bx, by, bvx, bvy) in bumper_specs.into_iter() {
            let bid: EntityId = world.spawn(EntityTag::Pickup, Point::new(bx, by));
            if let Some(orb) = world.get_entity_mut(bid) {
                orb.set_velocity(Velocity2D::new(bvx, bvy, 2.2));
                orb.set_body(Some(RigidBody2D::dynamic(0.9, 0.98, 0.02)));
                orb.set_collider(Some(Collider2D::circle(
                    11.0,
                    COLLISION_LAYER_ENEMY,
                    COLLISION_LAYER_ALL,
                    false,
                )));
                orb.set_sprite(Some(Sprite2D::new(
                    EntityVisualShape::Circle,
                    Size::new(22.0, 22.0),
                    Color::hex(0xA855F7),
                    Color::hex(0xE9D5FF),
                    5,
                    0.0,
                    true,
                )));
            }
        }
        let mut phys_cfg: PhysicsConfig = PhysicsConfig::default();
        phys_cfg.set_arena_bounds(Some(inner_arena));
        let mut camera: Camera2D = Camera2D::at(center, 1.0);
        camera.set_world_bounds(Some(world_rect));
        let mut actions: ActionMap = ActionMap::default();
        actions.get_mut_button_bindings().clear();
        let mut scene: Self = Self {
            world,
            physics: PhysicsWorld2D::with_config(phys_cfg),
            camera,
            particles: ParticleSystem::with_capacity(4096),
            tilemap,
            actions,
            audio: AudioBus::default(),
            game_audio: GameAudioSession::new(),
            combo_streak: 0,
            player_id,
            fire_cooldown: 0.0,
            dash_cooldown: 0.0,
            score: 0,
            wave: 1,
            show_colliders: false,
            paused: false,
            smoothed_fps: 0.0,
            fps_window_secs: 0.0,
            fps_window_frames: 0,
            fps_wake_discarded: false,
            ticks: 0,
            viewport_size: Size::new(820.0, 340.0),
            initialized: true,
            snapshots: DoubleBufferedSnapshot::new(World2DSnapshot::default()),
            to_despawn_scratch: Vec::with_capacity(64),
            last_sampled_tick: u64::MAX,
            last_sampled_alpha_milli: i32::MIN,
            cached_interp: None,
            shockwaves: [(0.0, 0.0, 0.0, 0.0); 16],
            fullscreen_open_cell: Rc::new(Cell::new(None)),
            playability_stats: Rc::new(Cell::new(Game2dPlayabilityStats::default())),
            pointer_state: Rc::new(Cell::new(Game2dPointerState::default())),
        };
        scene.spawn_enemy_wave(8);
        let mut boot_glow: ParticleEmitterConfig = ParticleEmitterConfig::default();
        boot_glow
            .set_min_speed(18.0)
            .set_max_speed(72.0)
            .set_min_life(0.65)
            .set_max_life(1.45)
            .set_start_size(3.4)
            .set_start_color(Color::hex(0x38BDF8))
            .set_end_color(Color::rgba(168, 85, 247, 0));
        scene.get_mut_particles().emit_burst(center, 48, boot_glow);
        scene.push_shockwave(center, 14.0);
        let initial_snap: World2DSnapshot =
            World2DSnapshot::capture(scene.get_world(), scene.get_camera(), true, Vec::new());
        scene.set_snapshots(DoubleBufferedSnapshot::new(initial_snap));
        scene
    }

    /// Registers an expanding radial neon shockwave ring at world position `origin` using the fixed-capacity ring pool.
    ///
    /// # Arguments
    ///
    /// - `Point` - World-space center of the shockwave ring.
    /// - `f32` - Initial ring radius in world pixels.
    fn push_shockwave(&mut self, origin: Point, initial_radius: f32) {
        let Self { shockwaves, .. } = self;
        let mut target_slot: usize = 0;
        let mut lowest_life: f32 = f32::INFINITY;
        for (slot_idx, slot) in shockwaves.iter().enumerate() {
            if slot.3 <= 0.001 {
                target_slot = slot_idx;
                break;
            }
            if slot.3 < lowest_life {
                lowest_life = slot.3;
                target_slot = slot_idx;
            }
        }
        shockwaves[target_slot] = (origin.get_x(), origin.get_y(), initial_radius, 1.0);
    }

    /// Rotates a local offset `(local_x, local_y)` by `(cos_a, sin_a)` around screen `center`.
    ///
    /// # Arguments
    ///
    /// - `Point` - Screen-space center point.
    /// - `(f32, f32)` - Local offset `(local_x, local_y)` in screen pixels.
    /// - `(f32, f32)` - Precomputed `(cos_angle, sin_angle)`.
    ///
    /// # Returns
    ///
    /// - `Point` - Rotated screen-space point.
    #[must_use]
    fn rotate_screen_offset(center: Point, offset: (f32, f32), cs: (f32, f32)) -> Point {
        let (ox, oy): (f32, f32) = offset;
        let (ca, sa): (f32, f32) = cs;
        Point::new(
            center.get_x() + ox * ca - oy * sa,
            center.get_y() + ox * sa + oy * ca,
        )
    }

    /// Renders the illuminated sci-fi tactical deck grid, parallax starfield, radar rings, and neon perimeter walls.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active viewport draw surface.
    /// - `&Camera2D` - Interpolated arena camera.
    /// - `Size` - Viewport dimensions in logical pixels.
    /// - `f32` - Continuous arena clock in seconds for subtle pulsing energy conduits.
    fn render_tactical_arena_floor(
        &self,
        ctx: &mut GameRenderContext<'_>,
        cam: &Camera2D,
        size: Size,
        phase_secs: f32,
    ) {
        let world_rect: Rect = self.get_tilemap().world_bounds();
        let (cam_x, cam_y, zoom, half_w, half_h): (f32, f32, f32, f32, f32) =
            cam.projection_params(size);
        let vp_w: f32 = size.get_width();
        let vp_h: f32 = size.get_height();
        for star_idx in 0..28u32 {
            let hx: u32 = star_idx.wrapping_mul(73_856_093) ^ 0x5A17_9C3B;
            let hy: u32 = star_idx.wrapping_mul(19_349_663) ^ 0x3D91_4F27;
            let parallax: f32 = 0.22 + ((star_idx & 3) as f32) * 0.12;
            let raw_sx: f32 = ((hx & 0xFFFF) as f32 / 65535.0) * vp_w - cam_x * parallax * 0.25;
            let raw_sy: f32 = ((hy & 0xFFFF) as f32 / 65535.0) * vp_h - cam_y * parallax * 0.25;
            let sx: f32 = raw_sx.rem_euclid(vp_w.max(1.0));
            let sy: f32 = raw_sy.rem_euclid(vp_h.max(1.0));
            let star_rad: f32 = 0.9 + ((star_idx % 3) as f32) * 0.45;
            let twinkle: f32 = 0.55 + 0.45 * (phase_secs * 2.2 + (star_idx as f32)).sin();
            let star_alpha: u8 = ((38.0 + 48.0 * twinkle) as u8).min(110);
            let star_col: Color = if star_idx % 4 == 0 {
                Color::rgba(56, 189, 248, star_alpha)
            } else if star_idx % 4 == 1 {
                Color::rgba(168, 85, 247, star_alpha)
            } else {
                Color::rgba(203, 213, 225, star_alpha)
            };
            ctx.fill_circle(Point::new(sx, sy), star_rad, star_col);
        }
        let inner_x0: f32 = (48.0 - cam_x) * zoom + half_w;
        let inner_y0: f32 = (48.0 - cam_y) * zoom + half_h;
        let inner_w: f32 = (world_rect.get_width() - 96.0) * zoom;
        let inner_h: f32 = (world_rect.get_height() - 96.0) * zoom;
        ctx.fill_rounded_rect(
            Rect::new(inner_x0, inner_y0, inner_w, inner_h),
            Color::hex(0x060C1B),
            10.0 * zoom,
        );
        let center_pt: Point = Point::new(
            (world_rect.get_width() * 0.5 - cam_x) * zoom + half_w,
            (world_rect.get_height() * 0.5 - cam_y) * zoom + half_h,
        );
        let ring_unit_pts: &[(f32, f32); 32] = {
            static RING_LUT: OnceLock<[(f32, f32); 32]> = OnceLock::new();
            RING_LUT.get_or_init(|| {
                let mut table: [(f32, f32); 32] = [(1.0, 0.0); 32];
                let step_rad: f32 = (2.0 * PI) / 32.0;
                for (seg_idx, slot) in table.iter_mut().enumerate() {
                    let (sin_val, cos_val): (f32, f32) = ((seg_idx as f32) * step_rad).sin_cos();
                    *slot = (cos_val, sin_val);
                }
                table
            })
        };
        for &(ring_r_world, ring_col) in [
            (108.0_f32, Color::rgba(99, 102, 241, 44)),
            (196.0_f32, Color::rgba(56, 189, 248, 36)),
        ]
        .iter()
        {
            let ring_radius: f32 = ring_r_world * zoom;
            for seg_idx in 0..32usize {
                if seg_idx % 4 == 3 {
                    continue;
                }
                let (cos_start, sin_start): (f32, f32) = ring_unit_pts[seg_idx];
                let (cos_end, sin_end): (f32, f32) = ring_unit_pts[(seg_idx + 1) & 31];
                let start_pt: Point = Point::new(
                    center_pt.get_x() + cos_start * ring_radius,
                    center_pt.get_y() + sin_start * ring_radius,
                );
                let end_pt: Point = Point::new(
                    center_pt.get_x() + cos_end * ring_radius,
                    center_pt.get_y() + sin_end * ring_radius,
                );
                ctx.draw_line(start_pt, end_pt, 1.15, ring_col);
            }
        }
        let tick_in: f32 = 96.0 * zoom;
        let tick_out: f32 = 208.0 * zoom;
        for &(dx, dy) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter() {
            ctx.draw_line(
                Point::new(
                    center_pt.get_x() + dx * tick_in,
                    center_pt.get_y() + dy * tick_in,
                ),
                Point::new(
                    center_pt.get_x() + dx * tick_out,
                    center_pt.get_y() + dy * tick_out,
                ),
                1.0,
                Color::rgba(56, 189, 248, 30),
            );
        }
        let cols: usize = self.get_tilemap().get_columns();
        let rows: usize = self.get_tilemap().get_rows();
        let tile_sz: f32 = self.get_tilemap().get_tile_size();
        for col in 1..cols {
            let wx: f32 = (col as f32) * tile_sz;
            let sx: f32 = (wx - cam_x) * zoom + half_w;
            if sx < -2.0 || sx > vp_w + 2.0 {
                continue;
            }
            let major: bool = col % 2 == 0;
            let line_col: Color = if major {
                Color::rgba(56, 189, 248, 28)
            } else {
                Color::rgba(30, 58, 138, 22)
            };
            ctx.draw_line(
                Point::new(sx, inner_y0.max(0.0)),
                Point::new(sx, (inner_y0 + inner_h).min(vp_h)),
                if major { 1.1 } else { 0.8 },
                line_col,
            );
        }
        for row in 1..rows {
            let wy: f32 = (row as f32) * tile_sz;
            let sy: f32 = (wy - cam_y) * zoom + half_h;
            if sy < -2.0 || sy > vp_h + 2.0 {
                continue;
            }
            let major: bool = row % 2 == 0;
            let line_col: Color = if major {
                Color::rgba(56, 189, 248, 28)
            } else {
                Color::rgba(30, 58, 138, 22)
            };
            ctx.draw_line(
                Point::new(inner_x0.max(0.0), sy),
                Point::new((inner_x0 + inner_w).min(vp_w), sy),
                if major { 1.1 } else { 0.8 },
                line_col,
            );
        }
        let pulse: f32 = 0.72 + 0.28 * (phase_secs * 3.1).sin();
        let node_alpha: u8 = (62.0 * pulse) as u8;
        for row in (2..rows).step_by(2) {
            let sy: f32 = ((row as f32) * tile_sz - cam_y) * zoom + half_h;
            if sy < -4.0 || sy > vp_h + 4.0 {
                continue;
            }
            for col in (2..cols).step_by(2) {
                let sx: f32 = ((col as f32) * tile_sz - cam_x) * zoom + half_w;
                if sx < -4.0 || sx > vp_w + 4.0 {
                    continue;
                }
                ctx.fill_circle(
                    Point::new(sx, sy),
                    1.8 * zoom,
                    Color::rgba(56, 189, 248, node_alpha),
                );
            }
        }
        let wall_x0: f32 = SafeSync::clamp_f32(inner_x0, 2.0, vp_w - 4.0);
        let wall_y0: f32 = SafeSync::clamp_f32(inner_y0, 2.0, vp_h - 4.0);
        let wall_x1: f32 = SafeSync::clamp_f32(inner_x0 + inner_w, wall_x0 + 2.0, vp_w - 2.0);
        let wall_y1: f32 = SafeSync::clamp_f32(inner_y0 + inner_h, wall_y0 + 2.0, vp_h - 2.0);
        let wall_rect: Rect = Rect::new(wall_x0, wall_y0, wall_x1 - wall_x0, wall_y1 - wall_y0);
        let wall_radius: f32 = 10.0 * zoom;
        ctx.stroke_rounded_rect(
            wall_rect,
            5.0 * zoom,
            Color::rgba(56, 189, 248, 48),
            wall_radius,
        );
        ctx.stroke_rounded_rect(
            wall_rect,
            1.8 * zoom,
            Color::rgba(125, 211, 252, 225),
            wall_radius,
        );
    }

    /// Renders all live interpolated 2D arena entities with layered sci-fi silhouettes, dynamic light halos, engine plumes, and specular highlights.
    ///
    /// # Arguments
    ///
    /// - `&mut GameRenderContext<'_>` - Active viewport draw surface.
    /// - `&World2DSnapshot` - Interpolated snapshot containing live entity poses.
    /// - `Size` - Viewport dimensions in logical pixels.
    /// - `f32` - Continuous arena animation clock in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of visible entities drawn.
    fn render_layered_entities(
        &self,
        ctx: &mut GameRenderContext<'_>,
        snap: &World2DSnapshot,
        size: Size,
        phase_secs: f32,
    ) -> usize {
        let cam: Camera2D = snap.get_camera();
        let (cam_x, cam_y, zoom, half_w, half_h): (f32, f32, f32, f32, f32) =
            cam.projection_params(size);
        let vp_w: f32 = size.get_width();
        let vp_h: f32 = size.get_height();
        let world_ref: &GameWorld = self.get_world();
        let mut drawn: usize = 0;
        for pose in snap.get_entities().iter() {
            if !pose.get_alive() {
                continue;
            }
            let Some(ent) = world_ref.get_entity(pose.get_id()) else {
                continue;
            };
            let tr: EntityTransform = pose.get_transform();
            let pos: Point = tr.get_position();
            let center: Point = Point::new(
                (pos.get_x() - cam_x) * zoom + half_w,
                (pos.get_y() - cam_y) * zoom + half_h,
            );
            let margin: f32 = 64.0 * zoom;
            if center.get_x() < -margin
                || center.get_x() > vp_w + margin
                || center.get_y() < -margin
                || center.get_y() > vp_h + margin
            {
                continue;
            }
            drawn += 1;
            let rot: f32 = tr.get_rotation_rad();
            let (sa, ca): (f32, f32) = rot.sin_cos();
            let cs: (f32, f32) = (ca, sa);
            match ent.get_tag() {
                EntityTag::Obstacle => {
                    let s_full: f32 = 52.0 * zoom;
                    let half_s: f32 = s_full * 0.5;
                    let pulse: f32 = 0.78 + 0.22 * (phase_secs * 3.2 + pos.get_x() * 0.02).sin();
                    ctx.fill_circle(center, 46.0 * zoom, Color::rgba(99, 102, 241, 24));
                    ctx.fill_rounded_rect(
                        Rect::new(
                            center.get_x() - half_s + 4.0 * zoom,
                            center.get_y() - half_s + 5.0 * zoom,
                            s_full,
                            s_full,
                        ),
                        Color::rgba(2, 6, 23, 175),
                        9.0 * zoom,
                    );
                    ctx.fill_rounded_rect(
                        Rect::new(
                            center.get_x() - half_s,
                            center.get_y() - half_s,
                            s_full,
                            s_full,
                        ),
                        Color::hex(0x0F172A),
                        8.0 * zoom,
                    );
                    ctx.stroke_rounded_rect(
                        Rect::new(
                            center.get_x() - half_s,
                            center.get_y() - half_s,
                            s_full,
                            s_full,
                        ),
                        1.6 * zoom,
                        Color::rgba(99, 102, 241, 190),
                        8.0 * zoom,
                    );
                    let inner_s: f32 = 34.0 * zoom;
                    let inner_h: f32 = inner_s * 0.5;
                    ctx.fill_rounded_rect(
                        Rect::new(
                            center.get_x() - inner_h,
                            center.get_y() - inner_h,
                            inner_s,
                            inner_s,
                        ),
                        Color::hex(0x1E293B),
                        5.0 * zoom,
                    );
                    ctx.fill_circle(center, 11.5 * zoom * pulse, Color::rgba(56, 189, 248, 52));
                    ctx.fill_circle(center, 6.2 * zoom, Color::hex(0x818CF8));
                    ctx.fill_circle(center, 2.8 * zoom, Color::hex(0xE0F2FE));
                }
                EntityTag::Pickup => {
                    let pulse: f32 = 0.85 + 0.15 * (phase_secs * 5.0 + pos.get_x()).sin();
                    let r_orb: f32 = 11.0 * zoom;
                    ctx.fill_circle(center, r_orb * 2.4 * pulse, Color::rgba(168, 85, 247, 30));
                    ctx.fill_circle(center, r_orb * 1.45, Color::rgba(56, 189, 248, 48));
                    let p_top: Point = Self::rotate_screen_offset(center, (0.0, -r_orb), cs);
                    let p_right: Point = Self::rotate_screen_offset(center, (r_orb, 0.0), cs);
                    let p_bot: Point = Self::rotate_screen_offset(center, (0.0, r_orb), cs);
                    let p_left: Point = Self::rotate_screen_offset(center, (-r_orb, 0.0), cs);
                    ctx.fill_triangle(p_top, p_right, p_bot, Color::hex(0xC084FC));
                    ctx.fill_triangle(p_top, p_bot, p_left, Color::hex(0x9333EA));
                    ctx.fill_circle(center, 4.2 * zoom, Color::hex(0xF5D0FE));
                    ctx.fill_circle(center, 2.0 * zoom, COLOR_WHITE);
                }
                EntityTag::Enemy => {
                    let is_interceptor: bool = ent
                        .sprite_component()
                        .is_some_and(|sp: Sprite2D| sp.get_shape() == EntityVisualShape::Diamond);
                    let pulse: f32 = 0.82 + 0.18 * (phase_secs * 6.0 + pos.get_y() * 0.05).sin();
                    let sz: f32 = 15.0 * zoom;
                    if is_interceptor {
                        ctx.fill_circle(center, sz * 2.1, Color::rgba(244, 63, 94, 30));
                        ctx.fill_circle(center, sz * 1.3, Color::rgba(251, 113, 133, 46));
                        let nose: Point = Self::rotate_screen_offset(center, (sz * 1.35, 0.0), cs);
                        let wing_l: Point =
                            Self::rotate_screen_offset(center, (-sz * 0.55, -sz * 1.05), cs);
                        let wing_r: Point =
                            Self::rotate_screen_offset(center, (-sz * 0.55, sz * 1.05), cs);
                        let tail: Point = Self::rotate_screen_offset(center, (-sz * 1.05, 0.0), cs);
                        ctx.fill_triangle(nose, wing_l, tail, Color::hex(0xE11D48));
                        ctx.fill_triangle(nose, tail, wing_r, Color::hex(0xFB7185));
                        let core_f: Point =
                            Self::rotate_screen_offset(center, (sz * 0.65, 0.0), cs);
                        let core_l: Point =
                            Self::rotate_screen_offset(center, (-sz * 0.35, -sz * 0.38), cs);
                        let core_r: Point =
                            Self::rotate_screen_offset(center, (-sz * 0.35, sz * 0.38), cs);
                        ctx.fill_triangle(core_f, core_l, core_r, Color::hex(0x1E1B4B));
                        ctx.fill_circle(center, 4.4 * zoom * pulse, Color::hex(0xFDE047));
                        ctx.fill_circle(center, 2.1 * zoom, COLOR_WHITE);
                    } else {
                        ctx.fill_circle(center, sz * 2.1, Color::rgba(245, 158, 11, 28));
                        ctx.fill_circle(center, sz * 1.3, Color::rgba(251, 191, 36, 42));
                        let spin_rot: f32 = rot + phase_secs * 1.8;
                        let (sb, cb): (f32, f32) = spin_rot.sin_cos();
                        let blade_cs: (f32, f32) = (cb, sb);
                        for blade_idx in 0..4usize {
                            let angle_off: f32 = (blade_idx as f32) * (PI * 0.5);
                            let (s_o, c_o): (f32, f32) = angle_off.sin_cos();
                            let b_cs: (f32, f32) = (
                                blade_cs.0 * c_o - blade_cs.1 * s_o,
                                blade_cs.0 * s_o + blade_cs.1 * c_o,
                            );
                            let tip: Point =
                                Self::rotate_screen_offset(center, (sz * 1.28, 0.0), b_cs);
                            let b_l: Point =
                                Self::rotate_screen_offset(center, (sz * 0.35, -sz * 0.38), b_cs);
                            let b_r: Point =
                                Self::rotate_screen_offset(center, (sz * 0.35, sz * 0.38), b_cs);
                            ctx.fill_triangle(tip, b_l, b_r, Color::hex(0xD97706));
                        }
                        ctx.fill_circle(center, sz * 0.78, Color::hex(0x1E293B));
                        ctx.fill_circle(center, sz * 0.54, Color::hex(0xF59E0B));
                        ctx.fill_circle(center, 4.2 * zoom * pulse, Color::hex(0xFEF08A));
                        ctx.fill_circle(center, 2.0 * zoom, COLOR_WHITE);
                    }
                }
                EntityTag::Projectile => {
                    let tail: Point = Self::rotate_screen_offset(center, (-16.0 * zoom, 0.0), cs);
                    ctx.draw_line(tail, center, 5.5 * zoom, Color::rgba(52, 211, 153, 52));
                    ctx.draw_line(tail, center, 2.4 * zoom, Color::rgba(110, 231, 183, 195));
                    ctx.fill_circle(center, 9.5 * zoom, Color::rgba(16, 185, 129, 44));
                    ctx.fill_circle(center, 4.5 * zoom, Color::hex(0x34D399));
                    ctx.fill_circle(center, 2.3 * zoom, COLOR_WHITE);
                }
                EntityTag::Player => {
                    let s_val: f32 = 16.5 * zoom;
                    let exhaust_flicker: f32 = 0.84 + 0.28 * (phase_secs * 24.0).sin().abs();
                    ctx.fill_circle(center, s_val * 1.45, Color::rgba(56, 189, 248, 20));
                    ctx.fill_circle(center, s_val * 0.92, Color::rgba(14, 165, 233, 34));
                    for nozzle_y in [-5.4_f32, 5.4_f32] {
                        let base_l: Point = Self::rotate_screen_offset(
                            center,
                            (-s_val * 0.72, (nozzle_y - 2.6) * zoom),
                            cs,
                        );
                        let base_r: Point = Self::rotate_screen_offset(
                            center,
                            (-s_val * 0.72, (nozzle_y + 2.6) * zoom),
                            cs,
                        );
                        let tip_out: Point = Self::rotate_screen_offset(
                            center,
                            (-s_val * (1.38 + 0.45 * exhaust_flicker), nozzle_y * zoom),
                            cs,
                        );
                        let tip_in: Point = Self::rotate_screen_offset(
                            center,
                            (-s_val * (1.05 + 0.25 * exhaust_flicker), nozzle_y * zoom),
                            cs,
                        );
                        ctx.fill_triangle(base_l, base_r, tip_out, Color::rgba(56, 189, 248, 175));
                        ctx.fill_triangle(base_l, base_r, tip_in, Color::hex(0xE0F2FE));
                    }
                    let nose: Point = Self::rotate_screen_offset(center, (s_val * 1.38, 0.0), cs);
                    let w_l_out: Point =
                        Self::rotate_screen_offset(center, (-s_val * 0.92, -s_val * 1.12), cs);
                    let w_r_out: Point =
                        Self::rotate_screen_offset(center, (-s_val * 0.92, s_val * 1.12), cs);
                    let stern: Point = Self::rotate_screen_offset(center, (-s_val * 0.56, 0.0), cs);
                    ctx.fill_triangle(nose, w_l_out, stern, Color::hex(0x0284C7));
                    ctx.fill_triangle(nose, stern, w_r_out, Color::hex(0x38BDF8));
                    let hull_l: Point =
                        Self::rotate_screen_offset(center, (-s_val * 0.68, -s_val * 0.58), cs);
                    let hull_r: Point =
                        Self::rotate_screen_offset(center, (-s_val * 0.68, s_val * 0.58), cs);
                    ctx.fill_triangle(nose, hull_l, hull_r, Color::hex(0x7DD3FC));
                    let canopy_f: Point =
                        Self::rotate_screen_offset(center, (s_val * 0.66, 0.0), cs);
                    let canopy_l: Point =
                        Self::rotate_screen_offset(center, (-s_val * 0.12, -s_val * 0.26), cs);
                    let canopy_r: Point =
                        Self::rotate_screen_offset(center, (-s_val * 0.12, s_val * 0.26), cs);
                    ctx.fill_triangle(canopy_f, canopy_l, canopy_r, Color::hex(0x0F172A));
                    let glint_pt: Point =
                        Self::rotate_screen_offset(center, (s_val * 0.30, -s_val * 0.04), cs);
                    ctx.fill_circle(glint_pt, 2.4 * zoom, Color::hex(0xE0F2FE));
                }
                _ => {}
            }
        }
        drawn
    }

    /// Spawns `count` patrolling enemy drones around the arena perimeter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena scene.
    /// - `usize` - Number of enemy drones to spawn.
    pub fn spawn_enemy_wave(&mut self, count: usize) {
        let bounds: Rect = self.get_tilemap().world_bounds();
        let cx: f32 = bounds.get_width() * 0.5;
        let cy: f32 = bounds.get_height() * 0.5;
        for idx in 0..count {
            let angle: f32 = ((idx as f32) / (count.max(1) as f32)) * 6.283_185_5
                + (self.get_wave() as f32) * 0.45;
            let radius: f32 = 138.0 + ((idx % 3) as f32) * 44.0;
            let sx: f32 =
                SafeSync::clamp_f32(cx + angle.cos() * radius, 96.0, bounds.get_width() - 96.0);
            let sy: f32 =
                SafeSync::clamp_f32(cy + angle.sin() * radius, 96.0, bounds.get_height() - 96.0);
            let speed: f32 = 95.0 + ((idx % 4) as f32) * 28.0;
            let eid: EntityId = self
                .get_mut_world()
                .spawn(EntityTag::Enemy, Point::new(sx, sy));
            if let Some(enemy) = self.get_mut_world().get_entity_mut(eid) {
                enemy.set_velocity(Velocity2D::new(
                    -angle.sin() * speed,
                    angle.cos() * speed,
                    1.5,
                ));
                enemy.set_body(Some(RigidBody2D::dynamic(1.2, 0.95, 0.05)));
                enemy.set_collider(Some(Collider2D::circle(
                    13.0,
                    COLLISION_LAYER_ENEMY,
                    COLLISION_LAYER_ALL,
                    false,
                )));
                enemy.set_sprite(Some(Sprite2D::new(
                    if idx % 2 == 0 {
                        EntityVisualShape::Diamond
                    } else {
                        EntityVisualShape::Circle
                    },
                    Size::new(26.0, 26.0),
                    if idx % 2 == 0 {
                        Color::hex(0xF43F5E)
                    } else {
                        Color::hex(0xF59E0B)
                    },
                    Color::hex(0xFEF08A),
                    6,
                    0.0,
                    true,
                )));
            }
        }
    }

    /// Fires a fast plasma projectile from the player ship along `aim_angle`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena scene.
    /// - `Point` - Launch origin in world coordinates.
    /// - `f32` - Launch angle in radians.
    fn fire_projectile(&mut self, origin: Point, aim_angle: f32) {
        let dir_x: f32 = aim_angle.cos();
        let dir_y: f32 = aim_angle.sin();
        let launch: Point =
            Point::new(origin.get_x() + dir_x * 20.0, origin.get_y() + dir_y * 20.0);
        let pid: EntityId = self.get_mut_world().spawn(EntityTag::Projectile, launch);
        if let Some(proj) = self.get_mut_world().get_entity_mut(pid) {
            proj.get_mut_transform().set_rotation_rad(aim_angle);
            proj.set_velocity(Velocity2D::new(dir_x * 520.0, dir_y * 520.0, 0.0));
            proj.set_body(Some(RigidBody2D::dynamic(0.2, 0.9, 0.0)));
            proj.set_collider(Some(Collider2D::circle(
                5.0,
                COLLISION_LAYER_PROJECTILE,
                COLLISION_LAYER_ENEMY | COLLISION_LAYER_WORLD,
                true,
            )));
            proj.set_sprite(Some(Sprite2D::new(
                EntityVisualShape::Circle,
                Size::new(10.0, 10.0),
                Color::hex(0x34D399),
                Color::hex(0xFFFFFF),
                8,
                0.0,
                true,
            )));
            proj.set_ttl_secs(Some(1.4));
        }
        let mut muzzle: ParticleEmitterConfig = ParticleEmitterConfig::default();
        muzzle
            .set_base_angle(aim_angle)
            .set_spread_rad(0.45)
            .set_min_speed(80.0)
            .set_max_speed(180.0)
            .set_min_life(0.12)
            .set_max_life(0.26)
            .set_start_size(3.5)
            .set_start_color(Color::hex(0x34D399))
            .set_end_color(Color::rgba(56, 189, 248, 0));
        self.get_mut_particles().emit_burst(launch, 6, muzzle);
        self.get_mut_audio().play(SoundCue::Laser, 0.65, 0.0, 1.05);
    }
}

/// Deterministic fixed-timestep 2D game engine simulation and camera-driven HUD rendering for `DemoPhysicsScene`.
impl GameScene for DemoPhysicsScene {
    /// Steps player controls, ECS physics, collision combat, particles, and camera follow at 60Hz fixed cadence.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena scene.
    /// - `f32` - Fixed simulation delta time in seconds.
    /// - `&InputState` - Real-time polled keyboard and pointer state.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        self.ensure_initialized();
        let mods: Modifiers = input.get_modifiers();
        let no_mods: bool = !mods.get_ctrl() && !mods.get_meta() && !mods.get_alt();
        let allow_shortcuts: bool =
            no_mods && (EuvOverlayStack::active_count() == 0 || EuvOverlayStack::has_fullscreen());
        if allow_shortcuts {
            if (input.is_key_just_pressed(KeyCode::Character('f'))
                || input.is_key_just_pressed(KeyCode::Character('F')))
                && let Some(fs_sig) = self.get_fullscreen_open_cell().get()
            {
                let next_open: bool = !fs_sig.get_untracked();
                let _: bool = fs_sig.set_if_changed(next_open);
            }
            if input.is_key_just_pressed(KeyCode::Character('p'))
                || input.is_key_just_pressed(KeyCode::Character('P'))
            {
                let next_paused: bool = !self.get_paused();
                self.set_paused(next_paused);
                let mut stats: Game2dPlayabilityStats = self.get_playability_stats().get();
                let pause_transitions: u64 = stats.get_pause_transitions().saturating_add(1);
                stats.set_pause_transitions(pause_transitions);
                stats.set_paused(next_paused);
                self.get_playability_stats().set(stats);
                self.get_mut_audio().play(SoundCue::UiClick, 0.55, 0.0, 1.0);
                if next_paused {
                    self.get_game_audio().silence_and_pause();
                } else {
                    self.get_game_audio().resume();
                }
            }
            if input.is_key_just_pressed(KeyCode::Character('r'))
                || input.is_key_just_pressed(KeyCode::Character('R'))
            {
                self.reset_arena();
                self.get_mut_audio()
                    .play(SoundCue::UiClick, 0.65, 0.0, 1.15);
                let audio_reset: GameAudioSession = self.get_game_audio().clone();
                let _: usize = audio_reset.ingest_bus(self.get_mut_audio());
                self.sync_playability_stats();
                return;
            }
        }
        if self.get_paused() {
            self.sync_playability_stats();
            self.get_game_audio()
                .set_continuous_bed(ContinuousAudioBed::silent());
            return;
        }
        let mut pointer_state: Game2dPointerState = self.get_pointer_state().get();
        let pending_click: bool = pointer_state.get_pending_click();
        if pending_click {
            pointer_state.set_pending_click(false);
            self.get_pointer_state().set(pointer_state);
        }
        let pointer_fire: bool =
            pointer_state.get_valid() && (pointer_state.get_active() || pending_click);
        let keyboard_fire: bool = self.get_actions().is_active(GameAction::Fire, input)
            || self.get_actions().is_just_pressed(GameAction::Fire, input);
        let fire_pressed: bool = keyboard_fire || pointer_fire;
        let action_move: Point = self.get_actions().movement_vector(input);
        let dash_pressed: bool = self.get_actions().is_just_pressed(GameAction::Dash, input)
            || input.get_modifiers().get_shift();
        let fire_cd: f32 = (self.get_fire_cooldown() - dt).max(0.0);
        let dash_cd: f32 = (self.get_dash_cooldown() - dt).max(0.0);
        self.set_fire_cooldown(fire_cd);
        self.set_dash_cooldown(dash_cd);
        let player_id: EntityId = self.get_player_id();
        let mut player_pos: Point = Point::new(576.0, 336.0);
        let mut aim_angle: f32 = 0.0;
        let mut dashed: bool = false;
        let aim_camera: Camera2D = self.get_camera();
        let aim_viewport: Size = self.get_viewport_size();
        if let Some(player) = self.get_mut_world().get_entity_mut(player_id) {
            player_pos = player.get_transform().get_position();
            let move_vec: Point = if action_move.get_x().hypot(action_move.get_y()) > 0.08 {
                action_move
            } else if pointer_state.get_active() && pointer_state.get_valid() {
                let pointer_world: Point =
                    aim_camera.screen_to_world(pointer_state.get_position(), aim_viewport);
                let dx: f32 = pointer_world.get_x() - player_pos.get_x();
                let dy: f32 = pointer_world.get_y() - player_pos.get_y();
                let dist: f32 = dx.hypot(dy);
                if dist > 14.0 {
                    let throttle: f32 = ((dist - 14.0) / 56.0).clamp(0.2, 1.0);
                    Point::new((dx / dist) * throttle, (dy / dist) * throttle)
                } else {
                    Point::default()
                }
            } else {
                action_move
            };
            let accel: f32 = 1650.0;
            let mut vel: Velocity2D = player.get_velocity();
            vel.set_vx(vel.get_vx() + move_vec.get_x() * accel * dt);
            vel.set_vy(vel.get_vy() + move_vec.get_y() * accel * dt);
            let mut rot: f32 = player.get_transform().get_rotation_rad();
            if move_vec.get_x().abs() > 0.05 || move_vec.get_y().abs() > 0.05 {
                rot = move_vec.get_y().atan2(move_vec.get_x());
            } else {
                rot += dt * 0.8;
            }
            if fire_pressed && pointer_state.get_valid() {
                let pointer_world: Point =
                    aim_camera.screen_to_world(pointer_state.get_position(), aim_viewport);
                rot = (pointer_world.get_y() - player_pos.get_y())
                    .atan2(pointer_world.get_x() - player_pos.get_x());
            }
            if dash_pressed && dash_cd <= 0.0 {
                vel.set_vx(vel.get_vx() + rot.cos() * 440.0);
                vel.set_vy(vel.get_vy() + rot.sin() * 440.0);
                dashed = true;
            }
            player.set_velocity(vel);
            player.get_mut_transform().set_rotation_rad(rot);
            aim_angle = rot;
        }
        if dashed {
            let mut stats: Game2dPlayabilityStats = self.get_playability_stats().get();
            let dash_count: u64 = stats.get_dash_count().saturating_add(1);
            stats.set_dash_count(dash_count);
            self.get_playability_stats().set(stats);
            self.set_dash_cooldown(0.45);
            self.get_mut_camera().add_trauma(0.25);
            let mut burst: ParticleEmitterConfig = ParticleEmitterConfig::default();
            burst
                .set_base_angle(aim_angle + PI)
                .set_spread_rad(0.9)
                .set_start_color(Color::hex(0x38BDF8))
                .set_end_color(Color::rgba(56, 189, 248, 0));
            self.get_mut_particles().emit_burst(player_pos, 36, burst);
            self.push_shockwave(player_pos, 16.0);
            self.get_mut_audio().play(SoundCue::Dash, 0.8, 0.0, 1.0);
        }
        let stern: Point = Point::new(
            player_pos.get_x() - aim_angle.cos() * 14.0,
            player_pos.get_y() - aim_angle.sin() * 14.0,
        );
        let mut thruster: ParticleEmitterConfig = ParticleEmitterConfig::default();
        thruster
            .set_base_angle(aim_angle + PI)
            .set_spread_rad(0.38)
            .set_min_speed(42.0)
            .set_max_speed(105.0)
            .set_min_life(0.16)
            .set_max_life(0.34)
            .set_start_size(3.2)
            .set_start_color(Color::hex(0x38BDF8))
            .set_end_color(Color::rgba(99, 102, 241, 0));
        self.get_mut_particles().emit_burst(stern, 4, thruster);
        if (fire_pressed || self.get_ticks().is_multiple_of(22)) && fire_cd <= 0.0 {
            self.fire_projectile(player_pos, aim_angle);
            let mut stats: Game2dPlayabilityStats = self.get_playability_stats().get();
            let fire_count: u64 = stats.get_fire_count().saturating_add(1);
            stats.set_fire_count(fire_count);
            self.get_playability_stats().set(stats);
            self.set_fire_cooldown(0.14);
        }
        {
            let Self {
                world,
                physics,
                to_despawn_scratch,
                camera,
                audio,
                ..
            } = self;
            let collisions: &[CollisionEvent] = physics.step_in_place(world, dt);
            to_despawn_scratch.clear();
            for ui_event in collisions.iter() {
                let tag_a: Option<EntityTag> = world
                    .get_entity(ui_event.get_entity_a())
                    .map(EntityRecord::get_tag);
                let tag_b: Option<EntityTag> = world
                    .get_entity(ui_event.get_entity_b())
                    .map(EntityRecord::get_tag);
                match (tag_a, tag_b) {
                    (Some(EntityTag::Projectile), Some(EntityTag::Enemy)) => {
                        if let Some(event_ref) = world.get_entity(ui_event.get_entity_b()) {
                            to_despawn_scratch.push((
                                ui_event.get_entity_b(),
                                event_ref.get_transform().get_position(),
                                true,
                            ));
                        }
                        to_despawn_scratch.push((ui_event.get_entity_a(), Point::default(), false));
                    }
                    (Some(EntityTag::Enemy), Some(EntityTag::Projectile)) => {
                        if let Some(error_val) = world.get_entity(ui_event.get_entity_a()) {
                            to_despawn_scratch.push((
                                ui_event.get_entity_a(),
                                error_val.get_transform().get_position(),
                                true,
                            ));
                        }
                        to_despawn_scratch.push((ui_event.get_entity_b(), Point::default(), false));
                    }
                    (Some(EntityTag::Projectile), Some(EntityTag::Obstacle)) => {
                        to_despawn_scratch.push((ui_event.get_entity_a(), Point::default(), false));
                        audio.play(SoundCue::Bounce, 0.35, 0.0, 1.35);
                    }
                    (Some(EntityTag::Obstacle), Some(EntityTag::Projectile)) => {
                        to_despawn_scratch.push((ui_event.get_entity_b(), Point::default(), false));
                        audio.play(SoundCue::Bounce, 0.35, 0.0, 1.35);
                    }
                    (Some(EntityTag::Player), Some(EntityTag::Pickup))
                    | (Some(EntityTag::Pickup), Some(EntityTag::Player)) => {
                        audio.play(SoundCue::Pickup, 0.72, 0.0, 1.05);
                    }
                    (Some(EntityTag::Player), Some(EntityTag::Enemy))
                    | (Some(EntityTag::Enemy), Some(EntityTag::Player)) => {
                        camera.add_trauma(0.35);
                        audio.play(SoundCue::Bounce, 0.7, 0.0, 0.85);
                    }
                    _ => {}
                }
            }
        }
        {
            let Self {
                world,
                to_despawn_scratch,
                score,
                camera,
                particles,
                audio,
                combo_streak,
                shockwaves,
                ..
            } = self;
            for &(eid, pos, is_enemy) in to_despawn_scratch.iter() {
                if world.despawn(eid) && is_enemy {
                    *score = score.saturating_add(100);
                    *combo_streak = combo_streak.saturating_add(1).min(12);
                    camera.add_trauma(0.32);
                    let mut exp: ParticleEmitterConfig = ParticleEmitterConfig::default();
                    exp.set_min_speed(70.0)
                        .set_max_speed(260.0)
                        .set_start_size(5.5)
                        .set_start_color(Color::hex(0xFB7185))
                        .set_end_color(Color::rgba(250, 204, 21, 0));
                    particles.emit_burst(pos, 48, exp);
                    for ring in shockwaves.iter_mut() {
                        if ring.3 <= 0.001 {
                            *ring = (pos.get_x(), pos.get_y(), 12.0, 1.0);
                            break;
                        }
                    }
                    audio.play(SoundCue::Explosion, 0.85, 0.0, 0.95);
                    let combo_pitch: f32 = (1.0 + (*combo_streak as f32) * 0.07).clamp(1.0, 1.85);
                    audio.play(SoundCue::ComboChime, 0.55, 0.0, combo_pitch);
                }
            }
            to_despawn_scratch.clear();
            for ring in shockwaves.iter_mut() {
                if ring.3 > 0.0 {
                    ring.2 += 210.0 * dt;
                    ring.3 = (ring.3 - 2.35 * dt).max(0.0);
                }
            }
        }
        if self.get_world().count_by_tag(EntityTag::Enemy) < 3 {
            let next_wave: u32 = self.get_wave().saturating_add(1);
            self.set_wave(next_wave);
            self.set_combo_streak(0);
            self.get_mut_audio()
                .play(SoundCue::WaveClear, 0.78, 0.0, 1.0);
            self.spawn_enemy_wave(6);
        }
        let _: usize = self.get_mut_world().tick_lifetimes(dt);
        let _: usize = self.get_mut_particles().update(dt);
        self.get_game_audio()
            .set_continuous_bed(ContinuousAudioBed::silent());
        let session_2d: GameAudioSession = self.get_game_audio().clone();
        let _: usize = session_2d.ingest_bus(self.get_mut_audio());
        let _: usize = session_2d.pump_frame(dt);
        if let Some(player) = self.get_world().get_entity(player_id) {
            let point_coords: Point = player.get_transform().get_position();
            let box_size: Size = self.get_viewport_size();
            self.get_mut_camera()
                .follow(point_coords, 7.5, dt, box_size);
        }
        self.set_ticks(self.get_ticks().saturating_add(1));
        self.sync_playability_stats();
        self.set_last_sampled_tick(u64::MAX);
        {
            let Self {
                world,
                camera,
                snapshots,
                ..
            } = self;
            let active_cam: Camera2D = *camera;
            snapshots.capture_into(|dst_snap: &mut World2DSnapshot| {
                dst_snap.capture_into(world, active_cam, false, &[]);
            });
        }
    }

    /// Updates smoothed frame-rate telemetry once per visual frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena scene.
    /// - `f32` - Real frame delta time in seconds.
    /// - `&InputState` - Current polled input snapshot.
    fn update(&mut self, dt: f32, _input: &InputState) {
        if dt > HUD_MIN_FRAME_DT_SECS {
            if !self.get_fps_wake_discarded() {
                self.set_fps_wake_discarded(true);
                return;
            }
            let next_secs: f32 = self.get_fps_window_secs() + dt;
            let next_frames: u32 = self.get_fps_window_frames().saturating_add(1);
            if next_secs >= HUD_FPS_WINDOW_SECS {
                let measured: f32 = ((next_frames as f32) / next_secs).max(0.1);
                let rounded: f32 = (measured * 2.0).round() * 0.5;
                self.set_smoothed_fps(rounded);
                self.set_fps_window_secs(0.0);
                self.set_fps_window_frames(0);
            } else {
                self.set_fps_window_secs(next_secs);
                self.set_fps_window_frames(next_frames);
                if self.get_smoothed_fps() <= 0.5
                    && next_frames >= HUD_FPS_PROVISIONAL_MIN_FRAMES
                    && next_secs >= HUD_FPS_PROVISIONAL_MIN_SECS
                {
                    let provisional: f32 = ((next_frames as f32) / next_secs).max(0.1);
                    let rounded: f32 = (provisional * 2.0).round() * 0.5;
                    self.set_smoothed_fps(rounded);
                }
            }
        }
    }

    /// Renders the camera-projected tilemap, ECS entities, raycast targeting laser, particles, and engine HUD with single-pass snapshot interpolation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena scene.
    /// - `f32` - Interpolation alpha in `[0.0, 1.0]`.
    /// - `&mut GameRenderContext<'_>` - Immediate-mode game draw surface.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        self.ensure_initialized();
        let size: Size = ctx.viewport_size();
        if size.get_width() > 32.0 && size.get_height() > 32.0 {
            let fit_zoom: f32 = (size.get_width() / 860.0)
                .min(size.get_height() / 620.0)
                .clamp(0.48, 1.28);
            let vp_changed: bool = size != self.get_viewport_size();
            let zoom_changed: bool = (self.get_camera().get_zoom() - fit_zoom).abs() > 0.001;
            if vp_changed || zoom_changed {
                self.set_viewport_size(size);
                self.get_mut_camera().set_zoom(fit_zoom);
                self.get_mut_snapshots()
                    .get_mut_prev_state()
                    .get_mut_camera()
                    .set_zoom(fit_zoom);
                self.get_mut_snapshots()
                    .get_mut_curr_state()
                    .get_mut_camera()
                    .set_zoom(fit_zoom);
                self.set_last_sampled_tick(u64::MAX);
            }
        }
        ctx.clear(Color::hex(0x030712));
        let alpha_milli: i32 = (alpha.clamp(0.0, 1.0) * 1000.0).round() as i32;
        let cur_ticks: u64 = self.get_ticks();
        let needs_resample: bool = self.get_last_sampled_tick() != cur_ticks
            || self.get_last_sampled_alpha_milli() != alpha_milli
            || {
                let Self { cached_interp, .. } = self;
                cached_interp.is_none()
            };
        if needs_resample {
            let Self {
                snapshots,
                cached_interp,
                last_sampled_tick,
                last_sampled_alpha_milli,
                ..
            } = self;
            let dst_snap: &mut World2DSnapshot =
                cached_interp.get_or_insert_with(World2DSnapshot::default);
            snapshots.sample_into(alpha, dst_snap);
            *last_sampled_tick = cur_ticks;
            *last_sampled_alpha_milli = alpha_milli;
        }
        let player_id: EntityId = self.get_player_id();
        let (cam, interp_player_tr): (Camera2D, Option<EntityTransform>) = {
            let Self {
                cached_interp,
                world,
                camera,
                ..
            } = self;
            match cached_interp.as_ref() {
                Some(snap) => {
                    let transform_val: Option<EntityTransform> = snap
                        .get_entities()
                        .iter()
                        .find(|pose: &&EntityPose2D| pose.get_alive() && pose.get_id() == player_id)
                        .map(EntityPose2D::get_transform)
                        .or_else(|| world.get_entity(player_id).map(EntityRecord::get_transform));
                    (snap.get_camera(), transform_val)
                }
                None => (
                    *camera,
                    world.get_entity(player_id).map(EntityRecord::get_transform),
                ),
            }
        };
        let phase_secs: f32 = ((cur_ticks as f32) + alpha) * (1.0 / 60.0);
        self.render_tactical_arena_floor(ctx, &cam, size, phase_secs);
        if let Some(player_tr) = interp_player_tr {
            let origin: Point = player_tr.get_position();
            let rot: f32 = player_tr.get_rotation_rad();
            let dir: Point = Point::new(rot.cos(), rot.sin());
            let (end_world, locked_target): (Point, bool) = match PhysicsWorld2D::raycast(
                self.get_world(),
                origin,
                dir,
                340.0,
                COLLISION_LAYER_ENEMY | COLLISION_LAYER_WORLD,
            ) {
                Some(hit) => (hit.get_point(), true),
                None => (
                    Point::new(
                        origin.get_x() + dir.get_x() * 340.0,
                        origin.get_y() + dir.get_y() * 340.0,
                    ),
                    false,
                ),
            };
            let s0: Point = cam.world_to_screen(origin, size);
            let s1: Point = cam.world_to_screen(end_world, size);
            let beam_outer: Color = if locked_target {
                Color::rgba(244, 63, 94, 42)
            } else {
                Color::rgba(56, 189, 248, 32)
            };
            let beam_core: Color = if locked_target {
                Color::rgba(251, 113, 133, 195)
            } else {
                Color::rgba(125, 211, 252, 165)
            };
            ctx.draw_line(s0, s1, 5.4, beam_outer);
            ctx.draw_line(s0, s1, 1.6, beam_core);
            let ret_r: f32 = if locked_target { 9.5 } else { 5.5 };
            ctx.fill_circle(s1, ret_r * 1.4, beam_outer);
            ctx.fill_circle(s1, 3.0, beam_core);
        }
        let shockwave_copy: [(f32, f32, f32, f32); 16] = *self.get_shockwaves();
        let zoom: f32 = cam.get_zoom();
        let shock_back_dt: f32 = (1.0 - alpha.clamp(0.0, 1.0)) * (1.0 / 60.0);
        for &(wx, wy, rad_w, life) in shockwave_copy.iter() {
            if life <= 0.01 {
                continue;
            }
            let sc: Point = cam.world_to_screen(Point::new(wx, wy), size);
            let interp_rad: f32 = (rad_w - 210.0 * shock_back_dt).max(4.0);
            let interp_life: f32 = (life + 2.35 * shock_back_dt).clamp(0.0, 1.0);
            let sr: f32 = interp_rad * zoom;
            let ring_alpha: u8 = (interp_life * 92.0).clamp(0.0, 120.0) as u8;
            ctx.fill_circle(sc, sr, Color::rgba(56, 189, 248, ring_alpha / 3));
            let segs: usize = 16;
            let step: f32 = (2.0 * PI) / (segs as f32);
            for seg in 0..segs {
                let a0: f32 = (seg as f32) * step;
                let a1: f32 = ((seg + 1) as f32) * step;
                let p0: Point = Point::new(sc.get_x() + a0.cos() * sr, sc.get_y() + a0.sin() * sr);
                let p1: Point = Point::new(sc.get_x() + a1.cos() * sr, sc.get_y() + a1.sin() * sr);
                ctx.draw_line(p0, p1, 2.0, Color::rgba(125, 211, 252, ring_alpha));
            }
        }
        let drawn_entities: usize = match self.try_get_cached_interp() {
            Some(snap) => self.render_layered_entities(ctx, snap, size, phase_secs),
            None => 0,
        };
        let drawn_particles: usize =
            ctx.render_particles_interpolated(self.get_particles(), &cam, alpha, 1.0 / 60.0);
        if self.get_show_colliders() {
            ctx.draw_debug_colliders(self.get_world(), &cam);
        }
        let hud_text: String = format!(
            "{:.0} FPS · W{} · {} pts · {} Ent · {} Part · DASH",
            self.get_smoothed_fps(),
            self.get_wave(),
            self.get_score(),
            drawn_entities,
            drawn_particles
        );
        let dash_charge: f32 = (1.0 - self.get_dash_cooldown() / 0.45).clamp(0.0, 1.0);
        let bar_w: f32 = 42.0;
        let max_pill_w: f32 = (size.get_width() - 20.0).max(160.0);
        let max_text_w: f32 = (max_pill_w - bar_w - 28.0).max(80.0);
        let mut hud_style: TextStyle = TextStyle::default();
        hud_style.set_font_size(11.0);
        hud_style.set_overflow(TextOverflow::Wrap);
        let measured: Size =
            DeterministicTextMeasurer.measure_size(&hud_text, hud_style, Some(max_text_w));
        let pill_w: f32 = (measured.get_width().ceil() + bar_w + 28.0).clamp(160.0, max_pill_w);
        let pill_h: f32 = (measured.get_height().ceil() + 11.0).max(26.0);
        let pill_y: f32 = (size.get_height() - pill_h - 10.0).max(48.0);
        let pill_rect: Rect = Rect::new(10.0, pill_y, pill_w, pill_h);
        ctx.fill_rounded_rect(pill_rect, Color::rgba(6, 11, 24, 216), 8.0);
        ctx.stroke_rounded_rect(pill_rect, 1.0, Color::rgba(56, 189, 248, 95), 8.0);
        let bar_x: f32 = 10.0 + pill_w - bar_w - 10.0;
        let bar_y: f32 = pill_y + (pill_h - 7.0) * 0.5;
        ctx.fill_rounded_rect(
            Rect::new(bar_x, bar_y, bar_w, 7.0),
            Color::rgba(30, 41, 59, 220),
            3.5,
        );
        ctx.fill_rounded_rect(
            Rect::new(bar_x, bar_y, (bar_w * dash_charge).max(3.0), 7.0),
            Color::hex(0x38BDF8),
            3.5,
        );
        let text_rect: Rect = Rect::new(
            18.0,
            pill_y + 5.5,
            (pill_w - bar_w - 26.0).max(0.0),
            (pill_h - 9.0).max(0.0),
        );
        ctx.draw_text_in_rect(
            text_rect,
            hud_text,
            11.0,
            Color::hex(0xE2E8F0),
            TextOverflow::Wrap,
        );
    }
}

/// Construction, async city loading, and runtime-config helpers for `DemoOpenWorld3DScene`.
impl DemoOpenWorld3DScene {
    /// Constructs a ready `DemoOpenWorld3DScene` directly from a pre-built `OpenWorldCityBundle3D` in O(1) for `DeferredGameScene` installation.
    ///
    /// # Arguments
    ///
    /// - `Rc<Cell<Option<Engine3dSignals>>>` - Shared lazy `/game3d` control signal cell.
    /// - `Scope` - Root ownership scope retaining lazily materialized `/game3d` signals across route evictions.
    /// - `OpenWorldCityBundle3D` - Pre-built Vice Boulevard open-world city bundle.
    /// - `GameAudioSession` - Shared cross-platform procedural game audio session.
    ///
    /// # Returns
    ///
    /// - `Self` - Hydrated live 3D open-world scene.
    #[must_use]
    pub(crate) fn from_hydrated_bundle(
        signals_cell: Rc<Cell<Option<Engine3dSignals>>>,
        state_scope: Scope,
        bundle: OpenWorldCityBundle3D,
        game_audio: GameAudioSession,
    ) -> Self {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let frame_pool_cap: usize = 2;
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let frame_pool_cap: usize = 3;
        let mut scene: Self = Self {
            world: World3D::default(),
            renderer: Renderer3D::default(),
            actions: ActionMap::default(),
            signals_cell,
            state_scope,
            last_import_seq: 0,
            smoothed_fps: 0.0,
            fps_window_secs: 0.0,
            fps_window_frames: 0,
            fps_wake_discarded: false,
            snapshots: DoubleBufferedSnapshot::new(World3DSnapshot::default()),
            frame_pool: RenderBufferPool::with_capacity(frame_pool_cap),
            gpu_target: GpuCompositeTarget::default(),
            frame_fence: 0,
            last_camera_mode: 0,
            last_atmosphere_idx: 0,
            last_time_preset_idx: TimeOfDayPreset3D::GoldenSunset.as_u8(),
            last_weather_idx: WeatherPreset3D::ClearSunny.as_u8(),
            paused: false,
            last_vehicle_idx: 0,
            ticks: 0,
            cached_world_frame: None,
            cached_world_rev: u64::MAX,
            cached_alpha_milli: i32::MIN,
            cached_dims: (0, 0),
            cached_quality: Engine3dSignals::max_quality_config(),
            last_render_ms: 0.0,
            gpu_mesh_buffer: None,
            gpu_mesh_ranges: Vec::new(),
            gpu_mesh_rev: 0,
            gpu_mesh_lib_len: 0,
            last_hud_speed_kmh: 0,
            last_hud_drive_state: 0,
            game_audio,
            audio_bus: AudioBus::default(),
            prev_gear: 1,
            prev_boost_active: false,
            prev_backfire_active: false,
            prev_speed_mps: 0.0,
            prev_camera_shake: 0.0,
            checkpoint_dist_m: 0.0,
            brake_sfx_cooldown: 0.0,
            collision_sfx_cooldown: 0.0,
        };
        scene.install_world_bundle(bundle);
        scene
    }

    /// Resolves the shared lazy `/game3d` control signals on first active tick or render.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 3D scene reference.
    ///
    /// # Returns
    ///
    /// - `Engine3dSignals` - Active `/game3d` control signals.
    fn active_signals(&self) -> Engine3dSignals {
        Engine3dSignals::get_or_init(self.get_signals_cell().as_ref(), self.get_state_scope())
    }

    /// Builds a complete `OpenWorldCityBundle3D` from the cached city prototype, ready for O(1) installation onto the UI thread without mesh, BVH, snapshot, or GPU vertex-buffer stalls.
    ///
    /// # Returns
    ///
    /// - `OpenWorldCityBundle3D` - Ready-to-install 3D open-world bundle.
    #[must_use]
    pub(crate) fn build_city_bundle() -> OpenWorldCityBundle3D {
        let (world, gpu_mesh_buffer, gpu_mesh_ranges): (
            World3D,
            Arc<GpuWorld3dMeshBuffer>,
            Vec<(u32, u32)>,
        ) = World3D::create_open_world_city_with_gpu_cache();
        let initial_snapshot: World3DSnapshot =
            World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
        OpenWorldCityBundle3D {
            world,
            gpu_mesh_buffer,
            gpu_mesh_ranges,
            initial_snapshot,
        }
    }

    /// Commits a pre-built `OpenWorldCityBundle3D` into this scene in O(1) and marks the world render target dirty without synchronous GPU vertex packing.
    ///
    /// # Arguments
    ///
    /// - `OpenWorldCityBundle3D` - Pre-built Vice Boulevard open-world city bundle.
    fn install_world_bundle(&mut self, bundle: OpenWorldCityBundle3D) {
        let OpenWorldCityBundle3D {
            mut world,
            gpu_mesh_buffer,
            gpu_mesh_ranges,
            mut initial_snapshot,
        } = bundle;
        let init_vehicle_idx: usize = self
            .active_signals()
            .get_engine3d_vehicle_idx()
            .get_untracked();
        if init_vehicle_idx == 1 {
            let _: bool = world.set_hero_vehicle_style(HeroVehicleStyle::ShelbyCobra);
            initial_snapshot = World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
        }
        let init_mode: u8 = world.get_camera_mode();
        let mesh_lib_len: usize = world.get_mesh_library().len();
        let gpu_rev: u64 = gpu_mesh_buffer.get_revision();
        self.set_world(world);
        self.set_snapshots(DoubleBufferedSnapshot::new(initial_snapshot));
        self.set_last_camera_mode(init_mode);
        self.set_last_vehicle_idx(init_vehicle_idx);
        self.get_mut_gpu_target().mark_world_dirty();
        self.set_cached_world_frame(None);
        self.set_cached_world_rev(u64::MAX);
        self.set_gpu_mesh_rev(gpu_rev);
        self.set_gpu_mesh_lib_len(mesh_lib_len);
        self.set_gpu_mesh_buffer(Some(gpu_mesh_buffer));
        self.set_gpu_mesh_ranges(gpu_mesh_ranges);
        let _: bool = self
            .active_signals()
            .get_engine3d_import_status()
            .set_if_changed(DEFAULT_ENGINE3D_STATUS.to_string());
    }

    /// Creates the live Vice Boulevard 3D open-world scene bound to explicit reactive runtime settings signals.
    ///
    /// # Arguments
    ///
    /// - `Signal<RenderQualityConfig>` - Live quality/RT/resolution configuration signal.
    /// - `Signal<f32>` - Live time-of-day sun hour signal.
    /// - `Signal<u64>` - Monotonic model import request signal.
    /// - `Signal<String>` - Live status feedback signal.
    /// - `Signal<u8>` - Active 3D camera mode signal (`0=Chase, 1=Hood, 2=Orbit, 3=Aerial`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized 3D open-world scene.
    #[must_use]
    pub fn create_city(
        quality_signal: Signal<RenderQualityConfig>,
        time_signal: Signal<f32>,
        import_signal: Signal<u64>,
        status_signal: Signal<String>,
        camera_mode_signal: Signal<u8>,
    ) -> Self {
        let group: Engine3dSignals = Engine3dSignals {
            engine3d_quality: quality_signal,
            engine3d_preset_idx: Signal::new(4),
            engine3d_rt_idx: Signal::new(3),
            engine3d_res_scale: Signal::new(100.0),
            engine3d_time_of_day: time_signal,
            engine3d_import_queue: import_signal,
            engine3d_import_status: status_signal,
            engine3d_camera_mode: camera_mode_signal,
            engine3d_tsr_idx: Signal::new(0),
            engine3d_atmosphere_idx: Signal::new(0),
            engine3d_time_preset_idx: Signal::new(TimeOfDayPreset3D::NeonMidnight.as_u8()),
            engine3d_weather_idx: Signal::new(WeatherPreset3D::Rainstorm.as_u8()),
            engine3d_fullscreen_open: Signal::new(false),
            engine3d_vehicle_idx: Signal::new(0),
            engine3d_touch_boost: Signal::new(false),
            engine3d_touch_drift: Signal::new(false),
            engine3d_speed_kmh: Signal::new(0),
            engine3d_boost_pct: Signal::new(100),
            engine3d_drive_state: Signal::new(0),
        };
        let (state_scope, _): (Scope, ()) = Scope::run(|_: Scope| {});
        Self::from_hydrated_bundle(
            Rc::new(Cell::new(Some(group))),
            state_scope,
            Self::build_city_bundle(),
            GameAudioSession::new(),
        )
    }
}

/// Deterministic 3D open-world simulation and HUD-decoupled PBR + BVH ray-traced rendering for `DemoOpenWorld3DScene`.
impl GameScene for DemoOpenWorld3DScene {
    /// Steps vehicle physics, camera follow, spinning imported models, time-of-day sun, and queued model imports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D scene.
    /// - `f32` - Fixed simulation timestep in seconds.
    /// - `&InputState` - Real-time polled keyboard/pointer state.
    fn fixed_update(&mut self, dt: f32, input: &InputState) {
        let prev_world_rev: u64 = self.get_world().get_world_revision();
        let signals: Engine3dSignals = self.active_signals();
        let req_seq: u64 = signals.get_engine3d_import_queue().get_untracked();
        if req_seq != self.get_last_import_seq() {
            self.set_last_import_seq(req_seq);
            let is_obj: bool = req_seq % 2 == 1;
            let z_pos: f32 = -4.0 - ((req_seq % 5) as f32) * 8.0;
            let x_pos: f32 = if is_obj { -5.5 } else { 5.5 };
            let import_res: Result<ImportedModel3D, String> = if is_obj {
                self.get_mut_world().import_model(
                    ModelFormat::Obj,
                    SAMPLE_OBJ_MONUMENT,
                    Transform3D::new(Vec3::new(x_pos, 0.0, z_pos), 0.0, Vec3::splat(1.0)),
                    PbrMaterial::pbr(Color::hex(0xF59E0B), 0.9, 0.14, 0.72),
                    0.85,
                )
            } else {
                self.get_mut_world().import_model(
                    ModelFormat::GltfJson,
                    SAMPLE_GLTF_TOWER,
                    Transform3D::new(Vec3::new(x_pos, 0.0, z_pos), 0.0, Vec3::splat(1.0)),
                    PbrMaterial::pbr(Color::hex(0x38BDF8), 0.85, 0.12, 0.80),
                    -0.70,
                )
            };
            if let Ok(info) = import_res {
                let msg: String = format!(
                    "Imported {} ({:?}): {} verts, {} tris (LOD0+LOD1 + BVH rebuilt)",
                    info.get_name(),
                    info.get_format(),
                    info.get_total_vertices(),
                    info.get_total_triangles()
                );
                let _: bool = signals.get_engine3d_import_status().set_if_changed(msg);
            }
        }
        let atmo_idx: usize = signals.get_engine3d_atmosphere_idx().get_untracked();
        if atmo_idx != self.get_last_atmosphere_idx() {
            self.set_last_atmosphere_idx(atmo_idx);
            let preset_hour: f32 = self
                .get_mut_world()
                .apply_atmosphere_preset(atmo_idx.min(3) as u8);
            let synced_tod: u8 = self.get_world().time_of_day_preset().as_u8();
            let synced_weather: u8 = self.get_world().weather_preset().as_u8();
            self.set_last_time_preset_idx(synced_tod);
            self.set_last_weather_idx(synced_weather);
            let _: bool = signals
                .get_engine3d_time_preset_idx()
                .set_if_changed(synced_tod);
            let _: bool = signals
                .get_engine3d_weather_idx()
                .set_if_changed(synced_weather);
            let _: bool = signals
                .get_engine3d_time_of_day()
                .set_if_changed(preset_hour);
            self.get_mut_gpu_target().mark_hud_dirty();
        } else {
            let tod_idx: u8 = signals.get_engine3d_time_preset_idx().get_untracked();
            if tod_idx != self.get_last_time_preset_idx() {
                self.set_last_time_preset_idx(tod_idx);
                let preset_hour: f32 = self
                    .get_mut_world()
                    .set_time_of_day_preset(TimeOfDayPreset3D::from_u8(tod_idx));
                let _: bool = signals
                    .get_engine3d_time_of_day()
                    .set_if_changed(preset_hour);
                self.get_mut_gpu_target().mark_hud_dirty();
            } else {
                let hour: f32 = signals.get_engine3d_time_of_day().get_untracked();
                if (hour - self.get_world().get_sun().get_time_of_day()).abs() > 0.05 {
                    self.get_mut_world()
                        .set_sun(DirectionalLight3D::from_time_of_day(hour));
                }
            }
            let weather_idx: u8 = signals.get_engine3d_weather_idx().get_untracked();
            if weather_idx != self.get_last_weather_idx() {
                self.set_last_weather_idx(weather_idx);
                self.get_mut_world()
                    .set_weather_preset(WeatherPreset3D::from_u8(weather_idx));
                let synced_hour: f32 = self.get_world().get_sun().get_time_of_day();
                let _: bool = signals
                    .get_engine3d_time_of_day()
                    .set_if_changed(synced_hour);
                self.get_mut_gpu_target().mark_hud_dirty();
            }
        }
        let mods: Modifiers = input.get_modifiers();
        let no_mods: bool = !mods.get_ctrl() && !mods.get_meta() && !mods.get_alt();
        let allow_shortcuts: bool =
            no_mods && (EuvOverlayStack::active_count() == 0 || EuvOverlayStack::has_fullscreen());
        if allow_shortcuts {
            if input.is_key_just_pressed(KeyCode::Character('c'))
                || input.is_key_just_pressed(KeyCode::Character('C'))
            {
                let next_cam: u8 = self.get_mut_world().cycle_car_camera_mode().as_u8();
                let _: bool = signals.get_engine3d_camera_mode().set_if_changed(next_cam);
                self.get_mut_gpu_target().mark_hud_dirty();
            }
            if input.is_key_just_pressed(KeyCode::Character('k'))
                || input.is_key_just_pressed(KeyCode::Character('K'))
            {
                let next_cam: u8 = self.get_mut_world().cycle_city_camera_mode().as_u8();
                let _: bool = signals.get_engine3d_camera_mode().set_if_changed(next_cam);
                self.get_mut_gpu_target().mark_hud_dirty();
            }
            if input.is_key_just_pressed(KeyCode::Character('t'))
                || input.is_key_just_pressed(KeyCode::Character('T'))
            {
                let next_tod: TimeOfDayPreset3D = self.get_mut_world().cycle_time_of_day_preset();
                let tod_idx: u8 = next_tod.as_u8();
                let hour_now: f32 = self.get_world().get_sun().get_time_of_day();
                self.set_last_time_preset_idx(tod_idx);
                let _: bool = signals
                    .get_engine3d_time_preset_idx()
                    .set_if_changed(tod_idx);
                let _: bool = signals.get_engine3d_time_of_day().set_if_changed(hour_now);
                self.get_mut_gpu_target().mark_hud_dirty();
            }
            if input.is_key_just_pressed(KeyCode::Character('y'))
                || input.is_key_just_pressed(KeyCode::Character('Y'))
            {
                let next_weather: WeatherPreset3D = self.get_mut_world().cycle_weather_preset();
                let weather_idx: u8 = next_weather.as_u8();
                self.set_last_weather_idx(weather_idx);
                let _: bool = signals
                    .get_engine3d_weather_idx()
                    .set_if_changed(weather_idx);
                self.get_mut_gpu_target().mark_hud_dirty();
            }
            if input.is_key_just_pressed(KeyCode::Character('p'))
                || input.is_key_just_pressed(KeyCode::Character('P'))
            {
                let next_paused: bool = !self.get_paused();
                self.set_paused(next_paused);
                self.get_mut_gpu_target().mark_hud_dirty();
            }
            if input.is_key_just_pressed(KeyCode::Character('f'))
                || input.is_key_just_pressed(KeyCode::Character('F'))
            {
                let fs_sig: Signal<bool> = signals.get_engine3d_fullscreen_open();
                let next_open: bool = !fs_sig.get_untracked();
                let _: bool = fs_sig.set_if_changed(next_open);
            }
            if input.is_key_just_pressed(KeyCode::Character('v'))
                || input.is_key_just_pressed(KeyCode::Character('V'))
            {
                let vehicle_sig: Signal<usize> = signals.get_engine3d_vehicle_idx();
                let next_vehicle: usize = vehicle_sig.get_untracked().wrapping_add(1) % 2;
                let _: bool = vehicle_sig.set_if_changed(next_vehicle);
            }
            if input.is_key_just_pressed(KeyCode::Character('1')) {
                let _: bool = signals.get_engine3d_vehicle_idx().set_if_changed(0);
            }
            if input.is_key_just_pressed(KeyCode::Character('2')) {
                let _: bool = signals.get_engine3d_vehicle_idx().set_if_changed(1);
            }
            if input.is_key_just_pressed(KeyCode::Character('r'))
                || input.is_key_just_pressed(KeyCode::Character('R'))
            {
                self.set_paused(false);
                let _: bool = self.get_mut_world().reset_player_vehicle();
            }
        }
        let vehicle_idx: usize = signals.get_engine3d_vehicle_idx().get_untracked();
        let vehicle_changed: bool = vehicle_idx != self.get_last_vehicle_idx();
        if vehicle_changed {
            let target_style: HeroVehicleStyle = if vehicle_idx == 1 {
                HeroVehicleStyle::ShelbyCobra
            } else {
                HeroVehicleStyle::AventadorV12
            };
            let _: bool = self.get_mut_world().set_hero_vehicle_style(target_style);
            self.set_last_vehicle_idx(vehicle_idx);
        }
        let cam_mode: u8 = signals.get_engine3d_camera_mode().get_untracked();
        let cam_cut: bool = cam_mode != self.get_last_camera_mode();
        if cam_mode != self.get_world().get_camera_mode() {
            self.get_mut_world().set_camera_mode(cam_mode);
        }
        self.set_last_camera_mode(cam_mode);
        let mut effective_input: InputState = *input;
        if signals.get_engine3d_touch_boost().get_untracked() {
            effective_input.set_virtual_boost(true);
        }
        if signals.get_engine3d_touch_drift().get_untracked() {
            effective_input.set_virtual_drift(true);
        }
        let is_paused: bool = self.get_paused();
        let (
            speed_kmh,
            boost_pct,
            drive_state,
            speed_mps,
            active_gear,
            boost_active,
            boost_spool,
            backfire_active,
            drift_slip,
            cam_shake,
            on_water,
        ): (u16, u8, u8, f32, u8, bool, f32, bool, f32, f32, bool) = {
            let Self { world, actions, .. } = self;
            if !is_paused {
                world.step_simulation(dt, &effective_input, actions);
            } else if cam_cut || vehicle_changed {
                let idle_in: InputState = InputState::new();
                world.step_simulation(0.0001, &idle_in, actions);
            }
            let kmh: u16 = world.player_speed_kmh().round().clamp(0.0, 999.0) as u16;
            let pct: u8 = (world.player_boost_charge() * 100.0)
                .round()
                .clamp(0.0, 100.0) as u8;
            let fwd_mps: f32 = world.player_forward_speed_mps();
            let reverse_active: bool = fwd_mps < -0.5;
            let is_boost: bool = world.player_boost_active();
            let is_drift: bool = world.player_drift_active();
            let state_bits: u8 = u8::from(is_boost)
                | (u8::from(is_drift) << 1)
                | (u8::from(reverse_active) << 2)
                | (u8::from(is_paused) << 3);
            let slip_norm: f32 = if is_drift {
                (world.player_drift_slip_angle_rad().abs() / 0.55)
                    .max(0.35)
                    .clamp(0.0, 1.0)
            } else {
                (world.player_drift_slip_angle_rad().abs() / 0.75).clamp(0.0, 1.0)
            };
            (
                kmh,
                pct,
                state_bits,
                world.player_speed_mps(),
                world.player_active_gear(),
                is_boost,
                world.player_boost_spool(),
                world.player_backfire_active(),
                slip_norm,
                world.player_camera_shake(),
                world.player_on_water(),
            )
        };
        if is_paused {
            self.get_game_audio().silence_and_pause();
        } else {
            let safe_dt: f32 = dt.clamp(0.004, 0.05);
            let brake_cd: f32 = (self.get_brake_sfx_cooldown() - safe_dt).max(0.0);
            let coll_cd: f32 = (self.get_collision_sfx_cooldown() - safe_dt).max(0.0);
            self.set_brake_sfx_cooldown(brake_cd);
            self.set_collision_sfx_cooldown(coll_cd);
            let prev_gear: u8 = self.get_prev_gear();
            let prev_boost: bool = self.get_prev_boost_active();
            let prev_backfire: bool = self.get_prev_backfire_active();
            let prev_speed: f32 = self.get_prev_speed_mps();
            let prev_shake: f32 = self.get_prev_camera_shake();
            let decel_mps2: f32 = (prev_speed - speed_mps) / safe_dt;
            let throttle_norm: f32 = if effective_input.is_key_down(KeyCode::Character('w'))
                || effective_input.is_key_down(KeyCode::Character('W'))
                || effective_input.is_key_down(KeyCode::ArrowUp)
                || boost_active
            {
                1.0
            } else if speed_mps > 2.0 {
                0.32
            } else {
                0.08
            };
            let gear_top_kmh: f32 = match active_gear {
                1 => 62.0,
                2 => 108.0,
                3 => 155.0,
                4 => 205.0,
                5 => 255.0,
                _ => 320.0,
            };
            let gear_floor_kmh: f32 = match active_gear {
                1 => 0.0,
                2 => 42.0,
                3 => 82.0,
                4 => 126.0,
                5 => 172.0,
                _ => 218.0,
            };
            let gear_span: f32 = (gear_top_kmh - gear_floor_kmh).max(20.0);
            let rpm_norm: f32 = (0.14
                + ((speed_kmh as f32 - gear_floor_kmh) / gear_span).clamp(0.0, 1.0) * 0.80
                + if boost_active { 0.08 } else { 0.0 })
            .clamp(0.08, 1.0);
            let cylinders: u8 = if vehicle_idx == 1 { 8 } else { 12 };
            let wind_norm: f32 = ((speed_kmh as f32 - 35.0) / 230.0).clamp(0.0, 1.0);
            let water_slosh_norm: f32 = if on_water {
                (speed_mps / 30.0).clamp(0.2, 1.0)
            } else {
                0.0
            };
            let next_dist: f32 = self.get_checkpoint_dist_m() + speed_mps.abs() * safe_dt;
            if next_dist >= 240.0 {
                self.set_checkpoint_dist_m(next_dist - 240.0);
                self.get_mut_audio_bus()
                    .play(SoundCue::Checkpoint, 0.62, 0.0, 1.0);
            } else {
                self.set_checkpoint_dist_m(next_dist);
            }
            if active_gear != prev_gear && speed_kmh > 12 {
                let shift_pitch: f32 = if active_gear > prev_gear { 1.12 } else { 0.86 };
                self.get_mut_audio_bus()
                    .play(SoundCue::GearShift, 0.68, 0.0, shift_pitch);
            }
            if boost_active && !prev_boost {
                self.get_mut_audio_bus()
                    .play(SoundCue::TurboBoost, 0.78, 0.0, 1.0);
            }
            if backfire_active && !prev_backfire {
                self.get_mut_audio_bus()
                    .play(SoundCue::ExhaustBackfire, 0.74, 0.0, 1.0);
            }
            if decel_mps2 > 14.0 && speed_kmh > 30 && brake_cd <= 0.0 {
                self.get_mut_audio_bus()
                    .play(SoundCue::BrakeScreech, 0.54, 0.0, 1.0);
                self.set_brake_sfx_cooldown(0.55);
            }
            if cam_shake > prev_shake + 0.14 && cam_shake > 0.22 && coll_cd <= 0.0 {
                let impact_vol: f32 = (0.45 + cam_shake * 0.55).clamp(0.45, 0.95);
                self.get_mut_audio_bus()
                    .play(SoundCue::CarCollision, impact_vol, 0.0, 0.95);
                self.set_collision_sfx_cooldown(0.28);
            }
            if cam_cut || vehicle_changed {
                self.get_mut_audio_bus()
                    .play(SoundCue::UiClick, 0.45, 0.0, 1.05);
            }
            self.set_prev_gear(active_gear);
            self.set_prev_boost_active(boost_active);
            self.set_prev_backfire_active(backfire_active);
            self.set_prev_speed_mps(speed_mps);
            self.set_prev_camera_shake(cam_shake);
            let audio_session: GameAudioSession = self.get_game_audio().clone();
            audio_session.set_continuous_bed(ContinuousAudioBed::racing(
                rpm_norm,
                throttle_norm,
                boost_spool,
                cylinders,
                if speed_kmh > 15 { drift_slip } else { 0.0 },
                wind_norm,
                water_slosh_norm,
            ));
            let _: usize = audio_session.ingest_bus(self.get_mut_audio_bus());
            let _: usize = audio_session.pump_frame(safe_dt);
        }
        let _: bool = signals.get_engine3d_speed_kmh().set_if_changed(speed_kmh);
        let _: bool = signals.get_engine3d_boost_pct().set_if_changed(boost_pct);
        let _: bool = signals
            .get_engine3d_drive_state()
            .set_if_changed(drive_state);
        if speed_kmh != self.get_last_hud_speed_kmh()
            || drive_state != self.get_last_hud_drive_state()
        {
            self.set_last_hud_speed_kmh(speed_kmh);
            self.set_last_hud_drive_state(drive_state);
            self.get_mut_gpu_target().mark_hud_dirty();
        }
        let next_tick: u64 = self.get_ticks().saturating_add(1);
        self.set_ticks(next_tick);
        let world_changed: bool =
            cam_cut || self.get_world().get_world_revision() != prev_world_rev;
        if cam_cut {
            let Self {
                world, snapshots, ..
            } = self;
            snapshots.capture_discontinuous_into(|dst: &mut World3DSnapshot| {
                dst.capture_dynamic_into(world, next_tick, true, &[], &[]);
            });
        } else {
            let Self {
                world, snapshots, ..
            } = self;
            snapshots.capture_into(|dst: &mut World3DSnapshot| {
                dst.capture_dynamic_into(world, next_tick, false, &[], &[]);
            });
        }
        if world_changed {
            self.get_mut_gpu_target().mark_world_dirty();
        }
    }

    /// Updates smoothed FPS telemetry for the 3D HUD overlay without dirtying the 3D world render target.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D scene.
    /// - `f32` - Real frame delta time in seconds.
    /// - `&InputState` - Current polled input snapshot.
    fn update(&mut self, dt: f32, _input: &InputState) {
        if dt > HUD_MIN_FRAME_DT_SECS {
            if !self.get_fps_wake_discarded() {
                self.set_fps_wake_discarded(true);
                return;
            }
            let next_secs: f32 = self.get_fps_window_secs() + dt;
            let next_frames: u32 = self.get_fps_window_frames().saturating_add(1);
            if next_secs >= HUD_FPS_WINDOW_SECS {
                let measured: f32 = ((next_frames as f32) / next_secs).max(0.1);
                let rounded: f32 = (measured * 2.0).round() * 0.5;
                self.set_smoothed_fps(rounded);
                self.set_fps_window_secs(0.0);
                self.set_fps_window_frames(0);
                self.get_mut_gpu_target().mark_hud_dirty();
            } else {
                self.set_fps_window_secs(next_secs);
                self.set_fps_window_frames(next_frames);
                if self.get_smoothed_fps() <= 0.5
                    && next_frames >= HUD_FPS_PROVISIONAL_MIN_FRAMES
                    && next_secs >= HUD_FPS_PROVISIONAL_MIN_SECS
                {
                    let provisional: f32 = ((next_frames as f32) / next_secs).max(0.1);
                    let rounded: f32 = (provisional * 2.0).round() * 0.5;
                    self.set_smoothed_fps(rounded);
                    self.get_mut_gpu_target().mark_hud_dirty();
                }
            }
        }
    }

    /// Renders the 3D open-world city with HUD-decoupled caching and overlays live telemetry HUD.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D scene.
    /// - `f32` - Interpolation alpha.
    /// - `&mut GameRenderContext<'_>` - Immediate-mode viewport draw context.
    fn render(&mut self, alpha: f32, ctx: &mut GameRenderContext<'_>) {
        let size: Size = ctx.viewport_size();
        let signals: Engine3dSignals = self.active_signals();
        let mut quality: RenderQualityConfig = signals.get_engine3d_quality().get_untracked();
        let direct_gpu_active: bool = ctx.is_direct_gpu_active();
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        if !direct_gpu_active {
            if matches!(
                quality.get_preset(),
                QualityPreset::High | QualityPreset::Ultra | QualityPreset::Cinematic
            ) {
                quality = RenderQualityConfig::from_preset(QualityPreset::Low);
            }
            let _: &mut RenderQualityConfig = quality
                .set_ray_tracing(RayTracingMode::Off)
                .set_anti_aliasing(AntiAliasingMode::Off);
        }
        let raw_user_res_scale: f32 =
            if quality.get_resolution_scale().is_finite() && quality.get_resolution_scale() > 0.0 {
                quality.get_resolution_scale().clamp(0.25, 2.0)
            } else {
                1.0
            };
        let alpha_milli: i32 = (alpha.clamp(0.0, 1.0) * 1000.0).round() as i32;
        let world_rev: u64 = self.get_gpu_target().get_world_revision();
        let alpha_matches_cached: bool =
            self.get_cached_alpha_milli() == alpha_milli || alpha_milli == 0;
        let prev_render_ms: f32 = self.get_last_render_ms();
        if prev_render_ms > 0.05 {
            let _: FramePacingTelemetry3D = self
                .get_mut_renderer()
                .apply_frame_pacing_feedback(prev_render_ms, &mut quality);
        }
        let dpr: f32 = ViewportMetrics::clamp_scale(ctx.scale_factor());
        let use_tsr_upscale: bool = !direct_gpu_active
            && quality.get_anti_aliasing() == AntiAliasingMode::Tsr
            && raw_user_res_scale < 0.99;
        let effective_res_scale: f32 = if use_tsr_upscale {
            1.0
        } else {
            raw_user_res_scale
        };
        let phys_w: u32 = ViewportMetrics::compute_lossless_physical_dim(
            f64::from(size.get_width().max(64.0)) * f64::from(effective_res_scale),
            dpr,
        );
        let phys_h: u32 = ViewportMetrics::compute_lossless_physical_dim(
            f64::from(size.get_height().max(64.0)) * f64::from(effective_res_scale),
            dpr,
        );
        let (vw, vh): (u32, u32) = (phys_w.clamp(160, 16_384), phys_h.clamp(160, 16_384));
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let (vw, vh): (u32, u32) = if !direct_gpu_active {
            let max_w: u32 = 320;
            let max_h: u32 = 180;
            if vw > max_w || vh > max_h {
                let scale_w: f32 = (max_w as f32) / (vw.max(1) as f32);
                let scale_h: f32 = (max_h as f32) / (vh.max(1) as f32);
                let fit: f32 = scale_w.min(scale_h);
                (
                    (((vw as f32) * fit).round() as u32).clamp(160, max_w),
                    (((vh as f32) * fit).round() as u32).clamp(120, max_h),
                )
            } else {
                (vw, vh)
            }
        } else {
            (vw, vh)
        };
        let next_fence: u64 = self.get_frame_fence().saturating_add(1);
        self.set_frame_fence(next_fence);
        let dst_rect: Rect = Rect::new(0.0, 0.0, size.get_width(), size.get_height());
        let can_reuse_world: bool = !self.get_gpu_target().needs_world_render()
            && self.get_cached_world_rev() == world_rev
            && self.get_cached_dims() == (vw, vh)
            && self.get_cached_quality() == quality
            && alpha_matches_cached;
        let mut blitted_pooled: bool = false;
        let mut direct_gpu_submitted: bool = false;
        let gpu_handle: GpuTextureHandle = self.get_gpu_target().get_handle();
        if direct_gpu_active {
            let render_started: MonotonicInstant = MonotonicInstant::now();
            let mesh_lib_len: usize = self.get_world().get_mesh_library().len();
            let needs_mesh_rebuild: bool = {
                let Self {
                    gpu_mesh_buffer, ..
                } = self;
                gpu_mesh_buffer.is_none() || self.get_gpu_mesh_lib_len() != mesh_lib_len
            };
            if needs_mesh_rebuild {
                let next_rev: u64 = World3D::allocate_gpu_mesh_revision();
                let (built_buf, built_ranges): (Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
                    self.get_world().build_gpu_mesh_buffer(next_rev);
                self.set_gpu_mesh_rev(next_rev);
                self.set_gpu_mesh_lib_len(mesh_lib_len);
                self.set_gpu_mesh_buffer(Some(built_buf));
                self.set_gpu_mesh_ranges(built_ranges);
            }
            let scene_pass_opt: Option<Box<GpuWorld3dScenePass>> = {
                let Self {
                    world,
                    snapshots,
                    gpu_mesh_buffer,
                    gpu_mesh_ranges,
                    ..
                } = self;
                gpu_mesh_buffer
                    .as_ref()
                    .map(|mesh_buf: &Arc<GpuWorld3dMeshBuffer>| {
                        let mut recycled_pass: Box<GpuWorld3dScenePass> =
                            GameRenderContext::take_recycled_world3d_scene_pass();
                        world.build_gpu_scene_pass_into(
                            snapshots,
                            alpha,
                            (vw, vh),
                            &quality,
                            (mesh_buf, gpu_mesh_ranges.as_slice()),
                            &mut recycled_pass,
                        );
                        recycled_pass
                    })
            };
            if let Some(scene_pass) = scene_pass_opt {
                let inst_count: usize = scene_pass.get_instances().len();
                let batch_count: usize = scene_pass.get_draw_batches().len();
                let tri_count: usize = scene_pass
                    .get_draw_batches()
                    .iter()
                    .map(|range: &GpuWorld3dMeshRange| {
                        ((range.get_vertex_count() as usize) / 3)
                            .saturating_mul(range.get_instance_count() as usize)
                    })
                    .sum();
                ctx.submit_gpu_scene_pass(dst_rect, DirectGpuScenePass::World3d(scene_pass));
                let measured_ms: f32 = render_started.elapsed_ms() as f32;
                self.set_last_render_ms(measured_ms);
                let last_stats: &mut RenderStats3D = self.get_mut_renderer().get_mut_last_stats();
                last_stats.set_render_width(vw);
                last_stats.set_render_height(vh);
                last_stats.set_visible_objects(inst_count);
                last_stats.set_instanced_batches(batch_count);
                last_stats.set_triangles_drawn(tri_count);
                let hud_rev: u64 = self.get_gpu_target().get_hud_revision();
                let target: &mut GpuCompositeTarget = self.get_mut_gpu_target();
                target.set_presented_world_revision(world_rev);
                target.set_presented_hud_revision(hud_rev);
                blitted_pooled = true;
                direct_gpu_submitted = true;
            }
        } else if gpu_handle.is_valid() && ctx.composite_gpu_texture(dst_rect, gpu_handle) {
            let _: Option<GpuCompositeDescriptor> = self
                .get_mut_gpu_target()
                .record_composite_present(next_fence);
            blitted_pooled = true;
        } else if can_reuse_world {
            let reused_ref: Option<PooledFrameRef> = {
                let Self {
                    cached_world_frame, ..
                } = self;
                cached_world_frame.clone()
            };
            if let Some(cached_ref) = reused_ref {
                ctx.blit_pooled_frame_ref(dst_rect, &cached_ref);
                let hud_rev: u64 = self.get_gpu_target().get_hud_revision();
                let next_reuse: u64 = self
                    .get_gpu_target()
                    .get_hud_only_reuses()
                    .saturating_add(1);
                let target: &mut GpuCompositeTarget = self.get_mut_gpu_target();
                target.set_presented_hud_revision(hud_rev);
                target.set_hud_only_reuses(next_reuse);
                blitted_pooled = true;
            }
        }
        if !blitted_pooled {
            self.set_cached_world_frame(None);
            let render_started: MonotonicInstant = MonotonicInstant::now();
            let mut cpu_render_quality: RenderQualityConfig = quality;
            if !use_tsr_upscale {
                cpu_render_quality.set_resolution_scale(1.0);
            }
            let pooled_lease: Option<PooledFrameLease> = {
                let Self {
                    world,
                    renderer,
                    snapshots,
                    frame_pool,
                    ..
                } = self;
                if use_tsr_upscale {
                    renderer.render_world_interpolated_tsr_into_pool(
                        world,
                        snapshots,
                        alpha,
                        (vw, vh),
                        &cpu_render_quality,
                        (frame_pool, next_fence),
                    )
                } else {
                    renderer.render_world_interpolated_into_pool(
                        world,
                        snapshots,
                        alpha,
                        (vw, vh),
                        &cpu_render_quality,
                        (frame_pool, next_fence),
                    )
                }
            };
            if let Some(lease) = pooled_lease {
                ctx.blit_pooled_frame(dst_rect, &lease);
                let cached_ref: PooledFrameRef = lease.to_frame_ref();
                lease.submit_in_flight();
                let _: usize = self.get_frame_pool().retire_fence(next_fence);
                self.set_cached_world_frame(Some(cached_ref));
                blitted_pooled = true;
            }
            if !blitted_pooled {
                let frame_img: ImageBuffer = {
                    let Self {
                        world, renderer, ..
                    } = self;
                    renderer.render_world(world, vw, vh, &cpu_render_quality)
                };
                ctx.draw_image(dst_rect, frame_img);
            }
            let measured_ms: f32 = render_started.elapsed_ms() as f32;
            self.set_last_render_ms(measured_ms);
            self.set_cached_world_rev(world_rev);
            self.set_cached_dims((vw, vh));
            self.set_cached_quality(quality);
            self.set_cached_alpha_milli(alpha_milli);
            let hud_rev: u64 = self.get_gpu_target().get_hud_revision();
            let target: &mut GpuCompositeTarget = self.get_mut_gpu_target();
            target.set_presented_world_revision(world_rev);
            target.set_presented_hud_revision(hud_rev);
        }
        let stats: RenderStats3D = self.get_renderer().get_last_stats();
        let fps: f32 = self.get_smoothed_fps();
        let exp_val: f32 = self.get_renderer().get_adapted_exposure();
        let aa_tag: &str = match quality.get_anti_aliasing() {
            AntiAliasingMode::Tsr => HUD_AA_TSR,
            AntiAliasingMode::Taa => HUD_AA_TAA,
            AntiAliasingMode::Fxaa => HUD_AA_FXAA,
            AntiAliasingMode::Off => HUD_AA_OFF,
        };
        let compact_hud: bool = size.get_width() < 520.0;
        let render_ms: f32 = self.get_last_render_ms();
        let rays_k: f32 = (stats.get_rays_traced() as f32) * 0.001;
        let tris_k: f32 = (stats.get_triangles_drawn() as f32) * 0.001;
        let speed_kmh: u16 = self.get_last_hud_speed_kmh();
        let drive_bits: u8 = self.get_last_hud_drive_state();
        let drive_tag: &str = if (drive_bits & 8) != 0 {
            GAME3D_DRIVE_STATE_PAUSED
        } else if (drive_bits & 3) == 3 {
            GAME3D_DRIVE_STATE_BOOST_DRIFT
        } else if (drive_bits & 1) != 0 {
            GAME3D_DRIVE_STATE_BOOST
        } else if (drive_bits & 2) != 0 {
            GAME3D_DRIVE_STATE_DRIFT
        } else if (drive_bits & 4) != 0 {
            GAME3D_DRIVE_STATE_REVERSE
        } else {
            GAME3D_DRIVE_STATE_CRUISE
        };
        let cam_label: &str = self.get_world().camera_mode_label();
        let time_label: &str = self.get_world().time_of_day_label();
        let weather_label: &str = self.get_world().weather_label();
        let hud_text: String = if direct_gpu_submitted {
            if compact_hud {
                format!("{speed_kmh} km/h · {drive_tag} · {cam_label} · {fps:.0} FPS",)
            } else {
                format!(
                    "{speed_kmh} km/h · {drive_tag} · {cam_label} · {time_label} · {weather_label} · {fps:.0} FPS · GPU PBR {:?} · {}x{} · {render_ms:.2}ms · {tris_k:.1}k tris · Exp {exp_val:.2}",
                    quality.get_preset(),
                    stats.get_render_width(),
                    stats.get_render_height(),
                )
            }
        } else if compact_hud {
            format!("{speed_kmh} km/h · {drive_tag} · {cam_label} · {fps:.0} FPS",)
        } else {
            format!(
                "{speed_kmh} km/h · {drive_tag} · {cam_label} · {time_label} · {weather_label} · {fps:.0} FPS · {:?} {aa_tag} · {}x{} · {render_ms:.1}ms · {rays_k:.1}k rays · Exp {exp_val:.2}",
                quality.get_preset(),
                stats.get_render_width(),
                stats.get_render_height(),
            )
        };
        let max_hud_w: f32 = (size.get_width() - 20.0).max(160.0);
        let max_text_w: f32 = (max_hud_w - 16.0).max(80.0);
        let mut hud_style: TextStyle = TextStyle::default();
        hud_style.set_font_size(10.5);
        hud_style.set_overflow(TextOverflow::Wrap);
        let measured: Size =
            DeterministicTextMeasurer.measure_size(&hud_text, hud_style, Some(max_text_w));
        let hud_w: f32 = (measured.get_width().ceil() + 20.0).clamp(160.0, max_hud_w);
        let hud_h: f32 = (measured.get_height().ceil() + 11.0).max(26.0);
        let hud_y: f32 = (size.get_height() - hud_h - 10.0).max(48.0);
        let hud_rect: Rect = Rect::new(10.0, hud_y, hud_w, hud_h);
        ctx.fill_rounded_rect(hud_rect, Color::rgba(9, 13, 24, 212), 8.0);
        ctx.stroke_rounded_rect(hud_rect, 1.0, Color::rgba(148, 163, 184, 72), 8.0);
        let text_rect: Rect = Rect::new(
            18.0,
            hud_y + 5.5,
            (hud_w - 16.0).max(0.0),
            (hud_h - 9.0).max(0.0),
        );
        ctx.draw_text_in_rect(
            text_rect,
            hud_text,
            10.5,
            Color::hex(0xE2E8F0),
            TextOverflow::Wrap,
        );
    }
}

/// Public showcase application lifecycle, capture, and automation entrypoints on `ShowcaseState`.
impl ShowcaseState {
    /// Creates a configured showcase application and reactive state for `headless` and `mode`.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, boots with `HeadlessPlatform`.
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<(App, Self), PlatformError>` - Initialized showcase app and state.
    pub fn create_app(headless: bool, mode: RenderMode) -> Result<(App, Self), PlatformError> {
        create_showcase_app(headless, mode)
    }

    /// Runs a deterministic single-frame headless smoke test of the showcase application.
    ///
    /// # Arguments
    ///
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Rendered frame statistics.
    pub fn run_headless_smoke(mode: RenderMode) -> Result<FrameStats, PlatformError> {
        run_headless_smoke(mode)
    }

    /// Captures showcase screenshots into `out_dir` across standard pages and themes.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination screenshot directory.
    ///
    /// # Returns
    ///
    /// - `Result<usize, PlatformError>` - Number of captured screenshots.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_screenshots(out_dir: &Path) -> Result<usize, PlatformError> {
        capture_showcase_screenshots(out_dir)
    }

    /// Dispatches an `euv://` automation URI against `app` and `state`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Active EUV application runtime.
    /// - `&Self` - Active showcase state.
    /// - `&str` - Automation URI string.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Serialized `AiSchemaResponse` JSON when handled.
    #[cfg(any(debug_assertions, feature = "devtools", test))]
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub fn dispatch_automation_uri(app: &mut App, state: &Self, uri: &str) -> Option<String> {
        dispatch_automation_uri(app, state, uri)
    }

    /// Reports whether the active showcase view has an unpaused game viewport requiring continuous frames.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active EUV application runtime.
    /// - `&Self` - Active showcase state.
    /// - `&mut Vec<Rect>` - Reusable scratch buffer for viewport bounds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when continuous frame stepping is needed.
    #[must_use]
    pub fn has_active_game_viewport(app: &App, state: &Self, scratch: &mut Vec<Rect>) -> bool {
        showcase_has_active_game_viewport(app, state, scratch)
    }

    /// Synchronizes adaptive render telemetry into showcase signals whenever metrics change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active showcase state.
    /// - `&mut App` - Active EUV application runtime.
    /// - `&mut Option<ShowcaseAdaptiveSyncKey>` - Deduplication key updated in place.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when signals were updated.
    pub fn sync_adaptive_if_changed(
        state: &Self,
        app: &mut App,
        last_key: &mut Option<ShowcaseAdaptiveSyncKey>,
    ) -> bool {
        sync_showcase_adaptive_if_changed(state, app, last_key)
    }

    /// Mounts the reactive showcase root shell node tree for `state`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active showcase state.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root container handle.
    pub fn mount_root(state: &Self) -> NodeId {
        mount_showcase_root(state)
    }

    /// Creates a showcase app with default `RenderMode::Auto`.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, boots with `HeadlessPlatform`.
    ///
    /// # Returns
    ///
    /// - `Result<(App, Self), PlatformError>` - Initialized showcase app and state.
    pub fn create_app_default(headless: bool) -> Result<(App, Self), PlatformError> {
        create_showcase_app_default(headless)
    }

    /// Creates a showcase app with an injected storage handle and initial system theme.
    ///
    /// # Arguments
    ///
    /// - `PlatformStorageHandle` - Persistent key-value storage handle.
    /// - `bool` - Initial system dark mode preference.
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<(App, Self), PlatformError>` - Initialized showcase app and state.
    pub fn create_app_with_storage(
        storage: PlatformStorageHandle,
        system_prefers_dark: bool,
        mode: RenderMode,
    ) -> Result<(App, Self), PlatformError> {
        create_showcase_app_with_storage(storage, system_prefers_dark, mode)
    }

    /// Creates a showcase app targeting a simulated `PlatformKind`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Simulated target platform kind.
    /// - `RenderMode` - Requested rendering pipeline mode.
    ///
    /// # Returns
    ///
    /// - `Result<(App, Self), PlatformError>` - Initialized showcase app and state.
    pub fn create_app_for_platform(
        platform: PlatformKind,
        mode: RenderMode,
    ) -> Result<(App, Self), PlatformError> {
        create_showcase_app_for_platform(platform, mode)
    }

    /// Creates a showcase app targeting a simulated `PlatformKind` and explicit viewport metrics.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Simulated target platform kind.
    /// - `RenderMode` - Requested rendering pipeline mode.
    /// - `u32` - Logical viewport width.
    /// - `u32` - Logical viewport height.
    /// - `f32` - Initial DPI scale factor.
    /// - `SafeAreaInsets` - Simulated safe-area insets.
    ///
    /// # Returns
    ///
    /// - `Result<(App, Self), PlatformError>` - Initialized showcase app and state.
    pub fn create_app_for_platform_with_viewport(
        platform: PlatformKind,
        mode: RenderMode,
        logical_width: u32,
        logical_height: u32,
        initial_scale: f32,
        safe_area: SafeAreaInsets,
    ) -> Result<(App, Self), PlatformError> {
        create_showcase_app_for_platform_with_viewport(
            platform,
            mode,
            logical_width,
            logical_height,
            initial_scale,
            safe_area,
        )
    }

    /// Normalizes a raw browser URL hash against static showcase routes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `window.location.hash` string.
    ///
    /// # Returns
    ///
    /// - `String` - Canonical known showcase route path.
    #[must_use]
    pub fn normalize_web_hash_route(raw_hash: &str) -> String {
        normalize_web_hash_route(raw_hash)
    }

    /// Resolves a raw browser URL hash against static routes and an optional dynamic hub.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw `window.location.hash` string.
    /// - `Option<&DynamicUpdateHub>` - Optional live dynamic hub.
    ///
    /// # Returns
    ///
    /// - `String` - Canonical known route path.
    #[must_use]
    pub fn resolve_web_hash_route(raw_hash: &str, hub: Option<&DynamicUpdateHub>) -> String {
        resolve_web_hash_route(raw_hash, hub)
    }

    /// Applies browser history hash navigation onto `app` and `state`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Active EUV application runtime.
    /// - `&Self` - Active showcase state.
    /// - `&str` - Raw `window.location.hash` string.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized route path applied to `state`.
    pub fn apply_history_route(app: &mut App, state: &Self, raw_hash: &str) -> String {
        apply_showcase_history_route(app, state, raw_hash)
    }

    /// Reports whether a browser DOM keystroke belongs to an active IME composition.
    ///
    /// # Arguments
    ///
    /// - `bool` - DOM `isComposing` flag.
    /// - `&str` - DOM `key` value.
    /// - `u32` - DOM `keyCode` value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when consumed by IME composition.
    #[must_use]
    pub fn web_is_ime_composition_key(is_composing: bool, key: &str, key_code: u32) -> bool {
        web_is_ime_composition_key(is_composing, key, key_code)
    }

    /// Reports whether a browser `keydown` should also emit `WindowEvent::TextInput`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether the hidden IME proxy input is active.
    /// - `Modifiers` - Active keyboard modifiers.
    /// - `&str` - DOM `key` value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when printable text input should be dispatched.
    #[must_use]
    pub fn web_should_dispatch_text_input(ime_active: bool, mods: Modifiers, key: &str) -> bool {
        web_should_dispatch_text_input(ime_active, mods, key)
    }

    /// Maps browser DOM `key` and `code` strings into a normalized `KeyCode`.
    ///
    /// # Arguments
    ///
    /// - `&str` - DOM `KeyboardEvent.key`.
    /// - `&str` - DOM `KeyboardEvent.code`.
    ///
    /// # Returns
    ///
    /// - `KeyCode` - Normalized `euv` key code.
    #[must_use]
    pub fn map_web_dom_key(key: &str, code_str: &str) -> KeyCode {
        map_web_dom_key(key, code_str)
    }

    /// Resolves the live Web presentation path label from rendered `FrameStats`.
    ///
    /// # Arguments
    ///
    /// - `&FrameStats` - Frame telemetry from `App::step_game_frame`.
    /// - `bool` - Whether `App::is_idle()` reported an idle tick.
    ///
    /// # Returns
    ///
    /// - `Option<ShowcaseWebPresentationPath>` - Updated presentation path when rendered.
    #[must_use]
    pub fn resolve_web_live_presentation_path(
        stats: &FrameStats,
        is_idle: bool,
    ) -> Option<ShowcaseWebPresentationPath> {
        resolve_web_live_presentation_path(stats, is_idle)
    }

    /// Builds a preset `World3D` scene and provenance string for Blender Studio.
    ///
    /// # Arguments
    ///
    /// - `BlenderStudioPreset` - Selected studio preset.
    ///
    /// # Returns
    ///
    /// - `(World3D, String)` - Loaded `World3D` scene and format provenance summary.
    #[must_use]
    pub fn build_studio_preset_world(preset: BlenderStudioPreset) -> (World3D, String) {
        build_studio_preset_world(preset)
    }

    /// Mounts the currently active showcase route view.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active showcase state.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted page container handle.
    pub fn mount_active_route(state: &Self, tokens: ThemeTokens) -> NodeId {
        mount_active_route(state, tokens)
    }

    /// Returns the peak concurrent stress-lab runner count observed in this process.
    ///
    /// # Returns
    ///
    /// - `usize` - Maximum concurrent runner count.
    #[must_use]
    pub fn stress_peak_concurrent_runners() -> usize {
        stress_peak_concurrent_runners()
    }

    /// Returns the active stress-lab runner count in this process.
    ///
    /// # Returns
    ///
    /// - `usize` - Active runner count.
    #[must_use]
    pub fn stress_active_runners() -> usize {
        stress_active_runners()
    }

    /// Executes a single stress-lab scenario through the serial queue.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state.
    /// - `&str` - Scenario identifier.
    pub fn execute_stress_case(state: &Self, scenario_id: &str) {
        execute_stress_case(state, scenario_id);
    }

    /// Allocates a hidden standby `<canvas>` for zero-flicker presentation switching on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `ShowcaseWebPresentationPath` - Target presentation backend.
    /// - `u32` - Physical canvas width.
    /// - `u32` - Physical canvas height.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when standby canvas pre-warming began.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[must_use]
    pub fn web_begin_independent_canvas_switch(
        target: ShowcaseWebPresentationPath,
        width: u32,
        height: u32,
    ) -> bool {
        web_begin_independent_canvas_switch(target, width, height)
    }

    /// Commits a pre-warmed standby `<canvas>` atomically at a frame boundary on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `u32` - Expected physical width.
    /// - `u32` - Expected physical height.
    /// - `u64` - Expected scene revision.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the atomic swap committed.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[must_use]
    pub fn web_commit_independent_canvas_switch(
        expected_width: u32,
        expected_height: u32,
        expected_scene_version: u64,
    ) -> bool {
        web_commit_independent_canvas_switch(
            expected_width,
            expected_height,
            expected_scene_version,
        )
    }

    /// Executes a batch of stress-lab scenarios serially through the queue.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Reactive showcase state.
    /// - `&[&str]` - Ordered scenario identifiers.
    pub fn execute_stress_batch(state: &Self, ids: &[&str]) {
        execute_stress_batch(state, ids);
    }
}
