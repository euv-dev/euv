use super::*;

/// Default application configuration with light white background.
impl Default for AppConfig {
    /// Creates default `AppConfig`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default application config.
    fn default() -> Self {
        Self {
            window: WindowConfig::default(),
            clear_color: COLOR_WHITE,
            retain_data_on_uninstall: true,
            mode: AppMode::default(),
        }
    }
}

/// Fluent builder helpers for `AppConfig`.
impl AppConfig {
    /// Sets the initial cold-start clear color to match `mode` (`#09090B` for dark, white for light).
    ///
    /// # Arguments
    ///
    /// - `ThemeMode` - Active or expected startup appearance mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated application configuration.
    #[must_use]
    pub fn with_theme_clear_color(mut self, mode: ThemeMode) -> Self {
        let color: Color = match mode {
            ThemeMode::Dark => APP_DARK_CLEAR_COLOR,
            ThemeMode::Light => COLOR_WHITE,
        };
        let _: &mut Self = self.set_clear_color(color);
        self
    }
}

/// Helper aggregation methods for `FramePhaseMetrics`.
impl FramePhaseMetrics {
    /// Returns the total summed duration across all recorded frame phases in microseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame phase metrics reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Sum of all recorded phase durations in microseconds.
    #[must_use]
    pub fn total_us(&self) -> u64 {
        self.get_input_us()
            .saturating_add(self.get_reactive_us())
            .saturating_add(self.get_layout_us())
            .saturating_add(self.get_paint_list_us())
            .saturating_add(self.get_raster_us())
            .saturating_add(self.get_present_us())
    }
}

/// Idle-aware telemetry sample accessors for `FrameTelemetry`.
impl FrameTelemetry {
    /// Returns the measured host callback rate in Hertz, or `None` when idle or not yet sampled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Active callback cadence in Hertz, or `None` when no sample is present.
    #[must_use]
    pub fn callback_rate_hz_sample(&self) -> Option<f32> {
        if self.get_has_callback_sample() {
            Some(self.get_callback_rate_hz())
        } else {
            None
        }
    }

    /// Returns the completed & presented frame rate in Hertz, or `None` on idle/skipped frames instead of stale FPS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Active completed frame rate in Hertz, or `None` while idle.
    #[must_use]
    pub fn completed_frame_rate_hz_sample(&self) -> Option<f32> {
        if self.get_has_completed_sample() {
            Some(self.get_completed_frame_rate_hz())
        } else {
            None
        }
    }

    /// Returns the monotonic presentation timestamp in nanoseconds, or `None` on skipped or failed frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame telemetry reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Presentation timestamp in nanoseconds, or `None` when no frame was presented.
    #[must_use]
    pub fn present_timestamp_ns_sample(&self) -> Option<u64> {
        if self.get_has_present_timestamp() {
            Some(self.get_present_timestamp_ns())
        } else {
            None
        }
    }
}

/// Zero-allocation stack-first ancestor chain traversal for pointer event routing.
impl AncestorChain {
    /// Collects ancestors starting from `start` up to the root into a 32-entry stack buffer, spilling to heap only beyond depth 32.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Starting leaf node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Ordered ancestor chain (leaf first).
    #[must_use]
    pub(crate) fn from_tree(tree: &SceneTree, start: Option<NodeId>) -> Self {
        let mut inline: [NodeId; 32] = [NodeId::default(); 32];
        let mut len: usize = 0;
        let mut spill: Vec<NodeId> = Vec::new();
        let mut cursor: Option<NodeId> = start;
        while let Some(id) = cursor {
            if spill.is_empty() {
                if len < 32 {
                    inline[len] = id;
                    len += 1;
                } else {
                    spill.reserve(48);
                    spill.extend_from_slice(&inline);
                    spill.push(id);
                }
            } else {
                spill.push(id);
            }
            if let Some(node) = tree.get_node(id) {
                let is_top_layer_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                    || node.style_ref().layout_ref().get_position() == Position::Fixed;
                if is_top_layer_barrier {
                    break;
                }
                cursor = node.parent_id();
            } else {
                break;
            }
        }
        Self { inline, len, spill }
    }

    /// Borrows the ordered ancestor chain slice (leaf first).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Ancestor chain reference.
    ///
    /// # Returns
    ///
    /// - `&[NodeId]` - Contiguous slice of ancestors from leaf to root.
    #[must_use]
    #[inline(always)]
    pub(crate) fn as_slice(&self) -> &[NodeId] {
        let Self { inline, len, spill } = self;
        if spill.is_empty() {
            &inline[..*len]
        } else {
            spill.as_slice()
        }
    }

    /// Returns `true` when `target` appears anywhere in this ancestor chain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Ancestor chain reference.
    /// - `NodeId` - Node handle to search for.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `target` is contained in the chain.
    #[must_use]
    #[inline(always)]
    pub(crate) fn contains(&self, target: NodeId) -> bool {
        self.as_slice().contains(&target)
    }
}

/// Core lifecycle, event dispatch, and frame rendering pipeline for `App`.
impl App {
    /// Creates an `App` bound to the active native OS/Web platform backend (`AppMode::Windowed`), or a deterministic offscreen `HeadlessPlatform` (`AppMode::Headless`).
    ///
    /// # Arguments
    ///
    /// - `AppConfig` - Declarative application configuration.
    ///
    /// # Returns
    ///
    /// - `Result<Self, PlatformError>` - Initialized cross-platform app.
    pub fn new(config: AppConfig) -> Result<Self, PlatformError> {
        let backend: Box<dyn PlatformBackend> = match config.get_mode() {
            AppMode::Headless => Box::new(HeadlessPlatform::default()),
            AppMode::Windowed => create_native_platform(),
        };
        Self::with_platform(config, backend)
    }

    /// Creates an `App` backed by an explicit `PlatformBackend` implementation.
    ///
    /// # Arguments
    ///
    /// - `AppConfig` - Application configuration.
    /// - `Box<dyn PlatformBackend>` - Platform backend implementation.
    ///
    /// # Returns
    ///
    /// - `Result<Self, PlatformError>` - Initialized application runtime.
    pub fn with_platform(
        mut config: AppConfig,
        mut platform: Box<dyn PlatformBackend>,
    ) -> Result<Self, PlatformError> {
        install_panic_forensics_hook();
        let mut window_state: WindowState = platform.create_window(config.get_window())?;
        update_runtime_context(
            None,
            Some((
                window_state.get_logical_width(),
                window_state.get_logical_height(),
                window_state.get_scale_factor(),
            )),
            None,
            None,
            Some(0),
            Some(false),
        );
        let kind: PlatformKind = platform.kind();
        let caps: PlatformCapabilities = platform.capabilities();
        let raw_native_hz: f32 = platform.display_refresh_rate_hz();
        let native_hz: f32 = if raw_native_hz.is_finite() {
            raw_native_hz.max(MIN_REFRESH_RATE_HZ)
        } else {
            FALLBACK_REFRESH_RATE_HZ
        };
        let scene: SceneHandle = SceneHandle::new_tree();
        if Self::is_mobile_scrollbar_suppressed_platform(kind) {
            scene.with_write(
                |tree: &mut SceneTree| {
                    let _: &mut SceneTree = tree.set_scrollbars_suppressed(true);
                },
                (),
            );
        }
        let context: Context = Context::new(scene.clone(), kind);
        let dynamic_hub: DynamicUpdateHub = context.get_dynamic_hub().clone();
        let _: bool = context.set_breakpoint(window_state.breakpoint());
        let _: bool = context.set_viewport_size(window_state.logical_size());
        let initial_system_dark: bool = platform.system_prefers_dark();
        let initial_system_theme: ThemeMode = if initial_system_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        if initial_system_dark && config.get_clear_color() == COLOR_WHITE {
            let _: &mut AppConfig = config.set_clear_color(APP_DARK_CLEAR_COLOR);
        }
        let initial_clear_color: Color = config.get_clear_color();
        platform.set_window_background_color(window_state.get_id(), initial_clear_color);
        window_state.set_system_theme(initial_system_theme);
        let _: bool = context.set_theme_mode(initial_system_theme);
        let _: bool = context.set_system_prefers_dark(initial_system_dark);
        context.set_storage(platform.persistent_storage());
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        if config.get_retain_data_on_uninstall() {
            let _: bool = web_request_persistent_storage();
        }
        #[cfg(target_os = "ios")]
        {
            ios_set_retain_data_on_uninstall(config.get_retain_data_on_uninstall());
            if config.get_retain_data_on_uninstall() {
                let _: bool = ios_rehydrate_user_defaults_from_keychain();
            }
        }
        let _: bool = context.set_safe_area(window_state.get_safe_area());
        let _: bool = context.set_orientation(ScreenOrientation::from_size(
            window_state.get_logical_width(),
            window_state.get_logical_height(),
        ));
        let _: bool = context.set_app_state(AppState::Active);
        let init_fs: bool = window_state.get_fullscreen() != FullscreenMode::Windowed;
        let _: bool = context.set_window_focused(window_state.get_focused());
        context.set_immersive_fullscreen(init_fs);
        let _: bool = context.set_display_refresh_rate(native_hz);
        let initial_render_cfg: RenderConfig = config.get_window().get_render();
        let initial_present_mode: PresentMode = initial_render_cfg.get_present_mode();
        let initial_fps_limit: Option<u32> = initial_render_cfg.max_fps_limit();
        platform.set_present_mode(initial_present_mode);
        let _: bool = context.set_fps_limit(initial_fps_limit);
        let initial_live_fps: f32 = match initial_fps_limit {
            Some(cap) if initial_present_mode == PresentMode::VSync => {
                (cap.max(1) as f32).min(native_hz)
            }
            Some(cap) => cap.max(1) as f32,
            None => native_hz,
        };
        let _: bool = context.set_live_fps(initial_live_fps);
        let mut renderer: Renderer = Renderer::new(
            kind,
            caps,
            window_state.get_physical_width(),
            window_state.get_physical_height(),
            initial_render_cfg,
        );
        renderer.set_display_refresh_rate_hz(native_hz);
        let initial_native_text_metrics: bool = renderer.uses_native_text_metrics();
        Ok(Self {
            config,
            platform,
            window_state,
            scene,
            context,
            layout_engine: LayoutEngine::default(),
            renderer,
            command_queue: {
                let mut query_val: WindowCommandQueue = WindowCommandQueue::default();
                query_val.get_mut_commands().reserve(8);
                query_val
            },
            storage: StorageStore::default(),
            running: true,
            pending_damage: DamageRegion::full(),
            input_state: InputState::new(),
            frame_clock: FrameClock::default(),
            services: PlatformServiceHub::new(kind),
            dynamic_hub,
            last_rendered_revision: 0,
            last_cursor: CursorIcon::Default,
            pointer_inside_window: false,
            game_hosts: Vec::new(),
            touch_drag_pointer_id: None,
            touch_drag_origin: None,
            touch_drag_last: None,
            touch_dragging: false,
            touch_drag_travel: 0.0,
            touch_scroll_axis: 0,
            touch_vel_accum_delta: Point::default(),
            touch_vel_ring: [(0.0, 0.0, 0.0); 8],
            touch_vel_head: 0,
            touch_vel_len: 0,
            touch_vel_idle_secs: 0.0,
            scrollbar_dragging: false,
            scrollbar_drag_axis: SCROLLBAR_AXIS_NONE,
            scrollbar_grab_offset: 0.0,
            text_selecting_node: None,
            text_select_anchor_char: 0,
            text_click_count: 0,
            text_last_click_node: None,
            text_last_click_pos: None,
            text_last_click_age_secs: 10.0,
            touch_sel_drag_handle: None,
            touch_sel_drag_pointer_id: None,
            touch_sel_fixed_node: None,
            touch_sel_fixed_char: 0,
            touch_sel_grab_offset_y: 0.0,
            touch_sel_toolbar_pressed: None,
            active_pointers: SmallPointerMap::new(),
            active_pointer_devices: SmallPointerMap::new(),
            gesture_origin: None,
            pinch_base_dist: 0.0,
            gesture_hold_secs: 0.0,
            long_press_fired: false,
            last_tap_pos: None,
            last_tap_age_secs: 10.0,
            gesture_seq: 0,
            scroll_velocity: Point::default(),
            scroll_fling_pos: Point::default(),
            touch_scroll_target: None,
            smooth_scroll_pending: Point::default(),
            smooth_scroll_velocity: Point::default(),
            smooth_scroll_pos: Point::default(),
            smooth_scroll_target: None,
            in_step_frame: false,
            caret_blink_secs: 0.0,
            gesture_suppressed: false,
            fps_accum_secs: 0.0,
            fps_accum_frames: 0,
            fps_budget_accum: 0.0,
            last_ime_active: false,
            last_ime_node: None,
            last_ime_rect: Rect::default(),
            last_ime_context_sig: (0, 0, 0),
            last_synced_window_bg: Some(initial_clear_color),
            last_synced_launch_bg: None,
            live_resize_active: false,
            input_caret_goal_x: None,
            last_frame_damage: DamageRegion::default(),
            display_refresh_rate_hz: native_hz,
            active_present_mode: initial_present_mode,
            was_animating: false,
            system_event_normalizer: SystemEventNormalizer::default(),
            telemetry_enabled: false,
            last_frame_telemetry: FrameTelemetry::default(),
            pending_full_redraw_reason: FullRedrawReason::FirstFrame,
            last_rendered_viewport: Size::default(),
            last_rendered_scale: 0.0,
            last_native_text_metrics: initial_native_text_metrics,
            active_present_fps: 0.0,
            idle_secs_since_present: 0.0,
            is_idle_frame: true,
            idle_badge_paint_pending: false,
            #[cfg(not(target_arch = "wasm32"))]
            last_active_present_at: None,
            partial_layout_damage: true,
            mount_owner_tag: None,
            mount_cleanup: None,
            background_frozen: false,
            resume_zero_dt_pending: false,
            background_frozen_tags: Vec::new(),
            gesture_arena: GestureArena::default(),
            last_immersive_fullscreen: init_fs,
            last_pointer_device: PointerDevice::Mouse,
            last_touch_event_ns: 0,
            surface_present: SurfacePresentState::default(),
            route_prewarmer: RoutePrewarmer::default(),
            page_lifecycle: PageLifecycleController::default(),
            resource_accountant: ResourceAccountant::default(),
            callback_accum_secs: 0.0,
            callback_accum_ticks: 0,
            last_callback_rate_hz: 0.0,
            has_callback_rate_sample: false,
            monotonic_clock_ns: 0,
            frame_arena: AppFrameArena::default(),
            input_resample_ring: [(0, 0.0, 0.0); 4],
            input_resample_head: 0,
            input_resample_len: 0,
            last_scroll_ts_ns: 0,
            last_dirty_rect_set: DirtyRectSet::default(),
            last_dirty_strategy: DirtyRectStrategy::Empty,
            retained_layers: RetainedLayerRegistry::default(),
            frame_budget_stabilizer: Box::new(FrameBudgetStabilizer::default()),
            guest_hot_swap: None,
            native_state_snapshot: None,
            native_state_restore: None,
            last_guest_envelope: None,
            guest_needs_redraw: false,
            last_guest_was_active: false,
            guest_http_handler: None,
            guest_updater_handler: None,
            last_a11y_tree: None,
            last_a11y_prefs: A11yPreferences::default(),
            pre_modal_focus: None,
            last_active_modal: None,
        })
    }

    /// Signals graphics surface loss distinctly from OS background and route freeze, preserving page state and invalidating old surface retries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly assigned monotonic surface generation identifier.
    pub fn notify_surface_lost(&mut self) -> u64 {
        let next_gen: u64 = self.get_mut_surface_present().advance_surface_generation();
        let _: usize = self.get_mut_page_lifecycle().apply_boundary_event(
            LifecycleBoundaryEvent::SurfaceLost {
                surface_generation: next_gen,
            },
        );
        self.get_mut_renderer().invalidate_gpu_surface_resources();
        next_gen
    }

    /// Signals graphics surface recreation distinctly from OS foreground and schedules a clean full-surface redraw on the new generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly active monotonic surface generation identifier.
    pub fn notify_surface_recreated(&mut self) -> u64 {
        let next_gen: u64 = self.get_mut_surface_present().advance_surface_generation();
        let _: usize = self.get_mut_page_lifecycle().apply_boundary_event(
            LifecycleBoundaryEvent::SurfaceRecreated {
                surface_generation: next_gen,
            },
        );
        self.get_mut_renderer().invalidate_gpu_surface_resources();
        let scene: SceneHandle = self.get_scene().clone();
        scene.with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.get_root();
                let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
            },
            (),
        );
        self.set_pending_full_damage(FullRedrawReason::Forced);
        notify_frame_needed();
        next_gen
    }

    /// Synchronizes current page phase counts into `ResourceAccountant` and captures an ownership & leak snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `u64` - Grace period in milliseconds before live objects under destroyed owners count as leaks.
    ///
    /// # Returns
    ///
    /// - `ResourceAccountingSnapshot` - Complete ownership snapshot separating `expected_retained` from `destroyed_owner.live_objects`.
    pub fn capture_resource_accounting_snapshot(
        &mut self,
        grace_period_ms: u64,
    ) -> ResourceAccountingSnapshot {
        let (active, frozen, evicted, destroyed): (usize, usize, usize, u64) =
            self.get_page_lifecycle().phase_counts();
        self.get_mut_resource_accountant()
            .set_page_counts(active, frozen, evicted, destroyed);
        let now_ms: u64 = self.get_monotonic_clock_ns() / 1_000_000;
        self.get_resource_accountant()
            .snapshot(now_ms, grace_period_ms)
    }

    /// Enables or disables surgical partial-layout conservative bounds diffing (default `true`; disable for full-redraw A/B comparisons).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `bool` - `true` for surgical partial-layout damage; `false` to promote any layout pass to full-viewport redraw.
    pub fn set_partial_layout_damage(&mut self, enabled: bool) {
        let Self {
            partial_layout_damage,
            ..
        } = self;
        *partial_layout_damage = enabled;
    }

    /// Returns whether surgical partial-layout conservative bounds diffing is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when surgical partial-layout damage is active.
    #[must_use]
    pub fn is_partial_layout_damage_enabled(&self) -> bool {
        self.get_partial_layout_damage()
    }

    /// Merges all disjoint normalized rectangles from `src` into `dst` without collapsing multi-rect damage into a single bounding box.
    ///
    /// # Arguments
    ///
    /// - `&mut DamageRegion` - Destination damage region.
    /// - `DamageRegion` - Source damage region to merge.
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    fn merge_damage(dst: &mut DamageRegion, src: DamageRegion, phys_w: u32, phys_h: u32) {
        if dst.get_full_damage() {
            return;
        }
        if src.get_full_damage() {
            *dst = DamageRegion::full();
            return;
        }
        let (rects, count): ([Rect; 8], usize) = src.normalized_rects(phys_w, phys_h);
        for rect in rects.iter().take(count).copied() {
            dst.add_rect(rect);
        }
    }

    /// Pre-warms target-page layout nodes, glyph shaping samples, and retained scroll layers ahead of or during route transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `&str` - Target route identifier being transitioned to.
    /// - `NodeId` - Target page outer wrapper node handle.
    /// - `&[&str]` - Optional representative text labels to warm into the shaping pipeline.
    ///
    /// # Returns
    ///
    /// - `PagePrewarmReport` - Summary of warmed nodes, glyphs, and retained scroll layer reuse.
    pub fn prewarm_page_resources(
        &mut self,
        route_key: &str,
        wrapper: NodeId,
        sample_texts: &[&str],
    ) -> PagePrewarmReport {
        let report: PagePrewarmReport = {
            let Self {
                scene,
                retained_layers,
                ..
            } = self;
            scene.with_read(
                |tree: &SceneTree| -> PagePrewarmReport {
                    retained_layers.prewarm_page_resources(tree, route_key, wrapper, sample_texts)
                },
                PagePrewarmReport::default(),
            )
        };
        let ctx_key: PrewarmContextKey = self.get_route_prewarmer().get_active_context();
        let sample_joined: String = sample_texts
            .iter()
            .copied()
            .filter(|source_val: &&str| !source_val.is_empty())
            .take(4)
            .collect::<Vec<&str>>()
            .join(" ");
        let task: RoutePrewarmTask = RoutePrewarmTask {
            route_key: route_key.to_string(),
            kind: PrewarmWorkKind::TextShaping,
            context: ctx_key,
            estimated_bytes: PREWARM_PAGE_ESTIMATED_BYTES,
            estimated_us: PREWARM_PAGE_ESTIMATED_US,
            priority: 0,
            sample_text: sample_joined,
        };
        let _: bool = self.get_mut_route_prewarmer().enqueue(task);
        report
    }

    /// Captures scroll offsets, input focus, and descendant animation timelines for a leaving `PageRetention::Freeze` route.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `&str` - Leaving route path.
    /// - `NodeId` - Leaving page outer `ScrollView` wrapper node handle.
    /// - `f64` - Active page animation timeline clock in seconds.
    ///
    /// # Returns
    ///
    /// - `RetainedScrollLayer` - Captured retained scroll layer snapshot.
    pub fn capture_retained_page_state(
        &mut self,
        route_key: &str,
        wrapper: NodeId,
        timeline_secs: f64,
    ) -> RetainedScrollLayer {
        let Self {
            scene,
            retained_layers,
            ..
        } = self;
        scene.with_write(
            |tree: &mut SceneTree| -> RetainedScrollLayer {
                retained_layers.capture_page_state(tree, route_key, wrapper, timeline_secs)
            },
            RetainedScrollLayer::default(),
        )
    }

    /// Restores retained scroll layers, input focus, and suspended animation timelines for a returning `PageRetention::Freeze` route.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `&str` - Entering route path.
    ///
    /// # Returns
    ///
    /// - `Option<RetainedScrollLayer>` - Restored retained scroll layer snapshot if cached.
    pub fn restore_retained_page_state(&mut self, route_key: &str) -> Option<RetainedScrollLayer> {
        let Self {
            scene,
            retained_layers,
            ..
        } = self;
        scene.with_write(
            |tree: &mut SceneTree| -> Option<RetainedScrollLayer> {
                retained_layers.restore_page_state(tree, route_key)
            },
            None,
        )
    }

    /// Enables or disables opt-in per-phase microsecond timing instrumentation inside `step_frame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `bool` - `true` to capture microsecond phase timings; `false` for zero-syscall default execution.
    pub fn set_telemetry_enabled(&mut self, enabled: bool) {
        self.set_telemetry_enabled_flag(enabled);
    }

    /// Internal setter helper updating `telemetry_enabled`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `bool` - Target enabled state.
    fn set_telemetry_enabled_flag(&mut self, enabled: bool) {
        let Self {
            telemetry_enabled, ..
        } = self;
        *telemetry_enabled = enabled;
    }

    /// Returns whether opt-in per-phase microsecond telemetry timing is currently enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when per-phase microsecond timing is active.
    #[must_use]
    pub fn is_telemetry_enabled(&self) -> bool {
        self.get_telemetry_enabled()
    }

    /// Returns the most recently recorded unified `FrameTelemetry` snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `FrameTelemetry` - Last frame phase timings, damage ratio, redraw cause, and idle-aware FPS.
    #[must_use]
    pub fn last_frame_telemetry(&self) -> FrameTelemetry {
        self.get_last_frame_telemetry()
    }

    /// Returns the effective target frame cadence in Hertz considering display refresh rate, `present_mode`, and `fps_limit`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective target cadence in Hertz.
    #[must_use]
    pub fn target_hz(&self) -> f32 {
        let native_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        match self.fps_limit() {
            Some(cap) => {
                let cap_hz: f32 = cap.max(1) as f32;
                if self.present_mode() == PresentMode::VSync {
                    cap_hz.min(native_hz)
                } else {
                    cap_hz
                }
            }
            None => native_hz,
        }
    }

    /// Returns the effective minimum frame interval in seconds considering `present_mode`, `display_refresh_rate_hz`, and `fps_limit`.
    ///
    /// - `PresentMode::VSync` with `max_fps == 0` paces to `1.0 / display_refresh_rate_hz` (matching 60/90/120/144/240/360/480Hz+ displays with no arbitrary software ceiling).
    /// - `PresentMode::VSync` with `max_fps > 0` paces to `1.0 / cap.min(display_refresh_rate_hz)`.
    /// - `PresentMode::Immediate` or `PresentMode::Mailbox` with `max_fps == 0` returns `0.0` (uncapped for benchmarks and stress runs).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Minimum frame interval in seconds (`0.0` when uncapped).
    #[must_use]
    pub fn min_frame_interval_secs(&self) -> f32 {
        let native_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        match self.fps_limit() {
            Some(cap) => {
                let cap_hz: f32 = cap.max(1) as f32;
                let effective_hz: f32 = if self.present_mode() == PresentMode::VSync {
                    cap_hz.min(native_hz)
                } else {
                    cap_hz
                };
                1.0 / effective_hz
            }
            None => {
                if self.present_mode() == PresentMode::VSync {
                    1.0 / native_hz
                } else {
                    0.0
                }
            }
        }
    }

    /// Returns the active swapchain presentation synchronization mode (`PresentMode::VSync` device-max-refresh default).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `PresentMode` - Active presentation synchronization policy.
    #[must_use]
    pub fn present_mode(&self) -> PresentMode {
        self.get_active_present_mode()
    }

    /// Updates the swapchain presentation synchronization mode on both `App` and the underlying `PlatformBackend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `PresentMode` - Desired presentation synchronization policy (`Immediate`, `Mailbox`, or `VSync`).
    pub fn set_present_mode(&mut self, mode: PresentMode) {
        self.set_active_present_mode(mode);
        let Self { platform, .. } = self;
        platform.set_present_mode(mode);
    }

    /// Returns `true` when layout, paint, hit-testing, and rasterization use native OS system font metrics matching the active renderer font provider.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when native system fonts are active on the renderer.
    #[must_use]
    pub fn uses_native_text_metrics(&self) -> bool {
        self.get_renderer().uses_native_text_metrics()
    }

    /// Returns the active scene workload scale, strictly locked at `1.0` (`100%` full native resolution; zero quality downgrade).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active offscreen workload scale (always `1.0`).
    #[must_use]
    pub fn scene_workload_scale(&self) -> f32 {
        let _: &Self = self;
        1.0
    }

    /// Returns a snapshot copy of the live `FrameBudgetStabilizer` telemetry and hysteresis state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `FrameBudgetStabilizer` - Current stabilizer state.
    #[must_use]
    pub fn frame_budget_stabilizer(&self) -> FrameBudgetStabilizer {
        let Self {
            frame_budget_stabilizer,
            ..
        } = self;
        **frame_budget_stabilizer
    }

    /// Returns the active presented frames-per-second rate (`0.0` while idle).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active presented frames per second.
    #[must_use]
    pub fn present_fps(&self) -> f32 {
        self.get_active_present_fps()
    }

    /// Returns `true` when the most recent `step_frame` call skipped rendering because the scene was clean and idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the application is currently idle.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.get_is_idle_frame()
    }

    /// Queues full-viewport damage alongside its diagnostic `FullRedrawReason`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `FullRedrawReason` - Diagnostic cause for the full redraw.
    fn set_pending_full_damage(&mut self, reason: FullRedrawReason) {
        self.set_pending_damage(DamageRegion::full());
        if self.get_last_rendered_revision() == 0 {
            self.set_pending_full_redraw_reason(FullRedrawReason::FirstFrame);
        } else if self.get_pending_full_redraw_reason() == FullRedrawReason::None
            || matches!(
                reason,
                FullRedrawReason::Resize | FullRedrawReason::DpiChange
            )
        {
            self.set_pending_full_redraw_reason(reason);
        }
    }

    /// Captures a starting phase timestamp when telemetry timing is enabled.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether telemetry timing is enabled.
    ///
    /// # Returns
    ///
    /// - `PhaseMark` - Active timestamp marker or `None`.
    #[cfg(not(target_arch = "wasm32"))]
    #[inline(always)]
    fn phase_start(enabled: bool) -> PhaseMark {
        if enabled { Some(Instant::now()) } else { None }
    }

    /// Captures a starting phase timestamp via `performance.now()` on browser WASM when `enabled` is true.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether active frame timing is enabled.
    ///
    /// # Returns
    ///
    /// - `PhaseMark` - Active `performance.now()` timestamp in milliseconds or `None`.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn phase_start(enabled: bool) -> PhaseMark {
        if enabled {
            window()
                .and_then(|win: Window| win.performance())
                .map(|perf: Performance| perf.now())
        } else {
            None
        }
    }

    /// Captures a starting phase timestamp via `GuestSdkHost::host_now_monotonic_ns()` under `guest-wasm` when `enabled` is true.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether active frame timing is enabled.
    ///
    /// # Returns
    ///
    /// - `PhaseMark` - Active host monotonic timestamp in milliseconds or `None`.
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    fn phase_start(enabled: bool) -> PhaseMark {
        if enabled {
            Some((GuestSdkHost::host_now_monotonic_ns() as f64) * 1.0e-6)
        } else {
            None
        }
    }

    /// Measures elapsed microseconds since `mark` and advances `mark` to `Instant::now()`.
    ///
    /// # Arguments
    ///
    /// - `&mut PhaseMark` - Mutable phase marker.
    ///
    /// # Returns
    ///
    /// - `u64` - Elapsed microseconds, or `0` when timing is disabled.
    #[cfg(not(target_arch = "wasm32"))]
    #[inline(always)]
    fn phase_lap_us(mark: &mut PhaseMark) -> u64 {
        if let Some(prev) = *mark {
            let now: Instant = Instant::now();
            let us: u64 = now.duration_since(prev).as_micros() as u64;
            *mark = Some(now);
            us
        } else {
            0
        }
    }

    /// Measures elapsed microseconds via `performance.now()` on browser WASM targets and advances `mark`.
    ///
    /// # Arguments
    ///
    /// - `&mut PhaseMark` - Mutable phase marker.
    ///
    /// # Returns
    ///
    /// - `u64` - Elapsed microseconds, or `0` when timing is disabled.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn phase_lap_us(mark: &mut PhaseMark) -> u64 {
        if let Some(prev_ms) = *mark {
            let now_ms: f64 = window()
                .and_then(|win: Window| win.performance())
                .map(|perf: Performance| perf.now())
                .unwrap_or(prev_ms);
            *mark = Some(now_ms);
            ((now_ms - prev_ms).max(0.0) * 1_000.0).round() as u64
        } else {
            0
        }
    }

    /// Measures elapsed microseconds via `GuestSdkHost::host_now_monotonic_ns()` under `guest-wasm` and advances `mark`.
    ///
    /// # Arguments
    ///
    /// - `&mut PhaseMark` - Mutable phase marker.
    ///
    /// # Returns
    ///
    /// - `u64` - Elapsed microseconds, or `0` when timing is disabled.
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    fn phase_lap_us(mark: &mut PhaseMark) -> u64 {
        if let Some(prev_ms) = *mark {
            let now_ms: f64 = (GuestSdkHost::host_now_monotonic_ns() as f64) * 1.0e-6;
            *mark = Some(now_ms);
            ((now_ms - prev_ms).max(0.0) * 1_000.0).round() as u64
        } else {
            0
        }
    }

    /// Computes the fraction of physical viewport area covered by `damage` in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `DamageRegion` - Resolved damage region for the frame.
    /// - `u32` - Physical surface width in pixels.
    /// - `u32` - Physical surface height in pixels.
    ///
    /// # Returns
    ///
    /// - `f32` - Dirty area ratio in `[0.0, 1.0]`.
    #[must_use]
    fn compute_dirty_area_ratio(damage: DamageRegion, phys_w: u32, phys_h: u32) -> f32 {
        if damage.get_full_damage() {
            return 1.0;
        }
        let total_area: f32 = (phys_w as f32) * (phys_h as f32);
        if total_area <= 0.0 {
            return 0.0;
        }
        let (rects, count): ([Rect; 8], usize) = damage.normalized_rects(phys_w, phys_h);
        let mut dirty_area: f32 = 0.0;
        for rect in rects.iter().take(count) {
            dirty_area += rect.get_width().max(0.0) * rect.get_height().max(0.0);
        }
        (dirty_area / total_area).clamp(0.0, 1.0)
    }

    /// Returns the detected native hardware display refresh rate in Hertz (`120.0`, `144.0`, `180.0`, etc.).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display refresh rate in Hertz.
    #[must_use]
    pub fn display_refresh_rate_hz(&self) -> f32 {
        self.get_display_refresh_rate_hz()
    }

    /// Updates the detected native hardware display refresh rate reported by an OS or browser host.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `f32` - Measured or queried display refresh rate in Hertz.
    pub fn update_display_refresh_rate_hz(&mut self, hz: f32) {
        if !hz.is_finite() || hz < MIN_REFRESH_RATE_HZ {
            return;
        }
        let clamped: f32 = (hz.max(MIN_REFRESH_RATE_HZ) * 10.0).round() * 0.1;
        self.set_display_refresh_rate_hz(clamped);
        self.get_mut_renderer().set_display_refresh_rate_hz(clamped);
        let _: bool = self.get_context().set_display_refresh_rate(clamped);
        if self.get_fps_accum_frames() == 0 && self.get_last_rendered_revision() == 0 {
            let idle_fps: f32 = match self.fps_limit() {
                Some(cap) => (cap as f32).min(clamped),
                None => clamped,
            };
            let _: bool = self.get_context().set_live_fps(idle_fps);
        }
    }

    /// Reports live host VSync / `requestAnimationFrame` cadence when the scene is idle so telemetry reflects the real display rate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `f32` - Measured host presentation cadence in Hertz.
    pub fn report_host_refresh_rate(&mut self, measured_hz: f32) {
        if !measured_hz.is_finite() || measured_hz < MIN_REFRESH_RATE_HZ {
            return;
        }
        let rounded: f32 = (measured_hz.max(MIN_REFRESH_RATE_HZ) * 10.0).round() * 0.1;
        if (rounded - self.get_display_refresh_rate_hz()).abs() >= 1.5 {
            self.update_display_refresh_rate_hz(rounded);
        } else if self.get_fps_accum_frames() == 0 && self.get_last_rendered_revision() == 0 {
            let effective: f32 = match self.fps_limit() {
                Some(cap) => (cap as f32).min(rounded),
                None => rounded,
            };
            let _: bool = self.get_context().set_live_fps(effective);
        }
    }

    /// Returns whether an editable input node currently requests the system soft keyboard / IME.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - True when an enabled `NodeKind::Input` holds keyboard focus.
    #[must_use]
    pub fn is_ime_active(&self) -> bool {
        self.get_last_ime_active()
    }

    /// Returns the damage region rasterized during the most recent rendered frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `DamageRegion` - Last rendered damage region.
    #[must_use]
    pub fn last_frame_damage(&self) -> DamageRegion {
        self.get_last_frame_damage()
    }

    /// Reads the current plain-text clipboard content from the active platform backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Current clipboard string if available.
    #[must_use]
    pub fn read_clipboard(&self) -> Option<String> {
        let Self { platform, .. } = self;
        platform.read_clipboard()
    }

    /// Writes `text` into the active platform backend clipboard.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `&str` - UTF-8 string to place in the system clipboard.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clipboard write status.
    pub fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        let res: Result<(), PlatformError> = {
            let Self { platform, .. } = self;
            platform.write_clipboard(text)
        };
        if res.is_ok() {
            self.dispatch_system_event(SystemEvent::ClipboardChanged);
        }
        res
    }

    /// Returns the current normalized cross-platform `AppState`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `AppState` - Current canonical application lifecycle state.
    #[must_use]
    pub fn app_state(&self) -> AppState {
        self.get_system_event_normalizer().state()
    }

    /// Returns the most recently received custom-scheme or universal deep link event.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<DeepLinkEvent>` - Cloned latest deep link event if present.
    #[must_use]
    pub fn deep_link(&self) -> Option<DeepLinkEvent> {
        self.get_context().deep_link()
    }

    /// Updates the most recently received deep link event on this application's `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    /// - `Option<DeepLinkEvent>` - Deep link event payload or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the stored deep link changed.
    pub fn set_deep_link(&self, value: Option<DeepLinkEvent>) -> bool {
        self.get_context().set_deep_link(value)
    }

    /// Connects the application's `DynamicUpdateHub` to a live hot-update server so `App::step_frame()` automatically applies verified OTA releases at safe frame boundaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application instance.
    /// - `UpdateClientConfig` - Hot-update server, proxy, verification key, delivery mode, and cache settings.
    ///
    /// # Returns
    ///
    /// - `Result<(), DynamicReleaseError>` - `Ok(())` once the background hot-update worker is active.
    pub fn enable_hot_updates(
        &mut self,
        config: UpdateClientConfig,
    ) -> Result<(), DynamicReleaseError> {
        self.get_dynamic_hub().connect_hot_updates(config)
    }

    /// Disconnects any active hub-managed hot-update worker on this application.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application instance.
    pub fn disable_hot_updates(&mut self) {
        self.get_dynamic_hub().disconnect_hot_updates();
    }

    /// Non-blockingly polls the hub-managed hot-update worker at the frame boundary, deferring swaps during active gestures or scroll inertia.
    ///
    /// Fast-paths on a single `AtomicBool::load` (`< 1 ns`, zero locks, zero heap allocations) during all steady-state frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application instance.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    fn poll_hot_updates_if_connected(&mut self) {
        let hub: &DynamicUpdateHub = self.get_dynamic_hub();
        if !hub.needs_hot_update_poll() {
            return;
        }
        let vel: Point = self.get_scroll_velocity();
        let smooth: Point = self.get_smooth_scroll_pending();
        let scroll_moving: bool = vel.get_x().hypot(vel.get_y()) > 1.5
            || smooth.get_x().hypot(smooth.get_y()) > SMOOTH_SCROLL_SETTLE_EPS;
        let has_text_select: bool = {
            let Self {
                text_selecting_node,
                ..
            } = &*self;
            text_selecting_node.is_some()
        };
        let active_gesture: bool = self.get_touch_dragging()
            || self.get_scrollbar_dragging()
            || has_text_select
            || scroll_moving;
        let mut boundary: InteractionSafePoint = InteractionSafePoint::default();
        let _: &mut InteractionSafePoint = boundary.set_active_gesture(active_gesture);
        if let Ok(Some(_)) = hub.poll_hot_updates_at_safe_boundary(&boundary) {
            self.set_pending_full_damage(FullRedrawReason::Forced);
        }
    }

    /// Returns whether immersive fullscreen mode is currently enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while immersive fullscreen is active.
    #[must_use]
    pub fn is_immersive_fullscreen(&self) -> bool {
        self.get_context().is_immersive_fullscreen()
    }

    /// Toggles immersive fullscreen mode, updating UI chrome state and enqueuing platform fullscreen commands.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `bool` - `true` to enter edge-to-edge immersive fullscreen; `false` to exit and restore bars.
    pub fn set_immersive_fullscreen(&mut self, enabled: bool) {
        self.get_context().set_immersive_fullscreen(enabled);
        self.sync_immersive_fullscreen();
    }

    /// Returns the currently active exclusive gesture owner inside `GestureArena`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `ActiveGesture` - Current exclusive gesture state (`Idle` when no gesture is active).
    #[must_use]
    pub fn active_gesture(&self) -> ActiveGesture {
        self.get_gesture_arena().get_active()
    }

    /// Synchronizes `Context::is_immersive_fullscreen` transitions into platform `WindowCommand`s and native fullscreen hooks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    fn sync_immersive_fullscreen(&mut self) {
        let want_fs: bool = self.get_context().is_immersive_fullscreen();
        if want_fs == self.get_last_immersive_fullscreen() {
            return;
        }
        self.set_last_immersive_fullscreen(want_fs);
        let wid: WindowId = self.get_window_state().get_id();
        let mode: FullscreenMode = if want_fs {
            FullscreenMode::Borderless
        } else {
            FullscreenMode::Windowed
        };
        let status_bar: StatusBarStyle = if want_fs {
            StatusBarStyle::Hidden
        } else {
            self.get_config().get_window().get_status_bar()
        };
        self.get_mut_window_state().set_fullscreen(mode);
        self.queue_window_command(WindowCommand::SetFullscreen(wid, mode));
        self.queue_window_command(WindowCommand::SetStatusBarStyle(wid, status_bar));
        let action_arg: &str = if want_fs {
            FULLSCREEN_ACTION_ON
        } else {
            FULLSCREEN_ACTION_OFF
        };
        let _: bool = dispatch_native_action(NATIVE_ACTION_FULLSCREEN, action_arg, "");
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root_id: NodeId = tree.get_root();
                if root_id != NodeId::default() {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    tree.mark_dirty(root_id, dirty_l | DIRTY_PAINT);
                }
            },
            (),
        );
        self.set_pending_full_damage(FullRedrawReason::Forced);
        notify_frame_needed();
    }

    /// Queues a desktop window maximize/restore toggle (`NSWindow::zoom:` on macOS, `SW_MAXIMIZE`/`SW_RESTORE` on Windows) without entering OS fullscreen space.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    pub fn toggle_window_maximize(&mut self) {
        let wid: WindowId = self.get_window_state().get_id();
        self.queue_window_command(WindowCommand::ToggleMaximize(wid));
    }

    /// Flushes any pending `WindowCommand` entries in FIFO order to the active `PlatformBackend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status across all drained commands.
    fn flush_window_commands(&mut self) -> Result<(), PlatformError> {
        if self.get_command_queue().is_empty() {
            return Ok(());
        }
        let commands: Vec<WindowCommand> = self.get_mut_command_queue().drain();
        for cmd in commands.into_iter() {
            let deferred: Option<(WindowId, NativeModalToken)> = {
                let Self { platform, .. } = self;
                platform.apply_command_or_defer_modal(cmd)?
            };
            if let Some((wid, token)) = deferred {
                let was_active: bool = self.get_live_resize_active();
                if !was_active {
                    self.set_live_resize_active(true);
                    let Self { platform, .. } = self;
                    platform.set_live_resize_active(wid, true);
                }
                {
                    let app_addr: usize = RawAddr::from_mut(self).as_usize();
                    let _guard: LiveResizeTrampolineGuard = install_live_resize_trampoline(
                        Self::dispatch_live_resize_trampoline,
                        app_addr,
                    );
                    dispatch_native_modal_tokens(vec![token]);
                }
                if !was_active && self.get_live_resize_active() {
                    self.set_live_resize_active(false);
                    let Self { platform, .. } = self;
                    platform.set_live_resize_active(wid, false);
                }
            }
        }
        Ok(())
    }

    /// Synchronizes the native window/layer background color and optionally persists the launch surface color via `NATIVE_ACTION_LAUNCH_BG` when an opaque `color` differs from the last submitted value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Color` - Opaque sRGB background color to apply.
    /// - `bool` - When `true`, also persists `color` via `NATIVE_ACTION_LAUNCH_BG` for subsequent cold starts.
    fn sync_window_background_color(&mut self, color: Color, persist_launch: bool) {
        if color.get_alpha() != 255 {
            return;
        }
        let (prev_bg, prev_launch): (Option<Color>, Option<Color>) = {
            let Self {
                last_synced_window_bg,
                last_synced_launch_bg,
                ..
            } = self;
            (*last_synced_window_bg, *last_synced_launch_bg)
        };
        if prev_bg != Some(color) {
            {
                let Self {
                    last_synced_window_bg,
                    ..
                } = self;
                *last_synced_window_bg = Some(color);
            }
            let wid: WindowId = self.get_window_state().get_id();
            let Self { platform, .. } = self;
            platform.set_window_background_color(wid, color);
        }
        if persist_launch && prev_launch != Some(color) {
            {
                let Self {
                    last_synced_launch_bg,
                    ..
                } = self;
                *last_synced_launch_bg = Some(color);
            }
            let r: u8 = color.get_red();
            let g: u8 = color.get_green();
            let b: u8 = color.get_blue();
            let hex_digit: fn(u8) -> u8 =
                |n: u8| -> u8 { if n < 10 { b'0' + n } else { b'A' + (n - 10) } };
            let hex_bytes: [u8; 6] = [
                hex_digit(r >> 4),
                hex_digit(r & 0x0F),
                hex_digit(g >> 4),
                hex_digit(g & 0x0F),
                hex_digit(b >> 4),
                hex_digit(b & 0x0F),
            ];
            let hex_rgb: &str = from_utf8(&hex_bytes).unwrap_or("");
            let luma: u32 =
                2126_u32 * u32::from(r) + 7152_u32 * u32::from(g) + 722_u32 * u32::from(b);
            let dark_flag: &str = if luma < 1_280_000 { "1" } else { "0" };
            let _: bool = dispatch_native_action(NATIVE_ACTION_LAUNCH_BG, hex_rgb, dark_flag);
        }
    }

    /// Detects the first opaque full-viewport rectangular fill in `cmds` representing the root surface background color.
    ///
    /// # Arguments
    ///
    /// - `&[DrawCommand]` - Display list commands for the rendered frame.
    /// - `Size` - Active logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Detected opaque root background color, if present.
    #[must_use]
    fn detect_display_list_background(cmds: &[DrawCommand], viewport: Size) -> Option<Color> {
        let vp_w: f32 = viewport.get_width();
        let vp_h: f32 = viewport.get_height();
        if vp_w <= 0.0 || vp_h <= 0.0 {
            return None;
        }
        for cmd in cmds.iter() {
            match cmd {
                DrawCommand::Clear(_) => {}
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    ..
                } if color.get_alpha() == 255
                    && radius.max_radius() <= 0.0
                    && rect.get_x() <= 0.5
                    && rect.get_y() <= 0.5
                    && rect.right() >= vp_w - 0.5
                    && rect.bottom() >= vp_h - 0.5 =>
                {
                    return Some(*color);
                }
                DrawCommand::FillRoundedRect { color, .. } if color.get_alpha() > 0 => {
                    return None;
                }
                DrawCommand::LinearGradientRect { .. }
                | DrawCommand::RadialGradientRect { .. }
                | DrawCommand::ConicGradientRect { .. } => {
                    return None;
                }
                _ => {}
            }
        }
        None
    }

    /// Detects the first opaque full-viewport rectangular fill in the current `DisplayList` and forwards it to `sync_window_background_color` so native launch/resize borders match the root surface.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Size` - Active logical viewport size.
    fn sync_window_background_from_display_list(&mut self, viewport: Size) {
        if self.is_immersive_fullscreen() {
            return;
        }
        let dl: &DisplayList = self.get_renderer().get_display_list();
        let split: usize = dl.get_portal_split_index();
        if split == 0 {
            return;
        }
        let cmds: &[DrawCommand] = dl.get_commands().as_slice();
        let base_cmds: &[DrawCommand] = &cmds[..split.min(cmds.len())];
        let detected: Option<Color> = Self::detect_display_list_background(base_cmds, viewport);
        if let Some(bg) = detected {
            self.sync_window_background_color(bg, true);
        }
    }

    /// Sanitizes raw OS `SafeAreaInsets`, replacing negative or non-finite values with `0.0`.
    ///
    /// # Arguments
    ///
    /// - `SafeAreaInsets` - Raw insets reported by an OS or test harness.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Non-negative finite safe-area insets.
    #[must_use]
    fn sanitize_safe_area(insets: SafeAreaInsets) -> SafeAreaInsets {
        let top: f32 = if insets.get_top().is_finite() {
            insets.get_top().max(0.0)
        } else {
            0.0
        };
        let right: f32 = if insets.get_right().is_finite() {
            insets.get_right().max(0.0)
        } else {
            0.0
        };
        let bottom: f32 = if insets.get_bottom().is_finite() {
            insets.get_bottom().max(0.0)
        } else {
            0.0
        };
        let left: f32 = if insets.get_left().is_finite() {
            insets.get_left().max(0.0)
        } else {
            0.0
        };
        SafeAreaInsets::new(top, right, bottom, left)
    }

    /// Immediately cancels active touch-fling inertia and smooth-scroll momentum without altering active pointer gestures.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    fn clear_scroll_momentum(&mut self) {
        self.set_scroll_velocity(Point::default());
        self.set_touch_scroll_target(None);
        self.set_smooth_scroll_pending(Point::default());
        self.set_smooth_scroll_velocity(Point::default());
        self.set_smooth_scroll_target(None);
    }

    /// Clears or re-anchors gesture capture, pressed nodes, and active scroll targets if their scene nodes were disposed or hidden.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    fn prune_dead_or_hidden_gesture_targets(&mut self) {
        if take_cancel_scroll_inertia_request() {
            self.clear_scroll_momentum();
        }
        let active_gesture: ActiveGesture = self.get_gesture_arena().get_active();
        let primary_device: PointerDevice = self.get_gesture_arena().get_primary_device();
        let origin_hit_opt: Option<NodeId> = self.get_gesture_arena().origin_hit_node();
        let origin_anchor_opt: Option<NodeId> =
            self.get_gesture_arena().origin_scroll_anchor_node();
        let barrier_opt: Option<NodeId> = self.get_gesture_arena().overlay_barrier_node();
        let last_pos: Point = self.get_gesture_arena().get_last_pos();
        let fling_target_opt: Option<NodeId> = {
            let Self {
                touch_scroll_target,
                ..
            } = self;
            *touch_scroll_target
        };
        let fling_pos: Point = self.get_scroll_fling_pos();
        let fling_vel: Point = self.get_scroll_velocity();
        let smooth_target_opt: Option<NodeId> = {
            let Self {
                smooth_scroll_target,
                ..
            } = self;
            *smooth_scroll_target
        };
        let smooth_pos: Point = self.get_smooth_scroll_pos();
        let smooth_pending: Point = self.get_smooth_scroll_pending();
        let (
            repaired_origin,
            reanchored_gesture,
            clear_text_sel_only,
            demote_direct_drag,
            cancel_pointers,
            pressed_stale,
            hover_stale,
            fling_action,
            smooth_action,
        ): (
            Option<NodeId>,
            Option<ActiveGesture>,
            bool,
            bool,
            bool,
            bool,
            bool,
            u8,
            u8,
        ) = self.get_scene().with_read(
            |tree: &SceneTree| {
                let barrier_dismissed: bool =
                    barrier_opt.is_some_and(|id: NodeId| !tree.is_node_visible(id));
                let anchor_live: Option<NodeId> =
                    origin_anchor_opt.filter(|id: &NodeId| tree.is_node_visible(*id));
                let origin_disposed: bool =
                    origin_hit_opt.is_some_and(|id: NodeId| tree.get_node(id).is_none());
                let repaired_origin_hit: Option<NodeId> =
                    if origin_disposed { anchor_live } else { None };
                let mut next_gesture: Option<ActiveGesture> = None;
                let mut clear_sel: bool = false;
                let mut demote_drag: bool = false;
                let mut should_cancel: bool = false;
                match active_gesture {
                    ActiveGesture::VerticalScroll(id) if !tree.is_node_interactive(id) => {
                        if tree.get_node(id).is_none() && !barrier_dismissed {
                            let fallback: Option<NodeId> = anchor_live.or_else(|| {
                                GestureArena::find_vertical_scroll_winner(
                                    tree,
                                    self.get_layout_engine().hit_test(tree, last_pos),
                                    0.0,
                                )
                            });
                            if let Some(reanchored) = fallback {
                                next_gesture = Some(ActiveGesture::VerticalScroll(reanchored));
                            } else {
                                should_cancel = true;
                            }
                        } else {
                            should_cancel = true;
                        }
                    }
                    ActiveGesture::HorizontalScroll(id) if !tree.is_node_interactive(id) => {
                        if tree.get_node(id).is_none() && !barrier_dismissed {
                            let fallback: Option<NodeId> = anchor_live.or_else(|| {
                                GestureArena::find_horizontal_scroll_winner(
                                    tree,
                                    self.get_layout_engine().hit_test(tree, last_pos),
                                    0.0,
                                )
                            });
                            if let Some(reanchored) = fallback {
                                next_gesture = Some(ActiveGesture::HorizontalScroll(reanchored));
                            } else {
                                should_cancel = true;
                            }
                        } else {
                            should_cancel = true;
                        }
                    }
                    ActiveGesture::TextSelection(id) if !tree.is_node_visible(id) => {
                        clear_sel = true;
                    }
                    ActiveGesture::DirectDrag(id) if !tree.is_node_visible(id) => {
                        if tree.get_node(id).is_none()
                            && !barrier_dismissed
                            && anchor_live.is_some()
                            && primary_device != PointerDevice::Mouse
                        {
                            demote_drag = true;
                        } else {
                            should_cancel = true;
                        }
                    }
                    ActiveGesture::ScrollbarDrag(id) if !tree.is_node_visible(id) => {
                        should_cancel = true;
                    }
                    _ => {}
                }
                let p_bad: bool = tree
                    .get_focus()
                    .pressed_node()
                    .is_some_and(|id: NodeId| !tree.is_node_visible(id));
                let h_bad: bool = tree
                    .get_focus()
                    .hovered_node()
                    .is_some_and(|id: NodeId| !tree.is_node_interactive(id));
                let f_act: u8 = match fling_target_opt {
                    Some(fid) if !tree.is_node_interactive(fid) => {
                        if tree.get_node(fid).is_none() && !barrier_dismissed {
                            2
                        } else {
                            1
                        }
                    }
                    _ => 0,
                };
                let s_act: u8 =
                    match smooth_target_opt {
                        Some(sid) if !tree.is_node_interactive(sid) => {
                            if tree.get_node(sid).is_none() { 2 } else { 1 }
                        }
                        _ => 0,
                    };
                (
                    repaired_origin_hit,
                    next_gesture,
                    clear_sel,
                    demote_drag,
                    should_cancel,
                    p_bad,
                    h_bad,
                    f_act,
                    s_act,
                )
            },
            (None, None, false, false, false, false, false, 0, 0),
        );
        if let Some(next_origin) = repaired_origin {
            self.get_mut_gesture_arena()
                .set_origin_hit(Some(next_origin));
        }
        if cancel_pointers {
            self.cancel_all_active_pointers();
        } else if let Some(next_gesture) = reanchored_gesture {
            self.get_mut_gesture_arena().claim(next_gesture, true);
            match next_gesture {
                ActiveGesture::VerticalScroll(id) | ActiveGesture::HorizontalScroll(id) => {
                    self.set_touch_scroll_target(Some(id));
                }
                _ => {}
            }
        } else if clear_text_sel_only {
            self.set_text_selecting_node(None);
            self.get_scene().clear_text_selection();
            self.get_mut_gesture_arena().set_active(ActiveGesture::Idle);
        } else if demote_direct_drag {
            self.get_mut_gesture_arena().set_direct_drag_target(None);
            self.get_mut_gesture_arena()
                .set_active(ActiveGesture::Pending);
            if let Some(anchor_id) = origin_anchor_opt {
                self.get_mut_gesture_arena().set_origin_hit(Some(anchor_id));
            }
            if pressed_stale {
                self.cancel_pressed_node_with_event();
            }
        } else if pressed_stale {
            self.cancel_pressed_node_with_event();
        }
        if hover_stale && !cancel_pointers {
            self.clear_hover_chain();
        }
        let pending_teardown: Vec<(EventHandler, Event)> =
            self.get_scene().take_pending_interaction_events();
        if !pending_teardown.is_empty() {
            self.invoke_callbacks(pending_teardown);
        }
        if fling_action == 1 {
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
        } else if fling_action == 2 {
            let reanchored_fling: Option<NodeId> = self.get_scene().with_read(
                |tree: &SceneTree| {
                    find_scroll_chain_target(
                        tree,
                        self.get_layout_engine().hit_test(tree, fling_pos),
                        fling_vel,
                    )
                },
                None,
            );
            if let Some(next_fling) = reanchored_fling {
                self.set_touch_scroll_target(Some(next_fling));
            } else {
                self.set_scroll_velocity(Point::default());
                self.set_touch_scroll_target(None);
            }
        }
        if smooth_action == 1 {
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
        } else if smooth_action == 2 {
            let reanchored_smooth: Option<NodeId> = self.get_scene().with_read(
                |tree: &SceneTree| {
                    find_scroll_chain_target(
                        tree,
                        self.get_layout_engine().hit_test(tree, smooth_pos),
                        smooth_pending,
                    )
                },
                None,
            );
            self.set_smooth_scroll_target(reanchored_smooth);
        }
    }

    /// Returns `true` when the application is currently frozen in background with zero CPU/GPU frame work.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while background-frozen.
    #[must_use]
    pub fn is_background_frozen(&self) -> bool {
        self.get_background_frozen()
    }

    /// Returns `true` when the host event loop should pump frames (`running && !is_background_frozen()`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` when background-frozen or shutting down so OS/Web frame pumps stay completely idle.
    #[must_use]
    pub fn should_pump_frames(&self) -> bool {
        self.get_running() && !self.get_background_frozen()
    }

    /// Returns `true` when inertial scroll fling, smooth scroll interpolation, or scrollbar dragging is actively moving.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether scroll motion requires continuous frame stepping.
    #[must_use]
    pub fn has_active_scroll_motion(&self) -> bool {
        let vel: Point = self.get_scroll_velocity();
        if vel.get_x().hypot(vel.get_y()) > 1.5 {
            return true;
        }
        let smooth: Point = self.get_smooth_scroll_pending();
        if smooth.get_x().hypot(smooth.get_y()) > SMOOTH_SCROLL_SETTLE_EPS {
            return true;
        }
        self.get_scrollbar_dragging()
    }

    /// Returns `true` when the retained `SceneTree` has unrendered revision changes, pending damage, or dirty layout/paint nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the scene requires a layout or paint pass.
    #[must_use]
    pub fn has_dirty_scene(&self) -> bool {
        if !self.get_command_queue().is_empty()
            || self.get_pending_damage().get_full_damage()
            || self.get_pending_damage().bounds_rect().is_some()
            || self.get_resume_zero_dt_pending()
        {
            return true;
        }
        if self.get_last_rendered_scale() > 0.0 {
            let ws: WindowState = self.get_window_state();
            let vp: Size = ws.logical_size();
            let prev_vp: Size = self.get_last_rendered_viewport();
            let scale: f32 = ws.get_scale_factor();
            let phys_w: u32 = if ws.get_physical_width() > 0 {
                ws.get_physical_width()
            } else {
                ((vp.get_width() * scale).round() as u32).max(1)
            };
            let phys_h: u32 = if ws.get_physical_height() > 0 {
                ws.get_physical_height()
            } else {
                ((vp.get_height() * scale).round() as u32).max(1)
            };
            if scale.to_bits() != self.get_last_rendered_scale().to_bits()
                || self.uses_native_text_metrics() != self.get_last_native_text_metrics()
                || (vp.get_width() - prev_vp.get_width()).abs() > 1e-3
                || (vp.get_height() - prev_vp.get_height()).abs() > 1e-3
                || phys_w != self.get_renderer().get_surface_width()
                || phys_h != self.get_renderer().get_surface_height()
            {
                return true;
            }
        }
        let prev_rev: u64 = self.get_last_rendered_revision();
        self.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_revision() != prev_rev
                    || tree.get_full_damage_pending()
                    || !tree.get_dirty_paint_nodes().is_empty()
                    || tree.root_has_layout_dirty()
            },
            false,
        )
    }

    /// Returns `true` when any mounted real-time game/simulation host currently has a visible active viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether an interactive game viewport requires continuous stepping.
    #[must_use]
    fn has_active_game_viewport(&self) -> bool {
        let Self {
            scene, game_hosts, ..
        } = self;
        if game_hosts.is_empty() {
            return false;
        }
        scene.with_read(
            |tree: &SceneTree| {
                let mut probe_rects: Vec<Rect> = Vec::new();
                for host in game_hosts.iter() {
                    probe_rects.clear();
                    if host.collect_active_viewport_bounds(tree, &mut probe_rects) {
                        return true;
                    }
                }
                false
            },
            false,
        )
    }

    /// Returns `true` when foreground rendering has active animations, scroll motion, dirty scene nodes, active game viewports, or a global redraw signal.
    ///
    /// Host run loops park on kernel OS events (`wait_for_events`) whenever this returns `false`, achieving zero idle wakeups per second.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` when the app is completely static and safe to park on OS events.
    #[must_use]
    pub fn has_pending_work(&self) -> bool {
        if !self.get_running() || self.get_background_frozen() {
            return false;
        }
        if self.is_guest_hot_swap_active() {
            return is_frame_needed()
                || !self.get_active_pointers().is_empty()
                || self.has_pending_guest_work()
                || self.get_dynamic_hub().has_pending_hot_update();
        }
        self.has_active_animations()
            || self.has_active_scroll_motion()
            || self.has_dirty_scene()
            || is_frame_needed()
            || !self.get_active_pointers().is_empty()
            || self.has_active_game_viewport()
            || self.get_idle_badge_paint_pending()
            || self.has_pending_guest_work()
    }

    /// Computes elapsed milliseconds since the most recent active (non-idle-badge) frame presentation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Elapsed milliseconds since the previous active frame presentation.
    #[must_use]
    fn idle_settle_elapsed_ms(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        let elapsed_ms: u64 = self
            .get_last_active_present_at()
            .map(|stamp: Instant| stamp.elapsed().as_millis() as u64)
            .unwrap_or_else(|| (self.get_idle_secs_since_present() * 1000.0).round() as u64);
        #[cfg(target_arch = "wasm32")]
        let elapsed_ms: u64 = (self.get_idle_secs_since_present() * 1000.0).round() as u64;
        elapsed_ms
    }

    /// Returns `true` when an active static scene has remained unchanged for at least the idle settle threshold (`350 ms`) and is ready to paint `Idle`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `transition_to_idle_if_settled` should be invoked immediately without waiting longer.
    #[must_use]
    pub fn has_idle_settle_elapsed(&self) -> bool {
        if !self.get_running() || self.get_background_frozen() {
            return false;
        }
        if self.get_context().next_timeout_delay_ms() == Some(0) {
            return true;
        }
        if self.get_is_idle_frame() || self.has_pending_work() {
            return false;
        }
        self.idle_settle_elapsed_ms() >= IDLE_SETTLE_MS
    }

    /// Returns the remaining milliseconds before a static scene should paint the `Idle` badge and park permanently, or `None` when active or already idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Delay in milliseconds (`1..=350`) for a single low-power settle timer, or `None`.
    #[must_use]
    pub fn idle_settle_delay_ms(&self) -> Option<u64> {
        if !self.get_running() || self.get_background_frozen() || self.has_pending_work() {
            return None;
        }
        let settle_delay: Option<u64> = if self.get_is_idle_frame() {
            None
        } else {
            let elapsed_ms: u64 = self.idle_settle_elapsed_ms();
            Some(IDLE_SETTLE_MS.saturating_sub(elapsed_ms).max(1))
        };
        let timer_delay: Option<u64> = self
            .get_context()
            .next_timeout_delay_ms()
            .map(|rem_ms: u64| rem_ms.max(1));
        match (settle_delay, timer_delay) {
            (Some(settle_ms), Some(timer_ms)) => Some(settle_ms.min(timer_ms)),
            (Some(settle_ms), None) => Some(settle_ms),
            (None, Some(timer_ms)) => Some(timer_ms),
            (None, None) => None,
        }
    }

    /// Transitions a static scene from active FPS telemetry into `Idle` and flushes reactive badges so the host can paint one clean `Idle` frame before parking at zero CPU.
    ///
    /// Also drains any due `Context` one-shot timeouts scheduled during idle sleep so UI feedback timers (such as copy-button auto-reset) run cleanly without busy-spinning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when reactive idle/FPS signals or expired timeouts dirtied the scene and require a paint frame.
    pub fn transition_to_idle_if_settled(&mut self) -> bool {
        if !self.get_running() || self.get_background_frozen() {
            return false;
        }
        let timers_fired: usize = self.get_context().drain_due_timeouts();
        if timers_fired > 0 {
            self.flush_reactive_and_scene_updates();
            self.set_is_idle_frame(false);
            self.set_idle_secs_since_present(0.0);
            #[cfg(not(target_arch = "wasm32"))]
            self.set_last_active_present_at(Some(Instant::now()));
            notify_frame_needed();
            return true;
        }
        if self.get_is_idle_frame() || self.has_pending_work() {
            return false;
        }
        self.set_idle_secs_since_present(IDLE_SETTLE_SECS);
        self.set_is_idle_frame(true);
        self.set_fps_accum_secs(0.0);
        self.set_fps_accum_frames(0);
        self.set_active_present_fps(0.0);
        let idle_changed: bool = self.get_context().set_is_idle(true);
        let present_fps_changed: bool = self.get_context().set_present_fps(0.0);
        let live_fps_changed: bool = self.get_context().set_live_fps(0.0);
        self.flush_reactive_and_scene_updates();
        let fps_changed: bool = present_fps_changed || live_fps_changed;
        let state_changed: bool = idle_changed || fps_changed;
        if state_changed || self.has_dirty_scene() {
            self.set_idle_badge_paint_pending(true);
            notify_frame_needed();
            true
        } else {
            false
        }
    }

    /// Returns whether the underlying platform backend's frame pump is currently paused for background freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the platform frame pump is paused.
    #[must_use]
    pub fn is_platform_frame_pump_paused(&self) -> bool {
        let Self { platform, .. } = self;
        platform.is_frame_pump_paused()
    }

    /// Sets whether the underlying platform frame pump (such as macOS `CVDisplayLink` or Web `requestAnimationFrame`) is paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `bool` - `true` to pause frame pump ticks during idle sleep; `false` to resume.
    pub fn set_frame_pump_paused(&mut self, paused: bool) {
        let Self { platform, .. } = self;
        platform.set_frame_pump_paused(paused);
    }

    /// Freezes active reactive scopes, suspends timers/animations/rendering, and pauses the platform frame pump.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    fn enter_background_freeze(&mut self) {
        if self.get_background_frozen() {
            return;
        }
        self.set_background_frozen(true);
        self.set_resume_zero_dt_pending(false);
        self.cancel_all_active_pointers();
        self.set_scroll_velocity(Point::default());
        self.set_touch_scroll_target(None);
        self.set_smooth_scroll_pending(Point::default());
        self.set_smooth_scroll_velocity(Point::default());
        self.set_smooth_scroll_target(None);
        self.apply_ime_focus_state(None, Rect::default(), false);
        self.set_was_animating(false);
        self.set_is_idle_frame(true);
        self.set_active_present_fps(0.0);
        self.set_fps_accum_secs(0.0);
        self.set_fps_accum_frames(0);
        self.set_fps_budget_accum(0.0);
        self.get_mut_frame_clock().set_delta_secs(0.0);
        self.get_mut_frame_clock().set_accumulator(0.0);
        let mount_tag: Option<u64> = {
            let Self {
                mount_owner_tag, ..
            } = self;
            *mount_owner_tag
        };
        let mut candidate_tags: Vec<u64> = self.get_scene().with_read(
            |tree: &SceneTree| tree.collect_subtree_owner_tags(tree.get_root()),
            Vec::new(),
        );
        if let Some(root_tag) = mount_tag
            && !candidate_tags.contains(&root_tag)
        {
            candidate_tags.insert(0, root_tag);
        }
        let frozen_tags: Vec<u64> = core_freeze_owner_tags(&candidate_tags);
        for tag in frozen_tags.into_iter() {
            if !self.get_background_frozen_tags().contains(&tag) {
                self.get_mut_background_frozen_tags().push(tag);
            }
        }
        let _: bool = self.get_context().set_is_idle(true);
        let _: bool = self.get_context().set_present_fps(0.0);
        let _: bool = self.get_context().set_live_fps(0.0);
        let Self { platform, .. } = self;
        platform.set_frame_pump_paused(true);
    }

    /// Exits background-frozen state, clamps resume `dt` to `0.0`, resumes owner scopes frozen by background entry, and schedules a clean restore redraw.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `bool` - Whether to schedule a full restore redraw and clamp the first foreground `dt` to `0.0`.
    fn exit_background_freeze(&mut self, schedule_redraw: bool) {
        if !self.get_background_frozen() {
            return;
        }
        self.set_background_frozen(false);
        self.set_resume_zero_dt_pending(schedule_redraw);
        self.get_mut_frame_clock().set_delta_secs(0.0);
        self.get_mut_frame_clock().set_accumulator(0.0);
        self.set_fps_accum_secs(0.0);
        self.set_fps_accum_frames(0);
        self.set_fps_budget_accum(0.0);
        let mount_tag: Option<u64> = {
            let Self {
                mount_owner_tag, ..
            } = self;
            *mount_owner_tag
        };
        let mut tags_to_resume: Vec<u64> = take(self.get_mut_background_frozen_tags());
        if let Some(root_tag) = mount_tag
            && !tags_to_resume.contains(&root_tag)
        {
            tags_to_resume.insert(0, root_tag);
        }
        if core_resume_owner_tags(&tags_to_resume) {
            core_flush_updates();
        }
        {
            let Self { platform, .. } = self;
            platform.set_frame_pump_paused(false);
        }
        if schedule_redraw {
            self.set_pending_full_damage(FullRedrawReason::Forced);
            notify_frame_needed();
        }
    }

    /// Records a zero-work skipped frame while background-frozen without touching layout, paint, rasterization, or presentation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `u64` - Input/event dispatch duration in microseconds.
    ///
    /// # Returns
    ///
    /// - `FrameStats` - Zeroed idle frame stats preserving last rendered hash.
    fn record_background_frozen_frame(&mut self, input_us: u64) -> FrameStats {
        let mut skipped: FrameStats = self.get_mut_renderer().record_skipped_frame();
        skipped.set_draw_commands(0);
        self.set_is_idle_frame(true);
        self.set_active_present_fps(0.0);
        let _: bool = self.get_context().set_is_idle(true);
        let _: bool = self.get_context().set_present_fps(0.0);
        let _: bool = self.get_context().set_live_fps(0.0);
        let target_hz: f32 = self.target_hz();
        let native_mode_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        let layout_telemetry: LayoutTelemetry = self.get_layout_engine().layout_telemetry();
        self.get_mut_surface_present().record_skipped_no_damage();
        self.set_last_frame_telemetry(FrameTelemetry {
            frame_id: skipped.get_frame_index(),
            phases: FramePhaseMetrics {
                input_us,
                reactive_us: 0,
                layout_us: 0,
                paint_list_us: 0,
                raster_us: 0,
                present_us: 0,
            },
            dirty_area_ratio: 0.0,
            full_redraw_reason: FullRedrawReason::None,
            target_hz,
            present_fps: 0.0,
            is_idle: true,
            layout_nodes: 0,
            draw_commands: 0,
            pixels_shaded: 0,
            target_refresh_mode_hz: native_mode_hz,
            callback_rate_hz: 0.0,
            has_callback_sample: false,
            completed_frame_rate_hz: 0.0,
            has_completed_sample: false,
            present_timestamp_ns: 0,
            has_present_timestamp: false,
            submit_outcome: FrameSubmitOutcome::SkippedNoDamage,
            composite_only: false,
            layout_telemetry,
        });
        skipped
    }

    /// Blocks on OS lifecycle events with zero CPU usage while background-frozen and renders a restored frame immediately upon waking to foreground.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Zeroed idle stats while still backgrounded, or restored frame stats after waking.
    pub fn wait_background_events(&mut self) -> Result<FrameStats, PlatformError> {
        let telemetry_on: bool = self.get_telemetry_enabled();
        let mut phase_mark: PhaseMark = Self::phase_start(telemetry_on);
        if !self.get_command_queue().is_empty() {
            let commands: Vec<WindowCommand> = self.get_mut_command_queue().drain();
            for cmd in commands.into_iter() {
                let Self { platform, .. } = self;
                platform.apply_command(cmd)?;
            }
        }
        let events: Vec<WindowEvent> = self.poll_or_wait_events(NativeEventWait::Infinite);
        if !events.is_empty() {
            self.dispatch_coalesced_events(events);
        }
        let input_us: u64 = Self::phase_lap_us(&mut phase_mark);
        if self.get_background_frozen() || !self.get_running() {
            return Ok(self.record_background_frozen_frame(input_us));
        }
        self.step_frame()
    }

    /// Normalizes a raw `SystemEvent` through `SystemEventNormalizer`, updates reactive `Context` signals, and notifies all active hooks and visible `Lifecycle` components.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `SystemEvent` - Incoming platform or synthetic system event.
    pub fn dispatch_system_event(&mut self, event: SystemEvent) {
        if let SystemEvent::KeyboardVisibilityChanged { visible, height } = &event
            && (!*visible || !height.is_finite() || *height <= 0.0)
        {
            self.set_last_ime_active(false);
        }
        let prev_state: AppState = self.get_system_event_normalizer().state();
        let was_terminated: bool = prev_state == AppState::Terminated;
        let was_frozen: bool = self.get_background_frozen();
        let was_stopped: bool = !self.get_running();
        let is_reentry_event: bool = matches!(
            event,
            SystemEvent::Appear | SystemEvent::Foreground | SystemEvent::FocusChanged(true)
        );
        let mut synthesize_foreground: bool = false;
        let needs_reentry: bool = was_terminated || was_stopped;
        if is_reentry_event && (needs_reentry || was_frozen) {
            if was_terminated {
                let mut revived: SystemEventNormalizer = SystemEventNormalizer::default();
                let _: ([Option<SystemEvent>; 4], usize) =
                    revived.normalize_stack(SystemEvent::Background);
                self.set_system_event_normalizer(revived);
            }
            if !self.get_running() {
                self.set_running(true);
            }
            let _: bool = self.get_context().set_exit_requested(false);
            self.get_mut_command_queue()
                .get_mut_commands()
                .retain(|cmd: &WindowCommand| !matches!(cmd, WindowCommand::Close(_)));
            if self.get_background_frozen() {
                self.exit_background_freeze(true);
            }
            self.cancel_all_active_pointers();
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
            let from_inactive_bg: bool = was_terminated || prev_state == AppState::Background;
            if matches!(event, SystemEvent::FocusChanged(true)) && (from_inactive_bg || was_frozen)
            {
                synthesize_foreground = true;
            }
        }
        let (mut primary_slots, primary_count): ([Option<SystemEvent>; 4], usize) = self
            .get_mut_system_event_normalizer()
            .normalize_stack(event);
        let (mut fg_slots, fg_count): ([Option<SystemEvent>; 4], usize) = if synthesize_foreground {
            self.get_mut_system_event_normalizer()
                .normalize_stack(SystemEvent::Foreground)
        } else {
            ([None, None, None, None], 0)
        };
        let next_state: AppState = self.get_system_event_normalizer().state();
        let _: bool = self.get_context().set_app_state(next_state);
        for slot in primary_slots.iter_mut().take(primary_count) {
            if let Some(ui_event) = slot.take() {
                self.dispatch_single_canonical_system_event(ui_event);
            }
        }
        for slot in fg_slots.iter_mut().take(fg_count) {
            if let Some(ui_event) = slot.take() {
                self.dispatch_single_canonical_system_event(ui_event);
            }
        }
    }

    /// Dispatches a single canonicalized system event through state hooks, visible lifecycles, and global listeners.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `SystemEvent` - Canonical system event to deliver.
    fn dispatch_single_canonical_system_event(&mut self, ui_event: SystemEvent) {
        self.forward_guest_event(GuestHostEvent::System(ui_event.clone()));
        let is_background: bool = matches!(ui_event, SystemEvent::Background);
        let should_unfreeze_before_dispatch: bool = matches!(
            ui_event,
            SystemEvent::Appear | SystemEvent::Foreground | SystemEvent::Terminate
        );
        if should_unfreeze_before_dispatch && self.get_background_frozen() {
            let schedule_redraw: bool = !matches!(ui_event, SystemEvent::Terminate);
            self.exit_background_freeze(schedule_redraw);
        }
        match &ui_event {
            SystemEvent::FocusChanged(focused) => {
                self.get_mut_window_state().set_focused(*focused);
                let _: bool = self.get_context().set_window_focused(*focused);
                if !*focused {
                    self.cancel_all_active_pointers();
                }
            }
            SystemEvent::Resize {
                width,
                height,
                scale_factor,
            } => {
                let safe_scale: f32 = if scale_factor.is_finite() {
                    scale_factor.clamp(0.25, 16.0)
                } else {
                    1.0
                };
                let next_pw: u32 = ((*width) * safe_scale).round().max(1.0) as u32;
                let next_ph: u32 = ((*height) * safe_scale).round().max(1.0) as u32;
                let prev_ws: WindowState = self.get_window_state();
                let dpi_changed: bool = (prev_ws.get_scale_factor() - safe_scale).abs() > 0.001;
                let dims_changed: bool = prev_ws.get_physical_width() != next_pw
                    || prev_ws.get_physical_height() != next_ph
                    || prev_ws.get_scale_factor().to_bits() != safe_scale.to_bits()
                    || (prev_ws.get_logical_width() - *width).abs() > 1e-3
                    || (prev_ws.get_logical_height() - *height).abs() > 1e-3;
                if dims_changed {
                    self.get_mut_window_state().set_logical_width(*width);
                    self.get_mut_window_state().set_logical_height(*height);
                    self.get_mut_window_state().set_scale_factor(safe_scale);
                    self.get_mut_window_state().set_physical_width(next_pw);
                    self.get_mut_window_state().set_physical_height(next_ph);
                }
                let breakpoint_tier: Breakpoint = self.get_window_state().breakpoint();
                let logical_size: Size = Size::new(*width, *height);
                let next_orientation: ScreenOrientation =
                    ScreenOrientation::from_size(*width, *height);
                core_batch_updates(|| {
                    let _: bool = self.get_context().set_breakpoint(breakpoint_tier);
                    let _: bool = self.get_context().set_viewport_size(logical_size);
                    let _: bool = self.get_context().set_orientation(next_orientation);
                });
                let differs_from_rendered: bool = self.get_last_rendered_scale() > 0.0
                    && (self.get_last_rendered_scale().to_bits() != safe_scale.to_bits()
                        || (self.get_last_rendered_viewport().get_width() - *width).abs() > 1e-3
                        || (self.get_last_rendered_viewport().get_height() - *height).abs() > 1e-3
                        || self.get_renderer().get_surface_width() != next_pw
                        || self.get_renderer().get_surface_height() != next_ph);
                if dims_changed || differs_from_rendered {
                    self.flush_reactive_and_scene_updates();
                    let scene: SceneHandle = self.get_scene().clone();
                    scene.with_write(
                        |tree: &mut SceneTree| {
                            let root: NodeId = tree.get_root();
                            let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
                        },
                        (),
                    );
                    self.set_pending_full_damage(if dpi_changed {
                        FullRedrawReason::DpiChange
                    } else {
                        FullRedrawReason::Resize
                    });
                    if dims_changed {
                        self.clear_hover_chain();
                    }
                    notify_frame_needed();
                }
            }
            SystemEvent::SafeAreaChanged(raw_insets) => {
                let insets: SafeAreaInsets = Self::sanitize_safe_area(*raw_insets);
                let previous_insets: SafeAreaInsets = self.get_window_state().get_safe_area();
                let signal_changed: bool = self.get_context().set_safe_area(insets);
                if insets != previous_insets || signal_changed {
                    self.get_mut_window_state().set_safe_area(insets);
                    let scene: SceneHandle = self.get_scene().clone();
                    scene.with_write(
                        |tree: &mut SceneTree| {
                            let root: NodeId = tree.get_root();
                            let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
                        },
                        (),
                    );
                    self.set_pending_full_damage(FullRedrawReason::Forced);
                    notify_frame_needed();
                }
            }
            SystemEvent::OrientationChanged(orient) => {
                let _: bool = self.get_context().set_orientation(*orient);
            }
            SystemEvent::ThemeChanged(mode) => {
                let previous_theme: ThemeMode = self.get_window_state().get_system_theme();
                let next_dark: bool = *mode == ThemeMode::Dark;
                let theme_signal_changed: bool = self.get_context().set_theme_mode(*mode);
                let dark_signal_changed: bool =
                    self.get_context().set_system_prefers_dark(next_dark);
                let signal_changed: bool = theme_signal_changed || dark_signal_changed;
                if *mode != previous_theme || signal_changed {
                    self.get_mut_window_state().set_system_theme(*mode);
                    let theme_bg: Color = if next_dark {
                        APP_DARK_CLEAR_COLOR
                    } else {
                        COLOR_WHITE
                    };
                    self.sync_window_background_color(theme_bg, false);
                    let dpr: f32 = self.get_window_state().get_scale_factor();
                    let cur_ctx: PrewarmContextKey =
                        self.get_route_prewarmer().get_active_context();
                    let mut next_ctx: PrewarmContextKey =
                        PrewarmContextKey::from_context(cur_ctx.get_resource_version(), *mode, dpr);
                    next_ctx.set_locale_hash(cur_ctx.get_locale_hash());
                    let _: usize = self.get_mut_route_prewarmer().invalidate_context(next_ctx);
                    self.set_pending_full_damage(FullRedrawReason::Forced);
                    notify_frame_needed();
                }
            }
            SystemEvent::LocaleChanged(locale) => {
                let _: bool = self.get_context().set_locale(locale.clone());
                let next_ctx: PrewarmContextKey = self
                    .get_route_prewarmer()
                    .get_active_context()
                    .with_locale(locale.as_str());
                let _: usize = self.get_mut_route_prewarmer().invalidate_context(next_ctx);
            }
            SystemEvent::KeyboardVisibilityChanged { visible, height } => {
                let safe_height: f32 = if *visible && height.is_finite() && *height > 0.0 {
                    *height
                } else {
                    0.0
                };
                let effective_visible: bool = *visible && safe_height > 0.0;
                core_batch_updates(|| {
                    let _: bool = self.get_context().set_keyboard_visible(effective_visible);
                    let _: bool = self.get_context().set_keyboard_height(safe_height);
                });
                if !effective_visible {
                    self.set_last_ime_active(false);
                }
                let vp_h: f32 = self.get_window_state().get_logical_height();
                let safe_top: f32 = self.get_window_state().get_safe_area().get_top();
                let scene: SceneHandle = self.get_scene().clone();
                let adjusted: bool = scene.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_keyboard_inset(effective_visible, safe_height, vp_h, safe_top)
                    },
                    false,
                );
                if adjusted {
                    self.set_pending_damage(DamageRegion::full());
                    self.set_pending_full_redraw_reason(FullRedrawReason::Forced);
                    notify_frame_needed();
                }
            }
            SystemEvent::LowPowerModeChanged(enabled) => {
                let _: bool = self.get_context().set_low_power_mode(*enabled);
            }
            SystemEvent::NetworkStatusChanged(status) => {
                let _: bool = self.get_context().set_network_status(*status);
            }
            SystemEvent::BackPressed => {
                if self.is_guest_hot_swap_active() {
                    return;
                }
                let next_back: u64 = self.get_context().system_back().wrapping_add(1);
                let _: bool = self.get_context().set_system_back(next_back);
                if self.get_context().exit_requested() && self.get_running() {
                    let wid: WindowId = self.get_window_state().get_id();
                    self.queue_window_command(WindowCommand::Close(wid));
                    self.set_running(false);
                }
            }
            SystemEvent::DeepLink(uri) => {
                if let Ok(parsed) = DeepLinkEvent::parse(uri.as_str()) {
                    let _: bool = self.set_deep_link(Some(parsed));
                }
            }
            SystemEvent::Inactive | SystemEvent::Disappear => {
                self.cancel_all_active_pointers();
            }
            SystemEvent::Background => {
                self.cancel_all_active_pointers();
                let _: usize = self
                    .get_mut_page_lifecycle()
                    .apply_boundary_event(LifecycleBoundaryEvent::OsBackground);
            }
            SystemEvent::Terminate => {
                self.cancel_all_active_pointers();
                let _: usize = self.get_mut_route_prewarmer().cancel_all();
                let _: usize = self
                    .get_mut_page_lifecycle()
                    .apply_boundary_event(LifecycleBoundaryEvent::OsBackground);
                let guest_mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
                    let Self { guest_hot_swap, .. } = self;
                    guest_hot_swap.clone()
                };
                if let Some(mgr_rc) = guest_mgr_opt
                    && let Ok(mut mgr) = mgr_rc.try_borrow_mut()
                    && let Some(guest) = mgr.active_runtime_mut()
                {
                    guest.shutdown();
                }
                let storage_entries: Vec<(String, String)> = self
                    .get_storage()
                    .get_entries()
                    .iter()
                    .map(|(k, v): (&String, &String)| (k.clone(), v.clone()))
                    .collect();
                if !storage_entries.is_empty() {
                    let persistent: PlatformStorageHandle = self.get_context().storage_handle();
                    for (key, value) in storage_entries.into_iter() {
                        let _: Result<(), PlatformError> = persistent.set(&key, &value);
                    }
                }
                self.set_running(false);
            }
            SystemEvent::Appear => {
                self.set_pending_full_damage(FullRedrawReason::Forced);
                notify_frame_needed();
            }
            SystemEvent::Foreground => {
                let _: usize = self
                    .get_mut_page_lifecycle()
                    .apply_boundary_event(LifecycleBoundaryEvent::OsForeground);
                self.set_pending_full_damage(FullRedrawReason::Forced);
                notify_frame_needed();
            }
            SystemEvent::MemoryWarning(pressure) => {
                let _: MemoryTrimReport = self.trim_memory(*pressure);
            }
            SystemEvent::ClipboardChanged => {}
            SystemEvent::DeviceMotion(sample) => {
                record_latest_device_motion(*sample);
                let _: bool = self.get_context().set_device_motion(*sample);
            }
            SystemEvent::A11yPreferencesChanged(prefs) => {
                let clean: A11yPreferences = prefs.sanitized();
                self.set_last_a11y_prefs(clean);
            }
            SystemEvent::A11yActionRequested(target, action) => {
                let _: bool = self.dispatch_a11y_action(*target, action.clone());
            }
            SystemEvent::FileDrop(_) => {
                notify_frame_needed();
            }
        }
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self
            .get_scene()
            .with_read(SceneTree::collect_visible_lifecycles, Vec::new());
        if !observers.is_empty() {
            dispatch_lifecycle_system_event(&observers, &ui_event);
        }
        dispatch_system_event_listeners(&ui_event);
        if matches!(ui_event, SystemEvent::Terminate) {
            self.get_mut_context().clear_pending_timers();
        }
        if is_background {
            self.enter_background_freeze();
        }
    }

    /// Releases regeneratable prefetch, frozen-page, glyph atlas, text shaping, and paint fragment caches according to `pressure`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application instance.
    /// - `MemoryPressure` - OS memory pressure severity.
    ///
    /// # Returns
    ///
    /// - `MemoryTrimReport` - Deterministic telemetry of trimmed caches and evicted pages.
    pub fn trim_memory(&mut self, pressure: MemoryPressure) -> MemoryTrimReport {
        let now_ms: u64 = self.get_monotonic_clock_ns() / 1_000_000;
        let action: FallbackAction = self
            .get_mut_renderer()
            .apply_fallback_trigger(FallbackTrigger::MemoryPressure(pressure), now_ms);
        let mut prewarm_cancelled: usize = 0;
        let mut pages_evicted: usize = 0;
        let mut page_bytes_freed: usize = 0;
        match action {
            FallbackAction::TrimPrefetchAndColdCache { .. } => {
                prewarm_cancelled = self.get_mut_route_prewarmer().cancel_all();
                self.get_mut_route_prewarmer().set_enabled(false);
                let ev: PageEvictionReport = self.get_mut_page_lifecycle().enforce_budget();
                pages_evicted = ev.get_evicted_page_ids().len();
                page_bytes_freed = ev.get_reconstructible_bytes_freed();
            }
            FallbackAction::None => {
                if pressure == MemoryPressure::Normal {
                    self.get_mut_route_prewarmer().set_enabled(true);
                }
            }
            FallbackAction::AdjustPresentCadence { .. }
            | FallbackAction::RouteLayerToCpuReference
            | FallbackAction::SwitchToCpuReference { .. } => {}
        }
        let (glyph_evictions, shaping_entries_cleared, fragment_cache_cleared): (u64, usize, bool) =
            self.get_mut_renderer().trim_caches(pressure);
        MemoryTrimReport::new(
            pressure,
            prewarm_cancelled,
            pages_evicted,
            page_bytes_freed,
            glyph_evictions,
            shaping_entries_cleared,
            fragment_cache_cleared,
        )
    }

    /// Copies the active scene text selection into the platform clipboard and returns the copied string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Copied UTF-8 selection, or `None` when nothing is selected.
    pub fn copy_selection(&mut self) -> Option<String> {
        let selected: String = self.get_scene().get_selected_text()?;
        let _: Result<(), PlatformError> = self.write_clipboard(selected.as_str());
        Some(selected)
    }

    /// Cuts the active selection from the currently focused `NodeKind::Input`, updates the local clipboard cache, fires `EventKind::Change`, and returns the removed text without invoking OS clipboard write commands.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cut UTF-8 text when a focused editable input held a non-empty selection.
    pub fn take_cut_selection(&mut self) -> Option<String> {
        let scene: SceneHandle = self.get_scene().clone();
        let (cut_text, cut_cbs): (Option<String>, Vec<(EventHandler, Event)>) = scene.with_write(
            |tree: &mut SceneTree| {
                tree.set_caret_visible(true);
                let Some(focused_id) = tree.get_focus().focused_node() else {
                    return (None, Vec::new());
                };
                let mut out: Vec<(EventHandler, Event)> = Vec::new();
                let mut cut: Option<String> = None;
                if let Some(node) = tree.get_node_mut(focused_id)
                    && let NodeKind::Input(state) = node.get_mut_kind()
                    && let Some(removed) = state.cut_selected()
                {
                    let updated: String = state.get_value().clone();
                    cut = Some(removed);
                    if let Some(handler) = node
                        .get_handlers()
                        .handler_for(&EventKind::Change(String::new()))
                    {
                        out.push((handler, Event::new(focused_id, EventKind::Change(updated))));
                    }
                }
                if cut.is_some() {
                    let mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
                    tree.mark_dirty(focused_id, mask);
                }
                (cut, out)
            },
            (None, Vec::new()),
        );
        if let Some(removed) = cut_text {
            SystemCapabilities::cache_clipboard_text(removed.as_str());
            self.sync_ime_focus();
            self.invoke_callbacks(cut_cbs);
            return Some(removed);
        }
        None
    }

    /// Cuts the active selection from the currently focused `NodeKind::Input`, copies it to the clipboard, fires `EventKind::Change`, and returns the removed text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cut UTF-8 text when a focused editable input held a non-empty selection.
    pub fn cut_selection(&mut self) -> Option<String> {
        let removed: String = self.take_cut_selection()?;
        let _: Result<(), PlatformError> = self.write_clipboard(removed.as_str());
        Some(removed)
    }

    /// Hit-tests `pos` in logical screen coordinates against a `NodeKind::Text` node to resolve its character index.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target text node handle.
    /// - `Point` - Screen-space logical pointer coordinates.
    /// - `(bool, f32)` - Tuple `(use_native_text_metrics, scale_factor)` matching layout/render text measurement.
    ///
    /// # Returns
    ///
    /// - `usize` - Nearest character index in `0..=char_len`.
    #[must_use]
    fn hit_test_text_node_char(
        tree: &SceneTree,
        node_id: NodeId,
        pos: Point,
        native_metrics: (bool, f32),
    ) -> usize {
        let Some(node) = tree.get_node(node_id) else {
            return 0;
        };
        let NodeKind::Text(content) = node.get_kind() else {
            return 0;
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let outer: Rect = layout_box.get_bounds();
        let content_rect: Rect = layout_box.get_content_bounds();
        let screen_outer: Rect = tree.node_screen_bounds(node_id).unwrap_or(outer);
        let screen_content: Rect = Rect::new(
            screen_outer.get_x() + (content_rect.get_x() - outer.get_x()),
            screen_outer.get_y() + (content_rect.get_y() - outer.get_y()),
            content_rect.get_width(),
            content_rect.get_height(),
        );
        with_native_text_metrics(native_metrics.0, native_metrics.1, || {
            hit_test_text_char(
                content.as_str(),
                node.style_ref().get_text(),
                screen_content,
                pos,
            )
        })
    }

    /// Hit-tests `pos` in logical screen coordinates against a `NodeKind::Input` node to resolve its caret character index.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target input node handle.
    /// - `Point` - Screen-space logical pointer coordinates.
    /// - `(bool, f32)` - Tuple `(use_native_text_metrics, scale_factor)` matching layout/render text measurement.
    ///
    /// # Returns
    ///
    /// - `usize` - Nearest character index in `0..=value.chars().count()`.
    #[must_use]
    fn hit_test_input_node_char(
        tree: &SceneTree,
        node_id: NodeId,
        pos: Point,
        native_metrics: (bool, f32),
    ) -> usize {
        let Some(node) = tree.get_node(node_id) else {
            return 0;
        };
        let NodeKind::Input(state) = node.get_kind() else {
            return 0;
        };
        if state.get_value().is_empty() {
            return 0;
        }
        let layout_box: LayoutBox = node.get_layout_box();
        let outer: Rect = layout_box.get_bounds();
        let content_rect: Rect = layout_box.get_content_bounds();
        let screen_outer: Rect = tree.node_screen_bounds(node_id).unwrap_or(outer);
        let screen_content: Rect = Rect::new(
            screen_outer.get_x() + (content_rect.get_x() - outer.get_x()),
            screen_outer.get_y() + (content_rect.get_y() - outer.get_y()),
            content_rect.get_width(),
            content_rect.get_height(),
        );
        let mut text_style: TextStyle = node.style_ref().get_text();
        let line_h: f32 = (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
        let clearance: f32 = if screen_content.get_width() > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0
        {
            INPUT_LEADING_CARET_CLEARANCE_PX
        } else {
            0.0
        };
        let text_origin_x: f32 = screen_content.get_x() + clearance;
        let text_avail_w: f32 = (screen_content.get_width() - clearance).max(0.0);
        let input_scroll: Point = layout_box.get_scroll_offset();
        let input_scroll_x: f32 = if input_scroll.get_x().is_finite() {
            input_scroll.get_x().max(0.0)
        } else {
            0.0
        };
        let input_scroll_y: f32 = if input_scroll.get_y().is_finite() {
            input_scroll.get_y().max(0.0)
        } else {
            0.0
        };
        with_native_text_metrics(native_metrics.0, native_metrics.1, || {
            let masked_len: usize = if state.get_password() {
                InputNodeState::grapheme_count(state.get_value().as_str())
            } else {
                0
            };
            let text_rect: Rect = if state.get_multiline() {
                let content_h: f32 = layout_box
                    .get_content_size()
                    .get_height()
                    .max(screen_content.get_height());
                Rect::new(
                    text_origin_x - input_scroll_x,
                    screen_content.get_y() - input_scroll_y,
                    text_avail_w,
                    content_h,
                )
            } else {
                text_style.set_overflow(TextOverflow::Clip);
                let display_str: String = if state.get_password() {
                    "*".repeat(masked_len)
                } else {
                    state.get_value().clone()
                };
                let pan_offset: f32 = if node.get_interaction().get_focused() && text_avail_w > 8.0
                {
                    let caret_prefix: &str = state.caret_prefix_for_display(display_str.as_str());
                    let caret_w: f32 = DeterministicTextMeasurer
                        .measure_size(caret_prefix, text_style, None)
                        .get_width();
                    let visible_limit: f32 = (text_avail_w - 6.0).max(1.0);
                    if caret_w > visible_limit {
                        caret_w - visible_limit
                    } else {
                        0.0
                    }
                } else {
                    0.0
                };
                let full_w: f32 = DeterministicTextMeasurer
                    .measure_size(display_str.as_str(), text_style, None)
                    .get_width()
                    .ceil()
                    + 4.0;
                let v_off: f32 = ((screen_content.get_height() - line_h) * 0.5).max(0.0);
                Rect::new(
                    text_origin_x - pan_offset,
                    screen_content.get_y() + v_off,
                    (text_avail_w + pan_offset).max(full_w),
                    line_h,
                )
            };
            if state.get_password() {
                let masked: String = "*".repeat(masked_len);
                let grapheme_idx: usize =
                    hit_test_text_char(masked.as_str(), text_style, text_rect, pos);
                return InputNodeState::char_index_for_grapheme_index(
                    state.get_value().as_str(),
                    grapheme_idx,
                );
            }
            hit_test_text_char(state.get_value().as_str(), text_style, text_rect, pos)
        })
    }

    /// Computes a 64-bit FNV-1a fingerprint of `text` for diffing synced OS IME contexts without storing duplicate strings.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 input text.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic FNV-1a digest.
    #[must_use]
    fn hash_ime_context_text(text: &str) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for &byte in text.as_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash
    }

    /// Returns `true` when two logical IME anchor rectangles differ by more than `0.05` pt on any coordinate or extent.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Previously submitted IME rectangle.
    /// - `Rect` - Newly computed IME rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an updated IME rect should be sent to the backend.
    #[must_use]
    fn ime_rects_differ(lhs: Rect, rhs: Rect) -> bool {
        (lhs.get_x() - rhs.get_x()).abs() > 0.05
            || (lhs.get_y() - rhs.get_y()).abs() > 0.05
            || (lhs.get_width() - rhs.get_width()).abs() > 0.05
            || (lhs.get_height() - rhs.get_height()).abs() > 0.05
    }

    /// Reads the active visible non-disabled focused `NodeKind::Input`, returning its handle, logical screen-space caret rect, and unmasked UTF-16 selection context.
    ///
    /// # Returns
    ///
    /// - `(Option<NodeId>, Rect, String, usize, usize)` - Tuple `(active_node, caret_rect, context_text, sel_utf16_start, sel_utf16_len)`.
    #[must_use]
    fn resolve_focused_input_ime(&self) -> (Option<NodeId>, Rect, String, usize, usize) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let use_native: bool = true;
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let use_native: bool = self.uses_native_text_metrics();
        let scale: f32 = self.get_window_state().get_scale_factor();
        self.get_scene().with_read(
            |tree: &SceneTree| {
                let Some(fid) = tree.get_focus().focused_node() else {
                    return (None, Rect::default(), String::new(), 0, 0);
                };
                if !tree.is_node_visible(fid) {
                    return (None, Rect::default(), String::new(), 0, 0);
                }
                let Some(node) = tree.get_node(fid) else {
                    return (None, Rect::default(), String::new(), 0, 0);
                };
                if let NodeKind::Input(input_element) = node.get_kind()
                    && !input_element.get_disabled()
                {
                    let rect: Rect = with_native_text_metrics(use_native, scale, || {
                        tree.input_caret_screen_rect(fid)
                    })
                    .or_else(|| tree.node_screen_bounds(fid))
                    .unwrap_or_else(|| node.get_layout_box().get_bounds());
                    let (ctx_text, sel_start, sel_len): (String, usize, usize) =
                        if input_element.get_password() {
                            (String::new(), 0, 0)
                        } else {
                            let val: &str = input_element.get_value().as_str();
                            let (start_b, end_b): (usize, usize) =
                                if let Some((sb, eb)) = input_element.selection_byte_range() {
                                    (sb.min(val.len()), eb.min(val.len()))
                                } else {
                                    let cb: usize = input_element.get_caret().min(val.len());
                                    (cb, cb)
                                };
                            let mut sb_safe: usize = start_b;
                            while sb_safe > 0 && !val.is_char_boundary(sb_safe) {
                                sb_safe -= 1;
                            }
                            let mut eb_safe: usize = end_b.max(sb_safe);
                            while eb_safe > sb_safe && !val.is_char_boundary(eb_safe) {
                                eb_safe -= 1;
                            }
                            (
                                val.to_string(),
                                val[..sb_safe].encode_utf16().count(),
                                val[sb_safe..eb_safe].encode_utf16().count(),
                            )
                        };
                    return (Some(fid), rect, ctx_text, sel_start, sel_len);
                }
                (None, Rect::default(), String::new(), 0, 0)
            },
            (None, Rect::default(), String::new(), 0, 0),
        )
    }

    /// Forwards updated IME surrounding text and UTF-16 selection range to the platform backend only when their fingerprint changed.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `&str` - Active focused input UTF-8 text (empty when masked or unfocused).
    /// - `usize` - Selection start offset in UTF-16 code units.
    /// - `usize` - Selection length in UTF-16 code units.
    fn sync_ime_context_if_changed(
        &mut self,
        wid: WindowId,
        text: &str,
        sel_start: usize,
        sel_len: usize,
    ) {
        let sig: (u64, usize, usize) = (Self::hash_ime_context_text(text), sel_start, sel_len);
        if self.get_last_ime_context_sig() == sig {
            return;
        }
        self.set_last_ime_context_sig(sig);
        let Self { platform, .. } = self;
        platform.sync_ime_context(wid, text, sel_start, sel_len);
    }

    /// Synchronizes OS soft-keyboard / IME visibility with the currently focused `NodeKind::Input`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    fn sync_ime_focus(&mut self) {
        self.sync_ime_focus_forced(false);
    }

    /// Synchronizes OS soft-keyboard / IME visibility, optionally re-emitting `show` when re-tapping an already-focused input.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `bool` - When `true`, forces re-sending the OS IME show command even if the same input remained logically focused.
    fn sync_ime_focus_forced(&mut self, force_show: bool) {
        let (active_node, input_rect, ctx_text, sel_start, sel_len): (
            Option<NodeId>,
            Rect,
            String,
            usize,
            usize,
        ) = self.resolve_focused_input_ime();
        if active_node.is_some() {
            let wid: WindowId = self.get_window_state().get_id();
            self.sync_ime_context_if_changed(wid, ctx_text.as_str(), sel_start, sel_len);
        }
        self.apply_ime_focus_state(active_node, input_rect, force_show);
    }

    /// Applies pre-resolved IME focus state to the platform backend without re-borrowing `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `Option<NodeId>` - Active visible non-disabled focused input node, if any.
    /// - `Rect` - Screen-space logical bounds of the focused input caret.
    /// - `bool` - When `true`, forces re-emitting the OS IME show command.
    fn apply_ime_focus_state(
        &mut self,
        active_node: Option<NodeId>,
        input_rect: Rect,
        force_show: bool,
    ) {
        let next_active: bool = active_node.is_some();
        let prev_active: bool = self.get_last_ime_active();
        let prev_rect: Rect = self.get_last_ime_rect();
        let prev_node: Option<NodeId> = {
            let Self { last_ime_node, .. } = self;
            *last_ime_node
        };
        if !next_active {
            if !prev_active && prev_node.is_none() {
                return;
            }
            self.set_last_ime_active(false);
            self.set_last_ime_node(None);
            self.set_last_ime_rect(Rect::default());
            self.set_last_ime_context_sig((0, 0, 0));
            let wid: WindowId = self.get_window_state().get_id();
            let cmd: WindowCommand = WindowCommand::SetIme(wid, false, Rect::default());
            let Self { platform, .. } = self;
            platform.sync_ime_context(wid, "", 0, 0);
            let _: Result<(), PlatformError> = platform.apply_command(cmd);
            let _: bool = dispatch_native_action(NATIVE_ACTION_IME, IME_ACTION_HIDE, "");
            return;
        }
        let same_node: bool = active_node == prev_node;
        let rect_changed: bool = Self::ime_rects_differ(prev_rect, input_rect);
        if same_node && !force_show && (!prev_active || !rect_changed) {
            return;
        }
        let should_show_soft_keyboard: bool = force_show || !same_node;
        self.set_last_ime_active(true);
        self.set_last_ime_node(active_node);
        let mut resolved_rect: Rect = input_rect;
        if self.get_context().keyboard_visible() {
            let kb_h: f32 = self.get_context().keyboard_height();
            let vp_h: f32 = self.get_window_state().get_logical_height();
            let safe_top: f32 = self.get_window_state().get_safe_area().get_top();
            let scene: SceneHandle = self.get_scene().clone();
            let lifted: bool = scene.with_write(
                |tree: &mut SceneTree| {
                    if tree.get_keyboard_inset_height() <= 0.0 && kb_h > 0.0 {
                        tree.set_keyboard_inset(true, kb_h, vp_h, safe_top)
                    } else {
                        tree.request_keyboard_avoidance();
                        tree.ensure_focused_input_visible_above_keyboard()
                    }
                },
                false,
            );
            if lifted {
                let (post_node, post_rect, _, _, _): (Option<NodeId>, Rect, String, usize, usize) =
                    self.resolve_focused_input_ime();
                if post_node.is_some() {
                    resolved_rect = post_rect;
                }
                self.set_pending_damage(DamageRegion::full());
                self.set_pending_full_redraw_reason(FullRedrawReason::Forced);
                notify_frame_needed();
            }
        }
        self.set_last_ime_rect(resolved_rect);
        let wid: WindowId = self.get_window_state().get_id();
        let cmd: WindowCommand = WindowCommand::SetIme(wid, true, resolved_rect);
        let Self { platform, .. } = self;
        let _: Result<(), PlatformError> = platform.apply_command(cmd);
        if should_show_soft_keyboard {
            let rect_csv: String = format!(
                "{:.1},{:.1},{:.1},{:.1}",
                resolved_rect.get_x(),
                resolved_rect.get_y(),
                resolved_rect.get_width(),
                resolved_rect.get_height()
            );
            let _: bool = dispatch_native_action(NATIVE_ACTION_IME, IME_ACTION_SHOW, &rect_csv);
        }
    }

    /// Configures the cross-platform maximum frame rate (`None` or `Some(0)` = uncapped unlimited FPS, the default).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `Option<u32>` - Optional explicit positive FPS cap, or `None` for uncapped maximum FPS.
    pub fn set_fps_limit(&mut self, limit: Option<u32>) {
        let normalized: Option<u32> = limit.filter(|item_val: &u32| *item_val > 0);
        let _: bool = self.get_context().set_fps_limit(normalized);
        self.set_fps_budget_accum(0.0);
    }

    /// Returns the active cross-platform FPS limit (`None` = unlimited maximum FPS).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Active frame rate cap, or `None` when uncapped.
    #[must_use]
    pub fn fps_limit(&self) -> Option<u32> {
        self.get_context().fps_limit()
    }

    /// Registers a `GameEngineHost` so all incoming OS/Web `WindowEvent`s are automatically forwarded to its `InputState`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `GameEngineHost` - Game engine host handle to attach.
    pub fn attach_game_host(&mut self, host: GameEngineHost) {
        self.get_mut_game_hosts().push(host);
    }

    /// Returns `true` when any node transition animation, inertial scroll, or blinking text caret is actively running.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether animations need continuous frame stepping.
    #[must_use]
    pub fn has_active_animations(&self) -> bool {
        if self.get_background_frozen() {
            return false;
        }
        if self.get_scene().has_active_transitions() {
            return true;
        }
        let vel: Point = self.get_scroll_velocity();
        if vel.get_x().hypot(vel.get_y()) > 1.5 {
            return true;
        }
        let smooth: Point = self.get_smooth_scroll_pending();
        if smooth.get_x().hypot(smooth.get_y()) > SMOOTH_SCROLL_SETTLE_EPS {
            return true;
        }
        if self.get_gesture_arena().get_active() == ActiveGesture::Pending
            && !self.get_long_press_fired()
            && self.get_active_pointers().len() == 1
            && matches!(
                self.get_gesture_arena().get_primary_device(),
                PointerDevice::Touch | PointerDevice::Stylus
            )
        {
            return true;
        }
        self.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|id: NodeId| tree.get_node(id))
                    .map(|scene_node: &SceneNode| {
                        matches!(scene_node.get_kind(), NodeKind::Input(_))
                    })
                    .unwrap_or(false)
            },
            false,
        )
    }

    /// Mounts a root `Component` or `NodeId` into the application's scene root with an ambient `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `CallbackFn` - Zero-argument root builder closure invoking `view!` or components.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root content node handle.
    pub fn mount<CallbackFn, CodeValue>(&mut self, builder: CallbackFn) -> NodeId
    where
        CallbackFn: FnOnce() -> CodeValue,
        CodeValue: Component,
    {
        let prev_cleanup: Option<Box<dyn FnOnce()>> = {
            let Self {
                mount_owner_tag,
                mount_cleanup,
                ..
            } = self;
            *mount_owner_tag = None;
            mount_cleanup.take()
        };
        if let Some(old) = prev_cleanup {
            old();
        }
        let ctx: Context = self.get_context().clone();
        let (owner_tag, cleanup_opt, root_child): CoreScopedMountOutput<NodeId> =
            core_run_in_mount_scope(|| {
                with_context(ctx, || {
                    let component: CodeValue = builder();
                    component.mount()
                })
            });
        {
            let Self {
                mount_owner_tag,
                mount_cleanup,
                ..
            } = self;
            *mount_owner_tag = owner_tag;
            *mount_cleanup = cleanup_opt;
        }
        let scene: SceneHandle = self.get_scene().clone();
        let root: NodeId = scene.with_read(SceneTree::get_root, NodeId::default());
        scene.replace_children_safe(root, vec![root_child]);
        scene.activate_subtree(root_child);
        self.set_pending_full_damage(FullRedrawReason::Forced);
        root_child
    }

    /// Returns the active `PlatformKind`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Active execution platform.
    #[must_use]
    pub fn platform_kind(&self) -> PlatformKind {
        let Self { platform, .. } = self;
        platform.kind()
    }

    /// Returns the active `PlatformCapabilities`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Hardware/OS capability matrix.
    #[must_use]
    pub fn platform_capabilities(&self) -> PlatformCapabilities {
        let Self { platform, .. } = self;
        platform.capabilities()
    }

    /// Returns the `RawWindowHandle` of the primary window.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Native OS window pointer bundle.
    #[must_use]
    pub fn raw_window_handle(&self) -> RawWindowHandle {
        let Self {
            platform,
            window_state,
            ..
        } = self;
        platform.raw_window_handle(window_state.get_id())
    }

    /// Compiles a fresh cross-platform `A11yTree` snapshot from the active retained `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `A11yTree` - Compiled accessibility tree with laid-out bounds and focus state.
    #[must_use]
    pub fn a11y_tree(&self) -> A11yTree {
        self.get_scene()
            .with_read(A11yTree::from_scene, A11yTree::default())
    }

    /// Queries the active host accessibility preferences (`reduced_motion`, `high_contrast`, `screen_reader_active`, `font_scale`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Sanitized accessibility preferences from the active platform backend.
    #[must_use]
    pub fn a11y_preferences(&self) -> A11yPreferences {
        let Self { platform, .. } = self;
        platform.accessibility_preferences().sanitized()
    }

    /// Dispatches a semantic `A11yAction` from VoiceOver, TalkBack, UIA, AT-SPI2, Web ARIA, or automated tests onto `target`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `NodeId` - Target scene node identifier.
    /// - `A11yAction` - Semantic accessibility action to perform.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the target node existed and the action was handled.
    pub fn dispatch_a11y_action(&mut self, target: NodeId, action: A11yAction) -> bool {
        let scene: SceneHandle = self.get_scene().clone();
        match action {
            A11yAction::Click => {
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        let Some(node) = tree.get_node(target) else {
                            return (false, Vec::new());
                        };
                        if node.a11y_props_ref().is_some_and(A11yProps::get_disabled)
                            || node.a11y_props_ref().is_some_and(A11yProps::get_hidden)
                        {
                            return (false, Vec::new());
                        }
                        let bounds: Rect = node.get_layout_box().get_bounds();
                        let center: Point = Point::new(
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        );
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        if let Some(handler) = node
                            .get_handlers()
                            .handler_for(&EventKind::Click(Point::default()))
                        {
                            out.push((handler, Event::new(target, EventKind::Click(center))));
                        }
                        (true, out)
                    },
                    (false, Vec::new()),
                );
                self.invoke_callbacks(cbs);
                handled
            }
            A11yAction::Focus => {
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        let Some(node) = tree.get_node(target) else {
                            return (false, Vec::new());
                        };
                        if node.a11y_props_ref().is_some_and(A11yProps::get_disabled)
                            || node.a11y_props_ref().is_some_and(A11yProps::get_hidden)
                        {
                            return (false, Vec::new());
                        }
                        (true, tree.update_focus(Some(target)))
                    },
                    (false, Vec::new()),
                );
                if handled {
                    self.sync_ime_focus();
                    self.invoke_callbacks(cbs);
                }
                handled
            }
            A11yAction::Blur => {
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        if tree.get_focus().focused_node() == Some(target) {
                            (true, tree.update_focus(None))
                        } else {
                            (false, Vec::new())
                        }
                    },
                    (false, Vec::new()),
                );
                if handled {
                    self.sync_ime_focus();
                    self.invoke_callbacks(cbs);
                }
                handled
            }
            A11yAction::SetValue(next_text) => {
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        let Some(node) = tree.get_node_mut(target) else {
                            return (false, Vec::new());
                        };
                        if node.a11y_props_ref().is_some_and(A11yProps::get_disabled) {
                            return (false, Vec::new());
                        }
                        let mut changed: bool = false;
                        if let NodeKind::Input(input_st) = node.get_mut_kind() {
                            if !input_st.get_disabled() {
                                input_st.set_value(next_text.clone());
                                changed = true;
                            }
                        } else if let Some(props) = node.a11y_props_ref().cloned() {
                            let mut updated_props: A11yProps = props;
                            let _: &mut A11yProps = updated_props.set_value(next_text.clone());
                            let _: &mut SceneNode = node.set_a11y(Some(updated_props));
                            changed = true;
                        }
                        if !changed {
                            return (false, Vec::new());
                        }
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        if let Some(handler) = node
                            .get_handlers()
                            .handler_for(&EventKind::Change(String::new()))
                        {
                            out.push((handler, Event::new(target, EventKind::Change(next_text))));
                        }
                        let dirty_mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                        tree.mark_dirty(target, dirty_mask | DIRTY_TEXT);
                        (true, out)
                    },
                    (false, Vec::new()),
                );
                self.invoke_callbacks(cbs);
                handled
            }
            A11yAction::Increment | A11yAction::Decrement => {
                let key_code: KeyCode = if matches!(action, A11yAction::Increment) {
                    KeyCode::ArrowRight
                } else {
                    KeyCode::ArrowLeft
                };
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        let Some(node) = tree.get_node(target) else {
                            return (false, Vec::new());
                        };
                        if node.a11y_props_ref().is_some_and(A11yProps::get_disabled) {
                            return (false, Vec::new());
                        }
                        let mods: Modifiers = Modifiers::default();
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        if let Some(handler) = node
                            .get_handlers()
                            .handler_for(&EventKind::KeyDown(key_code, mods))
                        {
                            out.push((
                                handler,
                                Event::new(target, EventKind::KeyDown(key_code, mods)),
                            ));
                        }
                        (true, out)
                    },
                    (false, Vec::new()),
                );
                self.invoke_callbacks(cbs);
                handled
            }
            A11yAction::ScrollBy(dx, dy) => {
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        if tree.get_node(target).is_none() {
                            return (false, Vec::new());
                        }
                        let cur: Point = tree
                            .get_node(target)
                            .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset())
                            .unwrap_or_default();
                        let next_off: Point =
                            Point::new((cur.get_x() + dx).max(0.0), (cur.get_y() + dy).max(0.0));
                        tree.set_scroll_offset(target, next_off);
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        if let Some(node) = tree.get_node(target)
                            && let Some(handler) = node
                                .get_handlers()
                                .handler_for(&EventKind::Scroll(Point::default()))
                        {
                            out.push((handler, Event::new(target, EventKind::Scroll(next_off))));
                        }
                        (true, out)
                    },
                    (false, Vec::new()),
                );
                self.invoke_callbacks(cbs);
                handled
            }
            A11yAction::Dismiss => {
                let mods: Modifiers = Modifiers::default();
                let (handled, cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                    |tree: &mut SceneTree| {
                        let Some(node) = tree.get_node(target) else {
                            return (false, Vec::new());
                        };
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        if let Some(handler) = node
                            .get_handlers()
                            .handler_for(&EventKind::KeyDown(KeyCode::Escape, mods))
                        {
                            out.push((
                                handler,
                                Event::new(target, EventKind::KeyDown(KeyCode::Escape, mods)),
                            ));
                        }
                        (true, out)
                    },
                    (false, Vec::new()),
                );
                self.invoke_callbacks(cbs);
                handled
            }
        }
    }

    /// Synchronizes the current `A11yTree` diff, live-region announcements, and queued `PlatformServiceHub` announcements to the active `PlatformBackend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    ///
    /// # Returns
    ///
    /// - `A11yTreeDiff` - Computed accessibility diff sent to the platform backend.
    pub fn sync_accessibility_to_platform(&mut self) -> A11yTreeDiff {
        self.sync_modal_focus_restoration();
        let scene: SceneHandle = self.get_scene().clone();
        let diff: A11yTreeDiff = {
            let Self { last_a11y_tree, .. } = self;
            if let Some(existing) = last_a11y_tree.as_mut() {
                scene.with_read(
                    |tree: &SceneTree| existing.sync_in_place(tree),
                    A11yTreeDiff::default(),
                )
            } else {
                let next_tree: A11yTree =
                    scene.with_read(A11yTree::from_scene, A11yTree::default());
                let initial_diff: A11yTreeDiff = A11yTree::diff(None, &next_tree);
                *last_a11y_tree = Some(next_tree);
                initial_diff
            }
        };
        let queued: Vec<A11yAnnouncement> = self.get_mut_services().drain_a11y_announcements();
        let wid: WindowId = self.get_window_state().get_id();
        if !diff.is_empty() {
            let Self {
                platform,
                last_a11y_tree,
                ..
            } = self;
            if let Some(active_tree) = last_a11y_tree.as_ref() {
                platform.sync_accessibility(wid, active_tree, &diff);
            }
            for ann in diff.get_live_announcements().iter() {
                platform.announce_accessibility(wid, ann);
            }
        }
        if !queued.is_empty() {
            let Self { platform, .. } = self;
            for ann in queued.iter() {
                platform.announce_accessibility(wid, ann);
            }
        }
        diff
    }

    /// Polls inbound assistive-technology actions and OS accessibility preference changes from the active `PlatformBackend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    fn poll_accessibility_bridge_inputs(&mut self) {
        let next_prefs: A11yPreferences = self.a11y_preferences();
        if next_prefs != self.get_last_a11y_prefs() {
            self.set_last_a11y_prefs(next_prefs);
            self.dispatch_window_event(WindowEvent::System(SystemEvent::A11yPreferencesChanged(
                next_prefs,
            )));
        }
        let actions: Vec<A11yActionRequest> = {
            let Self { platform, .. } = self;
            platform.poll_accessibility_actions()
        };
        for req in actions.into_iter() {
            let _: bool = self.dispatch_a11y_action(req.get_target(), req.get_action().clone());
        }
    }

    /// Tracks modal dialog lifecycle and restores keyboard focus to the pre-modal trigger when a modal dialog closes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    fn sync_modal_focus_restoration(&mut self) {
        let scene: SceneHandle = self.get_scene().clone();
        let (active_modal, cur_focus, cur_inside_modal): (Option<NodeId>, Option<NodeId>, bool) =
            scene.with_read(
                |tree: &SceneTree| {
                    let modal: Option<NodeId> = Self::find_active_modal_root(tree);
                    let focus: Option<NodeId> = tree.get_focus().focused_node();
                    let inside: bool = match (modal, focus) {
                        (Some(mid), Some(fid)) => {
                            let mut walk: Option<NodeId> = Some(fid);
                            let mut hit: bool = false;
                            while let Some(nid) = walk {
                                if nid == mid {
                                    hit = true;
                                    break;
                                }
                                walk = tree.get_node(nid).and_then(SceneNode::parent_id);
                            }
                            hit
                        }
                        _ => false,
                    };
                    (modal, focus, inside)
                },
                (None, None, false),
            );
        let prev_modal: Option<NodeId> = {
            let Self {
                last_active_modal, ..
            } = self;
            *last_active_modal
        };
        if active_modal.is_some() && prev_modal != active_modal {
            let Self {
                pre_modal_focus,
                last_active_modal,
                ..
            } = self;
            if prev_modal.is_none() {
                *pre_modal_focus = if cur_inside_modal { None } else { cur_focus };
            }
            *last_active_modal = active_modal;
        } else if active_modal.is_none() && prev_modal.is_some() {
            let restore_target: Option<NodeId> = {
                let Self {
                    pre_modal_focus,
                    last_active_modal,
                    ..
                } = self;
                *last_active_modal = None;
                pre_modal_focus.take()
            };
            if let Some(prev_node) = restore_target {
                let cbs: Vec<(EventHandler, Event)> = scene.with_write(
                    |tree: &mut SceneTree| {
                        let valid: bool = tree.is_node_visible(prev_node)
                            && tree.get_node(prev_node).is_some_and(|n: &SceneNode| {
                                n.get_alive()
                                    && n.get_interaction().get_focusable()
                                    && n.layout_ref().get_display() != Display::None
                                    && !n.a11y_props_ref().is_some_and(A11yProps::get_disabled)
                                    && !n.a11y_props_ref().is_some_and(A11yProps::get_hidden)
                            });
                        if valid {
                            tree.update_focus(Some(prev_node))
                        } else {
                            Vec::new()
                        }
                    },
                    Vec::new(),
                );
                if !cbs.is_empty() {
                    self.sync_ime_focus();
                    self.invoke_callbacks(cbs);
                }
            }
        }
    }

    /// Finds the topmost visible modal dialog root (`A11yProps::modal == true`) in preorder traversal.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Topmost visible modal dialog container node, if any.
    #[must_use]
    fn find_active_modal_root(tree: &SceneTree) -> Option<NodeId> {
        let mut stack: Vec<NodeId> = vec![tree.get_root()];
        let mut topmost: Option<NodeId> = None;
        while let Some(nid) = stack.pop() {
            let Some(node) = tree.get_node(nid) else {
                continue;
            };
            if node.layout_ref().get_display() == Display::None
                || node.style_ref().get_paint().get_opacity() <= 0.0
                || node.a11y_props_ref().is_some_and(A11yProps::get_hidden)
                || (matches!(node.get_kind(), NodeKind::Portal)
                    && node.style_ref().get_paint().get_pointer_events() == PointerEvents::None)
            {
                continue;
            }
            if node.a11y_props_ref().is_some_and(A11yProps::get_modal) {
                topmost = Some(nid);
            }
            let children: Vec<NodeId> = tree.children_iter(nid).collect();
            for child_id in children.into_iter().rev() {
                stack.push(child_id);
            }
        }
        topmost
    }

    /// Returns whether `node_id` lies inside `scope_root` with every ancestor visible and without crossing an unrelated nested `NodeKind::Portal`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate descendant node handle.
    /// - `NodeId` - Active root or modal scope boundary.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `node_id` is visible within `scope_root`.
    #[must_use]
    fn is_node_visible_in_scope(tree: &SceneTree, node_id: NodeId, scope_root: NodeId) -> bool {
        let mut cur: Option<NodeId> = Some(node_id);
        let mut reached_scope: bool = false;
        while let Some(nid) = cur {
            let Some(node) = tree.get_node(nid) else {
                return false;
            };
            if node.layout_ref().get_display() == Display::None
                || node.style_ref().get_paint().get_opacity() <= 0.0
            {
                return false;
            }
            if nid == scope_root {
                reached_scope = true;
                break;
            }
            if matches!(node.get_kind(), NodeKind::Portal) {
                return false;
            }
            cur = node.parent_id();
        }
        reached_scope
    }

    /// Walks upward from `start_id` within `scope_root` to find the nearest visible node owning a find shortcut scope with a `KeyDown` handler.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Starting node handle.
    /// - `NodeId` - Active root or modal scope boundary.
    ///
    /// # Returns
    ///
    /// - `Option<(NodeId, EventHandler)>` - Nearest matching find-scope node and its `KeyDown` handler.
    #[must_use]
    fn find_ancestor_find_scope(
        tree: &SceneTree,
        start_id: NodeId,
        scope_root: NodeId,
    ) -> Option<(NodeId, EventHandler)> {
        if !Self::is_node_visible_in_scope(tree, start_id, scope_root) {
            return None;
        }
        let probe_kind: EventKind = EventKind::KeyDown(KeyCode::F3, Modifiers::default());
        let mut cur: Option<NodeId> = Some(start_id);
        while let Some(nid) = cur {
            let Some(node) = tree.get_node(nid) else {
                break;
            };
            if node.get_interaction().get_find_scope()
                && let Some(handler) = node.get_handlers().handler_for(&probe_kind)
            {
                return Some((nid, handler));
            }
            if nid == scope_root || matches!(node.get_kind(), NodeKind::Portal) {
                break;
            }
            cur = node.parent_id();
        }
        None
    }

    /// Resolves the active find-shortcut target (`Ctrl+F` / `Cmd+F` / `F3`) prioritizing focused, selected, hovered, and visible scoped views.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `bool` - Whether keyboard focus currently resides in a `NodeKind::Input`.
    ///
    /// # Returns
    ///
    /// - `Option<(NodeId, EventHandler)>` - Target find-scope node and its `KeyDown` handler, if any.
    #[must_use]
    fn resolve_find_shortcut_target(
        tree: &SceneTree,
        focused_is_input: bool,
    ) -> Option<(NodeId, EventHandler)> {
        let active_modal: Option<NodeId> = Self::find_active_modal_root(tree);
        let scope_root: NodeId = active_modal.unwrap_or_else(|| tree.get_root());
        if let Some(fid) = tree.get_focus().focused_node()
            && let Some(found) = Self::find_ancestor_find_scope(tree, fid, scope_root)
        {
            return Some(found);
        }
        if let Some(sel) = tree.text_selection()
            && let Some(found) =
                Self::find_ancestor_find_scope(tree, sel.get_anchor_node(), scope_root)
        {
            return Some(found);
        }
        if let Some(hid) = tree.get_focus().hovered_node()
            && let Some(found) = Self::find_ancestor_find_scope(tree, hid, scope_root)
        {
            return Some(found);
        }
        if active_modal.is_none() && focused_is_input {
            return None;
        }
        let probe_kind: EventKind = EventKind::KeyDown(KeyCode::F3, Modifiers::default());
        let mut stack: Vec<NodeId> = vec![scope_root];
        let mut fallback: Option<(NodeId, EventHandler)> = None;
        while let Some(nid) = stack.pop() {
            let Some(node) = tree.get_node(nid) else {
                continue;
            };
            if node.layout_ref().get_display() == Display::None
                || node.style_ref().get_paint().get_opacity() <= 0.0
            {
                continue;
            }
            if nid != scope_root && matches!(node.get_kind(), NodeKind::Portal) {
                continue;
            }
            if node.get_interaction().get_find_scope()
                && let Some(handler) = node.get_handlers().handler_for(&probe_kind)
            {
                let bounds: Rect = node.get_layout_box().get_bounds();
                if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                    return Some((nid, handler));
                }
                if fallback.is_none() {
                    fallback = Some((nid, handler));
                }
            }
            let children: Vec<NodeId> = tree.children_iter(nid).collect();
            for child_id in children.into_iter().rev() {
                stack.push(child_id);
            }
        }
        fallback
    }

    /// Dynamically switches the rendering pipeline mode (`Auto`, `Software`, `Hardware`, `Hybrid`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `RenderMode` - Target render mode.
    pub fn set_render_mode(&mut self, mode: RenderMode) {
        let kind: PlatformKind = self.platform_kind();
        let caps: PlatformCapabilities = self.platform_capabilities();
        self.get_mut_renderer().switch_mode(kind, caps, mode);
        let id: WindowId = self.get_window_state().get_id();
        self.get_mut_command_queue()
            .push(WindowCommand::SetRenderMode(id, mode));
        self.set_pending_full_damage(FullRedrawReason::Forced);
    }

    /// Updates the live `AdaptiveRenderRouter` rollout mode (`RecommendOnly` vs `AutoSwitch`) on this app's renderer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `AdaptiveSwitchMode` - Requested adaptive switch mode.
    pub fn set_adaptive_switch_mode(&mut self, mode: AdaptiveSwitchMode) {
        self.get_mut_renderer().set_adaptive_switch_mode(mode);
    }

    /// Returns the active `AdaptiveRenderRouter` rollout mode (`RecommendOnly` vs `AutoSwitch`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveSwitchMode` - Active rollout switch mode.
    #[must_use]
    pub fn adaptive_switch_mode(&self) -> AdaptiveSwitchMode {
        self.get_renderer().adaptive_switch_mode()
    }

    /// Returns the live `AdaptiveRouterSnapshot` from this app's `Renderer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveRouterSnapshot` - Current adaptive router and handoff snapshot.
    #[must_use]
    pub fn adaptive_router_snapshot(&self) -> AdaptiveRouterSnapshot {
        self.get_renderer().adaptive_router_snapshot()
    }

    /// Returns the most recent truthful `AdaptiveFrameMetrics` snapshot from this app's `Renderer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveFrameMetrics` - Truthful per-frame observability snapshot.
    #[must_use]
    pub fn adaptive_frame_metrics(&self) -> AdaptiveFrameMetrics {
        self.get_renderer().adaptive_frame_metrics()
    }

    /// Queues a `WindowCommand` for immediate dispatch on the next frame tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `WindowCommand` - Command to queue.
    pub fn queue_window_command(&mut self, command: WindowCommand) {
        self.get_mut_command_queue().push(command);
    }

    /// Requests or releases OS/browser pointer lock for continuous raw relative mouse motion (`InputState::get_raw_pointer_delta`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `bool` - `true` to request pointer lock on the active window/canvas; `false` to release it.
    pub fn set_pointer_lock(&mut self, locked: bool) {
        let wid: WindowId = self.get_window_state().get_id();
        self.queue_window_command(WindowCommand::SetPointerLock(wid, locked));
    }

    /// Returns whether OS/browser pointer lock is currently reported active on the application window.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while pointer lock is active.
    #[must_use]
    pub fn is_pointer_locked(&self) -> bool {
        self.get_input_state().get_pointer_locked()
    }

    /// Sets exact physical pixel surface dimensions and DPI scale without truncating fractional logical sizes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `u32` - Exact physical surface width in device pixels.
    /// - `u32` - Exact physical surface height in device pixels.
    /// - `f32` - Active display DPI scale factor.
    pub fn set_exact_physical_viewport(&mut self, phys_w: u32, phys_h: u32, scale: f32) {
        let metrics: ViewportMetrics = ViewportMetrics::from_physical(phys_w, phys_h, scale);
        let safe_scale: f32 = metrics.get_scale_factor();
        let pw: u32 = metrics.get_physical_width();
        let ph: u32 = metrics.get_physical_height();
        let lw: f32 = metrics.get_logical_width() as f32;
        let lh: f32 = metrics.get_logical_height() as f32;
        let cur_ws: WindowState = self.get_window_state();
        let wid: WindowId = cur_ws.get_id();
        let lw_u32: u32 = metrics.get_logical_width().round().max(1.0) as u32;
        let lh_u32: u32 = metrics.get_logical_height().round().max(1.0) as u32;
        let ws_unchanged: bool = cur_ws.get_physical_width() == pw
            && cur_ws.get_physical_height() == ph
            && cur_ws.get_scale_factor().to_bits() == safe_scale.to_bits()
            && (cur_ws.get_logical_width() - lw).abs() < 1e-3
            && (cur_ws.get_logical_height() - lh).abs() < 1e-3;
        if ws_unchanged {
            if self.get_context().get_platform() == PlatformKind::Web {
                self.get_mut_platform()
                    .sync_live_resize_surface(wid, lw_u32, lh_u32, pw, ph, safe_scale);
            }
            let needs_surface_sync: bool = self.get_last_rendered_scale() > 0.0
                && (self.get_last_rendered_scale().to_bits() != safe_scale.to_bits()
                    || (self.get_last_rendered_viewport().get_width() - lw).abs() > 1e-3
                    || (self.get_last_rendered_viewport().get_height() - lh).abs() > 1e-3
                    || self.get_renderer().get_surface_width() != pw
                    || self.get_renderer().get_surface_height() != ph);
            if needs_surface_sync {
                let scene: SceneHandle = self.get_scene().clone();
                scene.with_write(
                    |tree: &mut SceneTree| {
                        let root: NodeId = tree.get_root();
                        let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
                    },
                    (),
                );
                self.set_pending_full_damage(FullRedrawReason::Resize);
                notify_frame_needed();
            }
            return;
        }
        let prev_scale: f32 = cur_ws.get_scale_factor();
        let dpi_changed: bool = (prev_scale - safe_scale).abs() > 0.001;
        self.get_mut_window_state().set_logical_width(lw);
        self.get_mut_window_state().set_logical_height(lh);
        self.get_mut_window_state().set_scale_factor(safe_scale);
        self.get_mut_window_state().set_physical_width(pw);
        self.get_mut_window_state().set_physical_height(ph);
        if self.get_context().get_platform() == PlatformKind::Web {
            self.get_mut_platform()
                .sync_live_resize_surface(wid, lw_u32, lh_u32, pw, ph, safe_scale);
        }
        let breakpoint_tier: Breakpoint = self.get_window_state().breakpoint();
        let next_size: Size = self.get_window_state().logical_size();
        let next_orientation: ScreenOrientation = ScreenOrientation::from_size(lw, lh);
        core_batch_updates(|| {
            let _: bool = self.get_context().set_breakpoint(breakpoint_tier);
            let _: bool = self.get_context().set_viewport_size(next_size);
            let _: bool = self.get_context().set_orientation(next_orientation);
        });
        self.flush_reactive_and_scene_updates();
        let scene: SceneHandle = self.get_scene().clone();
        scene.with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.get_root();
                let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
            },
            (),
        );
        self.clear_hover_chain();
        self.set_pending_full_damage(if dpi_changed {
            FullRedrawReason::DpiChange
        } else {
            FullRedrawReason::Resize
        });
        self.dispatch_system_event(SystemEvent::Resize {
            width: lw,
            height: lh,
            scale_factor: safe_scale,
        });
        notify_frame_needed();
    }

    /// Returns the authoritative lossless `ViewportMetrics` for the active window.
    ///
    /// # Returns
    ///
    /// - `ViewportMetrics` - Exact logical, physical, and scale metrics for this app.
    #[must_use]
    pub(crate) fn viewport_metrics(&self) -> ViewportMetrics {
        let ws: WindowState = self.get_window_state();
        ViewportMetrics::from_exact(
            f64::from(ws.get_logical_width()),
            f64::from(ws.get_logical_height()),
            ws.get_physical_width(),
            ws.get_physical_height(),
            ws.get_scale_factor(),
        )
    }

    /// Computes a lossless `TiledSurfacePlan` for the active window obeying `limits` without DPR reduction.
    ///
    /// # Arguments
    ///
    /// - `SurfaceTileLimit` - Maximum backing texture dimension and surface area supported by the target GPU.
    ///
    /// # Returns
    ///
    /// - `TiledSurfacePlan` - Single-surface or tiled 1:1 physical surface plan.
    #[must_use]
    pub fn plan_tiled_surface(&self, limits: SurfaceTileLimit) -> TiledSurfacePlan {
        self.viewport_metrics().plan_tiled_surface(limits)
    }

    /// Processes a single incoming `WindowEvent`, updating state, hit-testing, and dispatching UI callbacks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `WindowEvent` - Event received from the OS or test harness.
    pub fn dispatch_window_event(&mut self, event: WindowEvent) {
        record_window_event_breadcrumb(&event);
        if self.get_background_frozen() {
            match event {
                WindowEvent::Resized(..)
                | WindowEvent::SafeAreaChanged(..)
                | WindowEvent::ThemeChanged(..)
                | WindowEvent::Focused(..)
                | WindowEvent::CloseRequested(_)
                | WindowEvent::Lifecycle(_)
                | WindowEvent::DeepLink(_)
                | WindowEvent::System(_) => {}
                WindowEvent::PointerMove(..)
                | WindowEvent::PointerDown(..)
                | WindowEvent::PointerUp(..)
                | WindowEvent::PointerLeave(_)
                | WindowEvent::PointerCancel(..)
                | WindowEvent::PointerLockChanged(..)
                | WindowEvent::Scroll(..)
                | WindowEvent::KeyDown(..)
                | WindowEvent::KeyUp(..)
                | WindowEvent::TextInput(..)
                | WindowEvent::Ime(..)
                | WindowEvent::FileDrop(..)
                | WindowEvent::Gamepad(..)
                | WindowEvent::RedrawRequested(_) => {
                    return;
                }
            }
        }
        self.get_mut_input_state().ingest(&event);
        if !matches!(event, WindowEvent::System(_)) {
            self.forward_guest_event(GuestHostEvent::Window(event.clone()));
        }
        let guest_active: bool = self.is_guest_hot_swap_active();
        if guest_active
            && matches!(
                event,
                WindowEvent::PointerMove(..)
                    | WindowEvent::PointerDown(..)
                    | WindowEvent::PointerUp(..)
                    | WindowEvent::PointerLeave(_)
                    | WindowEvent::PointerCancel(..)
                    | WindowEvent::PointerLockChanged(..)
                    | WindowEvent::Scroll(..)
                    | WindowEvent::KeyDown(..)
                    | WindowEvent::KeyUp(..)
                    | WindowEvent::TextInput(..)
                    | WindowEvent::Ime(..)
                    | WindowEvent::DeepLink(_)
                    | WindowEvent::FileDrop(..)
            )
        {
            return;
        }
        let skip_game_key_for_input: bool = guest_active
            || (matches!(
                event,
                WindowEvent::KeyDown(..)
                    | WindowEvent::KeyUp(..)
                    | WindowEvent::TextInput(..)
                    | WindowEvent::Ime(..)
            ) && self.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_focus()
                        .focused_node()
                        .and_then(|fid: NodeId| tree.get_node(fid))
                        .is_some_and(|focused_node: &SceneNode| {
                            matches!(focused_node.get_kind(), NodeKind::Input(_))
                        })
                },
                false,
            ));
        if !skip_game_key_for_input {
            for host in self.get_game_hosts().iter() {
                host.ingest_event(&event);
            }
        }
        if self.get_idle_badge_paint_pending() {
            let cancels_idle_badge: bool = match &event {
                WindowEvent::Resized(_, next_width, next_height, next_scale) => {
                    let current_window: WindowState = self.get_window_state();
                    let safe_scale: f32 = next_scale.max(0.5);
                    (current_window.get_logical_width() - ((*next_width).max(1) as f32)).abs()
                        > 1e-3
                        || (current_window.get_logical_height() - ((*next_height).max(1) as f32))
                            .abs()
                            > 1e-3
                        || (current_window.get_scale_factor() - safe_scale).abs() > 0.001
                }
                WindowEvent::SafeAreaChanged(_, raw_insets) => {
                    let sanitized_insets: SafeAreaInsets = Self::sanitize_safe_area(*raw_insets);
                    sanitized_insets != self.get_window_state().get_safe_area()
                        || sanitized_insets != self.get_context().safe_area()
                }
                WindowEvent::ThemeChanged(_, next_mode) => {
                    let next_dark: bool = *next_mode == ThemeMode::Dark;
                    *next_mode != self.get_window_state().get_system_theme()
                        || *next_mode != self.get_context().theme_mode()
                        || next_dark != self.get_context().system_prefers_dark()
                }
                WindowEvent::PointerDown(..)
                | WindowEvent::PointerUp(..)
                | WindowEvent::Scroll(..)
                | WindowEvent::KeyDown(..)
                | WindowEvent::KeyUp(..)
                | WindowEvent::TextInput(..)
                | WindowEvent::Ime(..)
                | WindowEvent::RedrawRequested(_)
                | WindowEvent::DeepLink(_)
                | WindowEvent::FileDrop(..)
                | WindowEvent::Gamepad(..)
                | WindowEvent::PointerLockChanged(..) => true,
                WindowEvent::System(sys_ev) => match sys_ev {
                    SystemEvent::DeviceMotion(_)
                    | SystemEvent::FocusChanged(_)
                    | SystemEvent::NetworkStatusChanged(_)
                    | SystemEvent::LowPowerModeChanged(_)
                    | SystemEvent::ClipboardChanged
                    | SystemEvent::MemoryWarning(_)
                    | SystemEvent::A11yPreferencesChanged(_) => false,
                    SystemEvent::A11yActionRequested(..) | SystemEvent::FileDrop(_) => true,
                    SystemEvent::SafeAreaChanged(raw_insets) => {
                        let sanitized_insets: SafeAreaInsets =
                            Self::sanitize_safe_area(*raw_insets);
                        sanitized_insets != self.get_window_state().get_safe_area()
                            || sanitized_insets != self.get_context().safe_area()
                    }
                    SystemEvent::ThemeChanged(next_mode) => {
                        let next_dark: bool = *next_mode == ThemeMode::Dark;
                        *next_mode != self.get_window_state().get_system_theme()
                            || *next_mode != self.get_context().theme_mode()
                            || next_dark != self.get_context().system_prefers_dark()
                    }
                    SystemEvent::KeyboardVisibilityChanged { visible, height } => {
                        let safe_height: f32 = if *visible && height.is_finite() && *height > 0.0 {
                            *height
                        } else {
                            0.0
                        };
                        let effective_visible: bool = *visible && safe_height > 0.0;
                        effective_visible != self.get_context().keyboard_visible()
                            || (safe_height - self.get_context().keyboard_height()).abs() > 0.25
                    }
                    SystemEvent::LocaleChanged(next_locale) => {
                        next_locale.as_str() != self.get_context().locale().as_str()
                    }
                    _ => true,
                },
                WindowEvent::Focused(..)
                | WindowEvent::CloseRequested(_)
                | WindowEvent::PointerMove(..)
                | WindowEvent::PointerLeave(_)
                | WindowEvent::PointerCancel(..)
                | WindowEvent::Lifecycle(_) => false,
            };
            if cancels_idle_badge {
                self.set_idle_badge_paint_pending(false);
            }
        }
        match event {
            WindowEvent::Resized(wid, width, height, scale) => {
                let previous_window: WindowState = self.get_window_state();
                let safe_scale: f32 = if scale.is_finite() && scale > 0.0 {
                    scale.clamp(0.5, 16.0)
                } else {
                    1.0
                };
                let exact_plat: Option<(u32, u32)> = {
                    let Self { platform, .. } = self;
                    platform
                        .window_state(wid)
                        .and_then(|node_style: WindowState| {
                            let pw: u32 = node_style.get_physical_width();
                            let ph: u32 = node_style.get_physical_height();
                            let rw: u32 = ((pw as f32) / safe_scale).round().max(1.0) as u32;
                            let rh: u32 = ((ph as f32) / safe_scale).round().max(1.0) as u32;
                            if (node_style.get_scale_factor() - safe_scale).abs() < 0.001
                                && rw == width.max(1)
                                && rh == height.max(1)
                            {
                                Some((pw, ph))
                            } else {
                                None
                            }
                        })
                };
                let mut dispatched_resize: bool = false;
                if let Some((pw, ph)) = exact_plat {
                    self.set_exact_physical_viewport(pw, ph, safe_scale);
                    dispatched_resize = true;
                } else {
                    let next_logical_width: f32 = width.max(1) as f32;
                    let next_logical_height: f32 = height.max(1) as f32;
                    let next_physical_width: u32 =
                        (next_logical_width * safe_scale).round().max(1.0) as u32;
                    let next_physical_height: u32 =
                        (next_logical_height * safe_scale).round().max(1.0) as u32;
                    let dimensions_changed: bool = previous_window.get_physical_width()
                        != next_physical_width
                        || previous_window.get_physical_height() != next_physical_height
                        || previous_window.get_scale_factor().to_bits() != safe_scale.to_bits()
                        || (previous_window.get_logical_width() - next_logical_width).abs() > 1e-3
                        || (previous_window.get_logical_height() - next_logical_height).abs()
                            > 1e-3;
                    if dimensions_changed {
                        let prev_scale: f32 = previous_window.get_scale_factor();
                        let dpi_changed: bool = (prev_scale - safe_scale).abs() > 0.001;
                        self.get_mut_window_state()
                            .set_logical_width(next_logical_width);
                        self.get_mut_window_state()
                            .set_logical_height(next_logical_height);
                        self.get_mut_window_state().set_scale_factor(safe_scale);
                        self.get_mut_window_state()
                            .set_physical_width(next_physical_width);
                        self.get_mut_window_state()
                            .set_physical_height(next_physical_height);
                        let breakpoint_tier: Breakpoint = self.get_window_state().breakpoint();
                        let next_size: Size = self.get_window_state().logical_size();
                        let next_orientation: ScreenOrientation =
                            ScreenOrientation::from_size(next_logical_width, next_logical_height);
                        core_batch_updates(|| {
                            let _: bool = self.get_context().set_breakpoint(breakpoint_tier);
                            let _: bool = self.get_context().set_viewport_size(next_size);
                            let _: bool = self.get_context().set_orientation(next_orientation);
                        });
                        self.flush_reactive_and_scene_updates();
                        let scene: SceneHandle = self.get_scene().clone();
                        scene.with_write(
                            |tree: &mut SceneTree| {
                                let root: NodeId = tree.get_root();
                                let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
                            },
                            (),
                        );
                        self.set_pending_full_damage(if dpi_changed {
                            FullRedrawReason::DpiChange
                        } else {
                            FullRedrawReason::Resize
                        });
                        notify_frame_needed();
                    }
                }
                let updated_window: WindowState = self.get_window_state();
                let viewport_changed: bool = previous_window.get_physical_width()
                    != updated_window.get_physical_width()
                    || previous_window.get_physical_height()
                        != updated_window.get_physical_height()
                    || previous_window.get_scale_factor().to_bits()
                        != updated_window.get_scale_factor().to_bits()
                    || (previous_window.get_logical_width() - updated_window.get_logical_width())
                        .abs()
                        > 1e-3
                    || (previous_window.get_logical_height() - updated_window.get_logical_height())
                        .abs()
                        > 1e-3;
                if viewport_changed {
                    let plat_safe: Option<SafeAreaInsets> = {
                        let Self { platform, .. } = self;
                        platform
                            .window_state(wid)
                            .map(|active_style: WindowState| active_style.get_safe_area())
                    };
                    if let Some(insets) = plat_safe {
                        let sanitized: SafeAreaInsets = Self::sanitize_safe_area(insets);
                        if sanitized != self.get_window_state().get_safe_area() {
                            self.dispatch_system_event(SystemEvent::SafeAreaChanged(sanitized));
                        }
                    }
                    if !dispatched_resize {
                        let ws: WindowState = self.get_window_state();
                        self.dispatch_system_event(SystemEvent::Resize {
                            width: ws.get_logical_width(),
                            height: ws.get_logical_height(),
                            scale_factor: ws.get_scale_factor(),
                        });
                    }
                    self.clear_hover_chain();
                }
                let differs_from_rendered: bool = self.get_last_rendered_scale() > 0.0
                    && (self.get_last_rendered_scale().to_bits()
                        != updated_window.get_scale_factor().to_bits()
                        || (self.get_last_rendered_viewport().get_width()
                            - updated_window.get_logical_width())
                        .abs()
                            > 1e-3
                        || (self.get_last_rendered_viewport().get_height()
                            - updated_window.get_logical_height())
                        .abs()
                            > 1e-3
                        || self.get_renderer().get_surface_width()
                            != updated_window.get_physical_width()
                        || self.get_renderer().get_surface_height()
                            != updated_window.get_physical_height());
                if viewport_changed || differs_from_rendered {
                    let dpi_changed_final: bool =
                        (previous_window.get_scale_factor() - safe_scale).abs() > 0.001;
                    if dpi_changed_final {
                        GuestSdkHost::clear_text_measure_cache();
                        let mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
                            let Self { guest_hot_swap, .. } = self;
                            guest_hot_swap.clone()
                        };
                        if let Some(mgr_rc) = mgr_opt
                            && let Ok(mut mgr) = mgr_rc.try_borrow_mut()
                        {
                            mgr.set_bridge_scale_factor(safe_scale);
                        }
                    }
                    let scene: SceneHandle = self.get_scene().clone();
                    scene.with_write(
                        |tree: &mut SceneTree| {
                            let root: NodeId = tree.get_root();
                            let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
                        },
                        (),
                    );
                    self.set_pending_full_damage(if dpi_changed_final {
                        FullRedrawReason::DpiChange
                    } else {
                        FullRedrawReason::Resize
                    });
                    notify_frame_needed();
                }
            }
            WindowEvent::SafeAreaChanged(_, insets) => {
                let sanitized_insets: SafeAreaInsets = Self::sanitize_safe_area(insets);
                let current_insets: SafeAreaInsets = self.get_window_state().get_safe_area();
                let signal_insets: SafeAreaInsets = self.get_context().safe_area();
                if sanitized_insets != current_insets || sanitized_insets != signal_insets {
                    self.dispatch_system_event(SystemEvent::SafeAreaChanged(sanitized_insets));
                    self.flush_reactive_and_scene_updates();
                    self.set_pending_full_damage(FullRedrawReason::Resize);
                    notify_frame_needed();
                }
            }
            WindowEvent::ThemeChanged(_, mode) => {
                self.dispatch_system_event(SystemEvent::ThemeChanged(mode));
            }
            WindowEvent::Focused(_, focused) => {
                self.dispatch_system_event(SystemEvent::FocusChanged(focused));
                if !self.is_guest_hot_swap_active() {
                    self.sync_ime_focus();
                }
            }
            WindowEvent::CloseRequested(_) => {
                self.dispatch_system_event(SystemEvent::Terminate);
                self.set_running(false);
            }
            WindowEvent::PointerMove(_, ptr) => {
                let ptr_pos: Point = ptr.get_position();
                if !ptr_pos.get_x().is_finite() || !ptr_pos.get_y().is_finite() {
                    self.handle_pointer_leave_event();
                    return;
                }
                let rev_before: u64 = if self.get_idle_badge_paint_pending() {
                    self.get_scene().with_read(SceneTree::get_revision, 0)
                } else {
                    0
                };
                self.handle_pointer_move_event(ptr);
                if self.get_idle_badge_paint_pending() {
                    let rev_after: u64 = self.get_scene().with_read(SceneTree::get_revision, 0);
                    if rev_after != rev_before || !self.get_active_pointers().is_empty() {
                        self.set_idle_badge_paint_pending(false);
                    }
                }
            }
            WindowEvent::PointerDown(_, ptr) => {
                let ptr_pos: Point = ptr.get_position();
                if !ptr_pos.get_x().is_finite() || !ptr_pos.get_y().is_finite() {
                    return;
                }
                self.handle_pointer_down_event(ptr);
            }
            WindowEvent::PointerUp(_, ptr) => {
                let ptr_pos: Point = ptr.get_position();
                if !ptr_pos.get_x().is_finite() || !ptr_pos.get_y().is_finite() {
                    return;
                }
                self.handle_pointer_up_event(ptr);
            }
            WindowEvent::PointerLeave(_) => {
                let rev_before: u64 = if self.get_idle_badge_paint_pending() {
                    self.get_scene().with_read(SceneTree::get_revision, 0)
                } else {
                    0
                };
                self.handle_pointer_leave_event();
                if self.get_idle_badge_paint_pending() {
                    let rev_after: u64 = self.get_scene().with_read(SceneTree::get_revision, 0);
                    if rev_after != rev_before {
                        self.set_idle_badge_paint_pending(false);
                    }
                }
            }
            WindowEvent::Scroll(_, delta) => {
                if !delta.get_x().is_finite() || !delta.get_y().is_finite() {
                    return;
                }
                self.handle_scroll(delta);
                self.sync_ime_focus();
            }
            WindowEvent::KeyDown(_, key) => {
                self.handle_key_down(key);
            }
            WindowEvent::TextInput(_, text) => {
                self.handle_text_input(text);
            }
            WindowEvent::Ime(_, ImeEvent::Preedit(text, cursor)) => {
                self.handle_ime_preedit(text, cursor);
            }
            WindowEvent::Ime(_, ImeEvent::Commit(text)) => {
                self.handle_text_input(text);
            }
            WindowEvent::Ime(_, ImeEvent::Disabled) => {
                self.handle_ime_preedit(String::new(), None);
                self.set_last_ime_active(false);
                self.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
                    visible: false,
                    height: 0.0,
                });
            }
            WindowEvent::Lifecycle(lc) => match lc {
                LifecycleEvent::Resumed => {
                    self.dispatch_system_event(SystemEvent::Foreground);
                }
                LifecycleEvent::Paused => {
                    self.dispatch_system_event(SystemEvent::Background);
                }
                LifecycleEvent::LowMemory => {
                    self.dispatch_system_event(SystemEvent::MemoryWarning(
                        MemoryPressure::Critical,
                    ));
                }
                LifecycleEvent::Terminated => {
                    self.dispatch_system_event(SystemEvent::Terminate);
                    self.set_running(false);
                }
            },
            WindowEvent::RedrawRequested(_) => {
                self.set_pending_full_damage(FullRedrawReason::Forced);
            }
            WindowEvent::DeepLink(link) => {
                let uri: String = link.get_raw_url().clone();
                let _: bool = self.get_context().set_deep_link(Some(link));
                self.dispatch_system_event(SystemEvent::DeepLink(uri));
            }
            WindowEvent::System(sys_event) => {
                self.dispatch_system_event(sys_event);
            }
            WindowEvent::PointerCancel(_, pointer_id) => {
                if pointer_id == 0 {
                    self.cancel_all_active_pointers();
                } else {
                    self.handle_pointer_cancel_single(pointer_id);
                }
            }
            WindowEvent::FileDrop(_, drop_evt) => {
                self.dispatch_system_event(SystemEvent::FileDrop(drop_evt));
            }
            WindowEvent::KeyUp(_, _)
            | WindowEvent::Ime(_, _)
            | WindowEvent::Gamepad(..)
            | WindowEvent::PointerLockChanged(..) => {}
        }
        if !self.get_background_frozen() {
            self.flush_reactive_and_scene_updates();
        }
    }

    /// Flushes pending runtime effects and any re-entrant deferred scene writes atomically.
    fn flush_reactive_and_scene_updates(&self) {
        let scene: &SceneHandle = self.get_scene();
        if !core_has_pending_updates()
            && !scene.has_deferred_writes()
            && !scene.has_pending_interaction_events()
        {
            return;
        }
        for _ in 0..MAX_FLUSH_ITERATIONS {
            core_flush_updates();
            let drained: usize = scene.flush_deferred_writes();
            let pending_events: Vec<(EventHandler, Event)> =
                scene.take_pending_interaction_events();
            let had_events: bool = !pending_events.is_empty();
            if had_events {
                self.invoke_callbacks(pending_events);
            }
            if drained == 0
                && !had_events
                && !core_has_pending_updates()
                && !scene.has_deferred_writes()
                && !scene.has_pending_interaction_events()
            {
                break;
            }
        }
    }

    /// Dispatches a frame's polled `WindowEvent` stream while coalescing consecutive continuous `Scroll`, `PointerMove`, and `Resized` events without losing discrete input edges.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Vec<WindowEvent>` - Events polled during the current frame tick.
    pub fn dispatch_coalesced_window_events(&mut self, events: Vec<WindowEvent>) {
        self.dispatch_coalesced_events(events);
    }

    /// Dispatches a frame's polled `WindowEvent` stream while coalescing consecutive continuous `Scroll`, `PointerMove`, and `Resized` events without losing discrete input edges.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Vec<WindowEvent>` - Events polled during the current frame tick.
    fn dispatch_coalesced_events(&mut self, events: Vec<WindowEvent>) {
        if events.len() <= 1 {
            for ui_event in events.into_iter() {
                self.dispatch_window_event(ui_event);
            }
            return;
        }
        let mut pending: Option<WindowEvent> = None;
        for dispatched_event in events.into_iter() {
            match (pending.take(), dispatched_event) {
                (Some(WindowEvent::Scroll(w1, d1)), WindowEvent::Scroll(w2, d2))
                    if w1 == w2
                        && d1.get_x() * d2.get_x() >= 0.0
                        && d1.get_y() * d2.get_y() >= 0.0 =>
                {
                    pending = Some(WindowEvent::Scroll(
                        w1,
                        Point::new(d1.get_x() + d2.get_x(), d1.get_y() + d2.get_y()),
                    ));
                }
                (Some(WindowEvent::PointerMove(w1, p1)), WindowEvent::PointerMove(w2, p2))
                    if w1 == w2
                        && p1.get_pointer_id() == p2.get_pointer_id()
                        && p1.get_device() == p2.get_device()
                        && p1.get_button() == p2.get_button()
                        && p1.get_modifiers() == p2.get_modifiers()
                        && (p1.get_pressure() > 0.0) == (p2.get_pressure() > 0.0) =>
                {
                    pending = Some(WindowEvent::PointerMove(w2, p2));
                }
                (
                    Some(WindowEvent::Resized(w1, _, _, _)),
                    WindowEvent::Resized(w2, width, height, scale),
                ) if w1 == w2 => {
                    pending = Some(WindowEvent::Resized(w2, width, height, scale));
                }
                (Some(WindowEvent::PointerLeave(w1)), WindowEvent::PointerLeave(w2))
                    if w1 == w2 =>
                {
                    pending = Some(WindowEvent::PointerLeave(w2));
                }
                (Some(prev), next) => {
                    self.dispatch_window_event(prev);
                    pending = Some(next);
                }
                (None, next) => {
                    pending = Some(next);
                }
            }
        }
        if let Some(last) = pending {
            self.dispatch_window_event(last);
        }
    }

    /// Executes zero-aliasing two-phase OS event polling/waiting so modal native resize loops (`sendEvent:` / `DispatchMessageW`) can re-enter `App` synchronously.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `NativeEventWait` - Non-blocking poll or blocking kernel wait policy.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered pending window events.
    fn poll_or_wait_events(&mut self, wait: NativeEventWait) -> Vec<WindowEvent> {
        let batch: NativeEventBatch = {
            let Self { platform, .. } = self;
            platform.dequeue_native_events(wait)
        };
        let NativeEventBatch {
            events,
            modal_tokens,
            needs_post_sync,
        } = batch;
        if !modal_tokens.is_empty() {
            let app_addr: usize = RawAddr::from_mut(self).as_usize();
            let _guard: LiveResizeTrampolineGuard =
                install_live_resize_trampoline(Self::dispatch_live_resize_trampoline, app_addr);
            dispatch_native_modal_tokens(modal_tokens);
        }
        let mut out_events: Vec<WindowEvent> = if needs_post_sync {
            let Self { platform, .. } = self;
            platform.finish_native_events(events)
        } else {
            events
        };
        let clicked_routes: Vec<String> = drain_pending_notification_click_routes();
        if !clicked_routes.is_empty() {
            for route in clicked_routes.into_iter() {
                if let Ok(parsed) = DeepLinkEvent::parse(route.as_str()) {
                    out_events.push(WindowEvent::DeepLink(parsed));
                } else {
                    out_events.push(WindowEvent::System(SystemEvent::DeepLink(route)));
                }
            }
        }
        out_events
    }

    /// Thread-local trampoline routing synchronous OS window delegate live-resize actions back into `App` without `&mut PlatformBackend` aliasing.
    ///
    /// # Arguments
    ///
    /// - `usize` - Raw `*mut App` address owned exclusively by the active `poll_or_wait_events` call.
    /// - `NativeLiveResizeAction` - Live-resize begin, geometry update, or end action.
    pub(crate) fn dispatch_live_resize_trampoline(app_addr: usize, action: NativeLiveResizeAction) {
        if app_addr == 0 {
            return;
        }
        let app: &mut Self = unsafe { RawAddr::new(app_addr).as_mut::<Self>() };
        match action {
            NativeLiveResizeAction::Begin { native_window } => {
                let wid: WindowId = {
                    let Self { platform, .. } = app;
                    platform
                        .window_id_for_native_handle(native_window)
                        .unwrap_or_else(|| app.get_window_state().get_id())
                };
                if !app.get_live_resize_active() {
                    app.set_live_resize_active(true);
                    let Self { platform, .. } = app;
                    platform.set_live_resize_active(wid, true);
                }
            }
            NativeLiveResizeAction::Resize {
                native_window,
                logical_width,
                logical_height,
                physical_width,
                physical_height,
                scale_factor,
            } => {
                let wid: WindowId = {
                    let Self { platform, .. } = app;
                    platform
                        .window_id_for_native_handle(native_window)
                        .unwrap_or_else(|| app.get_window_state().get_id())
                };
                if !app.get_live_resize_active() {
                    let Self { platform, .. } = app;
                    platform.set_live_resize_active(wid, true);
                }
                let _: Result<bool, PlatformError> = app.handle_live_resize_now(
                    wid,
                    logical_width,
                    logical_height,
                    physical_width,
                    physical_height,
                    scale_factor,
                );
            }
            NativeLiveResizeAction::End { native_window } => {
                let wid: WindowId = {
                    let Self { platform, .. } = app;
                    platform
                        .window_id_for_native_handle(native_window)
                        .unwrap_or_else(|| app.get_window_state().get_id())
                };
                app.set_live_resize_active(false);
                {
                    let Self { platform, .. } = app;
                    platform.set_live_resize_active(wid, false);
                }
                app.set_pending_full_damage(FullRedrawReason::Resize);
                notify_frame_needed();
            }
        }
    }

    /// Synchronously applies updated logical/physical window dimensions, flushes reactive layout effects, and renders + presents immediately during live resize.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `WindowId` - Resizing window identifier.
    /// - `u32` - Updated logical width in points.
    /// - `u32` - Updated logical height in points.
    /// - `u32` - Updated physical surface width in pixels.
    /// - `u32` - Updated physical surface height in pixels.
    /// - `f32` - Updated display backing scale factor.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when the resized frame rendered synchronously; `Ok(false)` when frozen or stopped.
    pub fn handle_live_resize_now(
        &mut self,
        wid: WindowId,
        logical_width: u32,
        logical_height: u32,
        physical_width: u32,
        physical_height: u32,
        scale_factor: f32,
    ) -> Result<bool, PlatformError> {
        if self.get_background_frozen() || !self.get_running() {
            return Ok(false);
        }
        let safe_lw: u32 = logical_width.max(1);
        let safe_lh: u32 = logical_height.max(1);
        let safe_pw: u32 = physical_width.max(1);
        let safe_ph: u32 = physical_height.max(1);
        let safe_scale: f32 = clamp_viewport_scale(scale_factor);
        {
            let Self { platform, .. } = self;
            platform.sync_live_resize_surface(wid, safe_lw, safe_lh, safe_pw, safe_ph, safe_scale);
        }
        self.set_exact_physical_viewport(safe_pw, safe_ph, safe_scale);
        self.flush_reactive_and_scene_updates();
        let scene: SceneHandle = self.get_scene().clone();
        scene.with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.get_root();
                let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                tree.mark_dirty(root, layout_bits | DIRTY_PAINT);
            },
            (),
        );
        self.set_pending_full_damage(FullRedrawReason::Resize);
        self.set_idle_badge_paint_pending(false);
        let measure_work: bool = self.get_telemetry_enabled() || !self.get_game_hosts().is_empty();
        let phase_mark: PhaseMark = Self::phase_start(measure_work);
        let _: FrameStats = self.step_frame_after_events(true, phase_mark)?;
        Ok(true)
    }

    /// Executes one complete frame tick: poll events, flush commands, layout, paint, render, and present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Performance and pixel telemetry for this frame.
    pub fn step_frame(&mut self) -> Result<FrameStats, PlatformError> {
        update_runtime_context(
            None,
            None,
            None,
            None,
            Some(self.get_renderer().get_frame_index()),
            Some(self.is_idle()),
        );
        let measure_work: bool = self.get_telemetry_enabled() || !self.get_game_hosts().is_empty();
        let phase_mark: PhaseMark = Self::phase_start(measure_work);
        if !self.get_command_queue().is_empty() {
            self.flush_window_commands()?;
        }
        self.poll_accessibility_bridge_inputs();
        let events: Vec<WindowEvent> = self.poll_or_wait_events(NativeEventWait::Poll);
        let had_input_events: bool = !events.is_empty();
        if had_input_events {
            self.get_mut_route_prewarmer().preempt();
            self.dispatch_coalesced_events(events);
        }
        self.step_frame_after_events(had_input_events, phase_mark)
    }

    /// Executes the post-event frame pipeline (reactive flush, animations, layout, paint, render, and present) without polling OS events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `bool` - Whether input or live-resize events occurred on this tick.
    /// - `PhaseMark` - Frame telemetry timer started at the beginning of the tick.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Rendered frame telemetry.
    fn step_frame_after_events(
        &mut self,
        had_input_events: bool,
        mut phase_mark: PhaseMark,
    ) -> Result<FrameStats, PlatformError> {
        let telemetry_on: bool = self.get_telemetry_enabled();
        let input_us: u64 = Self::phase_lap_us(&mut phase_mark);
        if !self.get_running() || self.get_background_frozen() {
            return Ok(self.record_background_frozen_frame(input_us));
        }
        self.poll_hot_updates_if_connected();
        if let Some(guest_stats) =
            self.try_step_guest_frame(had_input_events, input_us, &mut phase_mark)?
        {
            self.sync_immersive_fullscreen();
            self.flush_window_commands()?;
            return Ok(guest_stats);
        }
        self.flush_reactive_and_scene_updates();
        self.sync_hovered_mouse_cursor();
        self.sync_immersive_fullscreen();
        self.flush_window_commands()?;
        self.prune_dead_or_hidden_gesture_targets();
        let resume_zero_dt: bool = self.get_resume_zero_dt_pending();
        if resume_zero_dt {
            self.set_resume_zero_dt_pending(false);
        }
        let raw_dt: f32 = self.get_frame_clock().get_delta_secs();
        let native_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        let raw_wall_dt: f32 = if resume_zero_dt {
            0.0
        } else if raw_dt > RUNNER_MIN_FRAME_DT_SECS {
            raw_dt.clamp(RUNNER_MIN_FRAME_DT_SECS, 0.05)
        } else {
            1.0 / native_hz
        };
        let present_mode: PresentMode = {
            let Self { platform, .. } = self;
            platform.present_mode()
        };
        let anim_dt: f32 = if resume_zero_dt
            || self.platform_kind() == PlatformKind::Headless
            || present_mode != PresentMode::VSync
        {
            raw_wall_dt
        } else {
            let nominal_dt: f32 = 1.0 / native_hz;
            if (raw_wall_dt - nominal_dt).abs() <= nominal_dt * RUNNER_VSYNC_DT_SNAP_RATIO {
                nominal_dt
            } else if (raw_wall_dt - nominal_dt * 2.0).abs()
                <= nominal_dt * RUNNER_VSYNC_DT_SNAP_RATIO
            {
                nominal_dt * 2.0
            } else {
                raw_wall_dt
            }
        };
        let target_hz: f32 = self.target_hz();
        let dt_ns: u64 = ((raw_wall_dt.max(0.0) as f64) * 1_000_000_000.0).round() as u64;
        self.set_monotonic_clock_ns(self.get_monotonic_clock_ns().saturating_add(dt_ns.max(1)));
        let next_cb_secs: f32 = self.get_callback_accum_secs() + raw_wall_dt;
        let next_cb_ticks: u32 = self.get_callback_accum_ticks().saturating_add(1);
        if next_cb_secs >= 0.25 {
            let cb_hz: f32 = ((next_cb_ticks as f32) / next_cb_secs).max(0.1);
            self.set_last_callback_rate_hz((cb_hz * 2.0).round() * 0.5);
            self.set_has_callback_rate_sample(true);
            self.set_callback_accum_secs(0.0);
            self.set_callback_accum_ticks(0);
        } else {
            self.set_callback_accum_secs(next_cb_secs);
            self.set_callback_accum_ticks(next_cb_ticks);
        }
        let cb_rate_now: f32 = self.get_last_callback_rate_hz();
        let has_cb_now: bool = self.get_has_callback_rate_sample();
        let next_caret_phase: f32 = (self.get_caret_blink_secs() + anim_dt) % 1.06;
        let next_caret_vis: bool = next_caret_phase < 0.56;
        let vel_before: Point = self.get_scroll_velocity();
        let smooth_before: Point = self.get_smooth_scroll_pending();
        let vel_moving_before: bool = vel_before.get_x().hypot(vel_before.get_y()) > 1.5;
        let smooth_moving_before: bool = smooth_before.get_x().hypot(smooth_before.get_y()) > 0.05;
        let scroll_motion_before: bool = vel_moving_before || smooth_moving_before;
        let clamp_first_anim_frame: bool =
            self.platform_kind() != PlatformKind::Headless && !self.get_was_animating();
        let pre_tick_native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        let FramePreTick {
            has_focused_input,
            has_ime_node,
            ime_node_id,
            ime_rect,
            step_dt,
            mut anim_ticked,
            pending_game_transitions,
        } = {
            let Self {
                scene,
                game_hosts,
                frame_arena,
                ..
            } = self;
            frame_arena.visible_portals.clear();
            frame_arena.game_damage_rects.clear();
            frame_arena.active_host_indices.clear();
            scene.with_write(
                |tree: &mut SceneTree| {
                    let mut focused_input: bool = false;
                    let mut ime_found: bool = false;
                    let mut ime_target_id: NodeId = NodeId::default();
                    let mut ime_bounds: Rect = Rect::default();
                    if let Some(fid) = tree.get_focus().focused_node()
                        && let Some(node) = tree.get_node(fid)
                        && let NodeKind::Input(input_element) = node.get_kind()
                    {
                        focused_input = true;
                        let is_enabled: bool = !input_element.get_disabled();
                        if is_enabled && tree.is_node_visible(fid) {
                            ime_bounds = with_native_text_metrics(
                                pre_tick_native_metrics.0,
                                pre_tick_native_metrics.1,
                                || tree.input_caret_screen_rect(fid),
                            )
                            .or_else(|| tree.node_screen_bounds(fid))
                            .unwrap_or_else(|| node.get_layout_box().get_bounds());
                            ime_target_id = fid;
                            ime_found = true;
                        }
                        if tree.get_caret_visible() != next_caret_vis {
                            tree.set_caret_visible(next_caret_vis);
                            tree.mark_dirty_paint_only(fid, DIRTY_PAINT);
                        }
                    }
                    let registered_portals: &[NodeId] = tree.portal_nodes();
                    if !registered_portals.is_empty() {
                        frame_arena
                            .visible_portals
                            .reserve(registered_portals.len());
                        for &nid in registered_portals {
                            if let Some(item_count) = tree.get_node(nid)
                                && tree.is_node_visible(nid)
                                && Self::portal_needs_backdrop_damage(tree, nid, item_count)
                            {
                                let bounds: Rect = tree
                                    .node_screen_bounds(nid)
                                    .unwrap_or_else(|| item_count.get_layout_box().get_bounds());
                                if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                                    let is_dirty: bool =
                                        item_count.get_dirty().get_bits() != DIRTY_NONE;
                                    let blur_radius: f32 = tree.backdrop_blur_radius(nid);
                                    frame_arena.visible_portals.push(PortalBackdropRegion::new(
                                        bounds,
                                        blur_radius,
                                        is_dirty,
                                    ));
                                }
                            }
                        }
                    }
                    if !game_hosts.is_empty() {
                        for (host_idx, host) in game_hosts.iter().enumerate() {
                            if host.collect_active_viewport_bounds(
                                tree,
                                &mut frame_arena.game_damage_rects,
                            ) {
                                frame_arena.active_host_indices.push(host_idx);
                            }
                        }
                    }
                    let has_transitions: bool = tree.has_active_transitions();
                    let has_game_or_trans: bool =
                        !frame_arena.active_host_indices.is_empty() || has_transitions;
                    let motion_before: bool = has_game_or_trans || scroll_motion_before;
                    let resolved_dt: f32 = if clamp_first_anim_frame && motion_before {
                        anim_dt.min(1.0 / native_hz)
                    } else {
                        anim_dt
                    };
                    let (ticked, deferred_trans): (bool, bool) =
                        if frame_arena.active_host_indices.is_empty() {
                            if has_transitions {
                                (tree.tick_transitions(resolved_dt), false)
                            } else {
                                (false, false)
                            }
                        } else {
                            (false, has_transitions)
                        };
                    FramePreTick {
                        has_focused_input: focused_input,
                        has_ime_node: ime_found,
                        ime_node_id: ime_target_id,
                        ime_rect: ime_bounds,
                        step_dt: resolved_dt,
                        anim_ticked: ticked,
                        pending_game_transitions: deferred_trans,
                    }
                },
                FramePreTick {
                    step_dt: anim_dt,
                    ..FramePreTick::default()
                },
            )
        };
        if has_focused_input {
            self.set_caret_blink_secs(next_caret_phase);
        } else if self.get_caret_blink_secs() > 0.0 {
            self.set_caret_blink_secs(0.0);
        }
        let ime_node: Option<NodeId> = if has_ime_node {
            Some(ime_node_id)
        } else {
            None
        };
        self.apply_ime_focus_state(ime_node, ime_rect, false);
        let active_host_len: usize = {
            let Self { frame_arena, .. } = self;
            frame_arena.active_host_indices.len()
        };
        let has_active_game: bool = active_host_len > 0;
        if has_active_game {
            for idx_pos in 0..active_host_len {
                let host_idx: usize = {
                    let Self { frame_arena, .. } = self;
                    frame_arena.active_host_indices[idx_pos]
                };
                if let Some(host) = self.get_game_hosts().get(host_idx) {
                    let _: u32 = host.step(step_dt);
                }
            }
            if pending_game_transitions {
                let Self { scene, .. } = self;
                anim_ticked =
                    scene.with_write(|tree: &mut SceneTree| tree.tick_transitions(step_dt), false);
            }
        }
        self.get_context()
            .advance_clock_ms(((step_dt.max(0.0)) * 1000.0).round() as u64);
        let _: usize = self.get_context().drain_due_timeouts();
        if self.get_context().exit_requested() && self.get_running() {
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::Close(wid));
            self.set_running(false);
        }
        if take_toggle_window_maximize_request() && self.get_running() {
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::ToggleMaximize(wid));
            self.flush_window_commands()?;
        }
        if anim_ticked {
            self.prune_dead_or_hidden_gesture_targets();
        } else if take_cancel_scroll_inertia_request() {
            self.clear_scroll_momentum();
        }
        self.tick_gesture_timers(step_dt);
        self.sample_touch_drag_velocity(step_dt);
        self.tick_smooth_scroll(step_dt);
        self.tick_scroll_inertia(step_dt);
        let viewport: Size = self.get_window_state().logical_size();
        let scale: f32 = self.get_window_state().get_scale_factor();
        let clear: Color = self.get_config().get_clear_color();
        let mut damage: DamageRegion = self.get_pending_damage();
        let mut full_reason: FullRedrawReason = self.get_pending_full_redraw_reason();
        let retry_same_gen: bool = self.get_surface_present().should_retry_same_generation();
        if retry_same_gen {
            damage = DamageRegion::full();
            if full_reason == FullRedrawReason::None {
                full_reason = FullRedrawReason::Forced;
            }
        }
        let ws_now: WindowState = self.get_window_state();
        let phys_w: u32 = if ws_now.get_physical_width() > 0 {
            ws_now.get_physical_width()
        } else {
            ((viewport.get_width() * scale).round() as u32).max(1)
        };
        let phys_h: u32 = if ws_now.get_physical_height() > 0 {
            ws_now.get_physical_height()
        } else {
            ((viewport.get_height() * scale).round() as u32).max(1)
        };
        let prev_rev: u64 = self.get_last_rendered_revision();
        if prev_rev == 0 {
            damage = DamageRegion::full();
            full_reason = FullRedrawReason::FirstFrame;
        } else if self.get_last_rendered_scale() > 0.0 {
            let prev_vp: Size = self.get_last_rendered_viewport();
            let scale_changed: bool = scale.to_bits() != self.get_last_rendered_scale().to_bits();
            let width_changed: bool = (viewport.get_width() - prev_vp.get_width()).abs() > 1e-3
                || phys_w != self.get_renderer().get_surface_width();
            let height_changed: bool = (viewport.get_height() - prev_vp.get_height()).abs() > 1e-3
                || phys_h != self.get_renderer().get_surface_height();
            if scale_changed {
                let theme: ThemeMode = self.get_window_state().get_system_theme();
                let cur_ctx: PrewarmContextKey = self.get_route_prewarmer().get_active_context();
                let mut next_ctx: PrewarmContextKey =
                    PrewarmContextKey::from_context(cur_ctx.get_resource_version(), theme, scale);
                next_ctx.set_locale_hash(cur_ctx.get_locale_hash());
                let _: usize = self.get_mut_route_prewarmer().invalidate_context(next_ctx);
                damage = DamageRegion::full();
                full_reason = FullRedrawReason::DpiChange;
            } else if width_changed || height_changed {
                damage = DamageRegion::full();
                full_reason = FullRedrawReason::Resize;
            }
        }
        let allow_partial_layout: bool = self.get_partial_layout_damage()
            && self
                .get_renderer()
                .get_config()
                .get_dirty_rect_optimization();
        let dirty_rect_opt_enabled: bool = self
            .get_renderer()
            .get_config()
            .get_dirty_rect_optimization();
        let clamp_after_resize: bool = matches!(
            full_reason,
            FullRedrawReason::Resize | FullRedrawReason::DpiChange
        );
        let last_frame_dmg: DamageRegion = self.get_last_frame_damage();
        self.flush_reactive_and_scene_updates();
        let _: bool = take_frame_needed();
        let mut webview_sync_rect: Option<(Rect, f32)> = None;
        let mut webview_sync_close: bool = false;
        let mut programmatic_scroll_moved: bool = false;
        let mut needs_ime_sync: bool = has_focused_input || self.get_last_ime_active() || {
            let Self { last_ime_node, .. } = self;
            last_ime_node.is_some()
        };
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let use_native_text_metrics: bool = true;
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let use_native_text_metrics: bool = self.uses_native_text_metrics();
        let native_metrics_changed: bool =
            prev_rev > 0 && use_native_text_metrics != self.get_last_native_text_metrics();
        if native_metrics_changed {
            damage = DamageRegion::full();
            full_reason = FullRedrawReason::Forced;
            self.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_mask: u16 = layout_bits | DIRTY_PAINT;
                    let alive_ids: Vec<NodeId> = tree
                        .get_nodes()
                        .iter()
                        .enumerate()
                        .filter_map(|(idx, node): (usize, &SceneNode)| {
                            node.get_alive()
                                .then_some(NodeId::new(idx as u32, node.get_generation()))
                        })
                        .collect();
                    for nid in alive_ids {
                        tree.mark_dirty(nid, dirty_mask);
                    }
                },
                (),
            );
        }
        let (
            mut scene_rev,
            has_transitions_after,
            tree_composite_only,
            had_clipped_scroll_update,
            mut layout_stats,
            layout_us,
            reactive_us,
            early_skip_layout,
        ): (u64, bool, bool, bool, LayoutStats, u64, u64, bool) = {
            let Self {
                scene,
                layout_engine,
                game_hosts,
                frame_arena,
                ..
            } = self;
            frame_arena.stashed_scroll_nodes.clear();
            frame_arena.callbacks.clear();
            let suppress_clamp_events: bool = frame_arena.suppress_clamp_scroll_events;
            frame_arena.suppress_clamp_scroll_events = false;
            scene.with_write(
                |tree: &mut SceneTree| {
                    frame_arena.scroll_anchors.clear();
                    if !clamp_after_resize
                        && (tree.get_layout_damage_pending() || tree.root_has_layout_dirty())
                    {
                        capture_scroll_anchors(tree, &mut frame_arena.scroll_anchors);
                    }
                    let mut had_external_damage: bool = damage.bounds_rect().is_some()
                        || !tree.get_extra_logical_damage().is_empty();
                    let mut all_dirty_in_clipped_scroll: bool = false;
                    let mut any_clipped_scroll_dirty: bool = false;
                    if allow_partial_layout && !tree.get_full_damage_pending() {
                        let dirty_len: usize = tree.get_dirty_paint_nodes().len();
                        let self_layout_mask: u16 = DIRTY_LAYOUT | DIRTY_CHILDREN;
                        for idx in 0..dirty_len {
                            let nid: NodeId = tree.get_dirty_paint_nodes()[idx];
                            if let Some(node) = tree.get_node_mut(nid) {
                                let bits: u16 = node.get_dirty().get_bits();
                                let clipped_scroll: bool =
                                    node.style_ref().layout_ref().get_overflow()
                                        == Overflow::Scroll;
                                if !clipped_scroll && (bits & DIRTY_SCROLL) != 0 {
                                    node.get_mut_dirty().remove(DIRTY_SCROLL);
                                } else if clipped_scroll
                                    && (bits & DIRTY_SCROLL) != 0
                                    && (bits & self_layout_mask) == 0
                                {
                                    any_clipped_scroll_dirty = true;
                                    if (bits & DIRTY_SUBTREE_LAYOUT) != 0 {
                                        let old_b: Rect = node.get_layout_box().get_bounds();
                                        frame_arena.stashed_scroll_nodes.push((nid, old_b));
                                    }
                                }
                            }
                        }
                        let has_intersecting_visible_portal: bool =
                            tree.portal_nodes().iter().copied().any(|pid: NodeId| {
                                if !tree.is_node_visible(pid)
                                    || tree.node_effective_opacity(pid) <= 0.001
                                {
                                    return false;
                                }
                                let Some(portal_bounds) = tree.node_screen_bounds(pid) else {
                                    return false;
                                };
                                if portal_bounds.get_width() <= 0.0
                                    || portal_bounds.get_height() <= 0.0
                                {
                                    return false;
                                }
                                frame_arena.stashed_scroll_nodes.iter().any(
                                    |&(scroll_id, scroll_bounds): &(NodeId, Rect)| {
                                        !Self::has_ancestor(tree, Some(scroll_id), pid)
                                            && portal_bounds.intersect(scroll_bounds).is_some()
                                    },
                                )
                            });
                        if !frame_arena.stashed_scroll_nodes.is_empty()
                            && !has_intersecting_visible_portal
                        {
                            all_dirty_in_clipped_scroll = true;
                            for idx in 0..dirty_len {
                                let nid: NodeId = tree.get_dirty_paint_nodes()[idx];
                                if let Some(dnode) = tree.get_node(nid)
                                    && dnode.style_ref().layout_ref().get_position()
                                        == Position::Fixed
                                {
                                    all_dirty_in_clipped_scroll = false;
                                    break;
                                }
                                let mut cur: Option<NodeId> = Some(nid);
                                let mut inside: bool = false;
                                while let Some(cid) = cur {
                                    if frame_arena
                                        .stashed_scroll_nodes
                                        .iter()
                                        .any(|(sid, _): &(NodeId, Rect)| *sid == cid)
                                    {
                                        inside = true;
                                        break;
                                    }
                                    cur = tree.get_node(cid).and_then(SceneNode::parent_id);
                                }
                                if !inside {
                                    all_dirty_in_clipped_scroll = false;
                                    break;
                                }
                            }
                        }
                        for &(nid, _) in frame_arena.stashed_scroll_nodes.iter() {
                            if let Some(node) = tree.get_node_mut(nid) {
                                node.get_mut_dirty().remove(DIRTY_SUBTREE_LAYOUT);
                            }
                            if let Some(meta) = tree.get_mut_meta().get_mut(nid.as_usize()) {
                                let next_dirty: u16 = meta.get_dirty() & !DIRTY_SUBTREE_LAYOUT;
                                let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                            }
                        }
                    }
                    let clipped_scroll_update: bool = !frame_arena.stashed_scroll_nodes.is_empty();
                    let (tree_damage, layout_pending): (DamageRegion, bool) =
                        tree.collect_surgical_paint_damage(scale, allow_partial_layout);
                    let overflowed: bool = tree.take_full_damage_overflow();
                    for &(nid, _) in frame_arena.stashed_scroll_nodes.iter() {
                        if let Some(node) = tree.get_node_mut(nid) {
                            node.get_mut_dirty().insert(DIRTY_SUBTREE_LAYOUT);
                        }
                        if let Some(meta) = tree.get_mut_meta().get_mut(nid.as_usize()) {
                            let next_dirty: u16 = meta.get_dirty() | DIRTY_SUBTREE_LAYOUT;
                            let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                        }
                    }
                    let layout_needed: bool = layout_pending || tree.root_has_layout_dirty();
                    let s_rev: u64 = tree.get_revision();
                    let trans_after: bool = tree.has_active_transitions();
                    let comp_only: bool = tree.get_last_collect_composite_only();
                    if tree_damage.get_full_damage() || s_rev != prev_rev {
                        if tree_damage.get_full_damage() {
                            damage = DamageRegion::full();
                            if full_reason == FullRedrawReason::None {
                                full_reason = if overflowed {
                                    FullRedrawReason::DamageOverflow
                                } else if !allow_partial_layout && layout_needed {
                                    FullRedrawReason::Forced
                                } else {
                                    FullRedrawReason::LayoutFallback
                                };
                            }
                        } else if tree_damage.bounds_rect().is_some() {
                            Self::merge_damage(&mut damage, tree_damage, phys_w, phys_h);
                        } else if !layout_needed && damage.resolve(phys_w, phys_h).is_none() {
                            damage = DamageRegion::full();
                            if full_reason == FullRedrawReason::None {
                                full_reason = FullRedrawReason::Forced;
                            }
                        }
                    } else if tree_damage.bounds_rect().is_some() {
                        Self::merge_damage(&mut damage, tree_damage, phys_w, phys_h);
                    }
                    if anim_ticked
                        && !damage.get_full_damage()
                        && let Some(prev_rect) = last_frame_dmg.bounds_rect()
                    {
                        damage.add_rect(prev_rect);
                        had_external_damage = true;
                    }
                    if has_active_game && !damage.get_full_damage() {
                        for host in game_hosts.iter() {
                            let _: bool = host.collect_active_viewport_bounds(
                                tree,
                                &mut frame_arena.game_damage_rects,
                            );
                        }
                        for red_val in frame_arena.game_damage_rects.iter() {
                            damage.add_rect(SceneTree::scale_logical_to_phys_rect(*red_val, scale));
                            had_external_damage = true;
                        }
                    }
                    let damage_rect_opt: Option<Rect> = damage.resolve(phys_w, phys_h);
                    let r_us: u64 = Self::phase_lap_us(&mut phase_mark);
                    let has_pending_scroll_work: bool =
                        !tree.get_pending_scroll_into_view().is_empty()
                            || (tree.get_keyboard_inset_height() > 0.0
                                && tree.get_keyboard_avoidance_pending());
                    if damage_rect_opt.is_none() && !layout_needed && !has_pending_scroll_work {
                        needs_ime_sync |= tree.get_focus().focused_node().is_some();
                        return (
                            s_rev,
                            trans_after,
                            comp_only,
                            clipped_scroll_update,
                            LayoutStats::default(),
                            0,
                            r_us,
                            true,
                        );
                    }
                    if !dirty_rect_opt_enabled {
                        damage = DamageRegion::full();
                        if full_reason == FullRedrawReason::None {
                            full_reason = FullRedrawReason::Forced;
                        }
                    }
                    let track_layout_damage: bool =
                        allow_partial_layout && !damage.get_full_damage();
                    let (l_stats, l_report): (LayoutStats, LayoutDamageReport) =
                        with_native_text_metrics(use_native_text_metrics, scale, || {
                            if track_layout_damage {
                                layout_engine.compute_with_damage(tree, viewport, scale)
                            } else {
                                let node_style: LayoutStats = layout_engine.compute(tree, viewport);
                                (node_style, LayoutDamageReport::default())
                            }
                        });
                    let mut scroll_adjusted_after_layout: bool = false;
                    if !clamp_after_resize && !frame_arena.scroll_anchors.is_empty() {
                        scroll_adjusted_after_layout |=
                            apply_scroll_anchors(tree, frame_arena.scroll_anchors.as_slice());
                    }
                    if clamp_after_resize || l_stats.get_nodes_computed() > 0 {
                        frame_arena.callbacks.clear();
                        let clamp_sink: Option<&mut Vec<(EventHandler, Event)>> =
                            if suppress_clamp_events {
                                None
                            } else {
                                Some(&mut frame_arena.callbacks)
                            };
                        scroll_adjusted_after_layout |=
                            clamp_tree_scroll_offsets_with_events(tree, clamp_sink);
                    }
                    let mut programmatic_scroll_hit: bool = false;
                    if tree.flush_scroll_into_view_requests() {
                        scroll_adjusted_after_layout = true;
                        programmatic_scroll_hit = true;
                    }
                    if tree.get_keyboard_inset_height() > 0.0 {
                        let cur_vp_h: f32 = viewport.get_height();
                        let cur_safe_top: f32 = ws_now.get_safe_area().get_top();
                        let vp_changed: bool =
                            (tree.get_keyboard_viewport_height() - cur_vp_h).abs() > 0.5
                                || (tree.get_keyboard_safe_top() - cur_safe_top).abs() > 0.5;
                        if vp_changed {
                            let _: &mut SceneTree = tree
                                .set_keyboard_viewport_height(cur_vp_h)
                                .set_keyboard_safe_top(cur_safe_top)
                                .set_keyboard_avoidance_pending(true);
                        }
                        if (tree.get_keyboard_avoidance_pending()
                            || l_stats.get_nodes_computed() > 0)
                            && tree.ensure_focused_input_visible_above_keyboard()
                        {
                            scroll_adjusted_after_layout = true;
                            programmatic_scroll_hit = true;
                        }
                    }
                    if scroll_adjusted_after_layout && !damage.get_full_damage() {
                        let scroll_count: usize = tree.scroll_nodes().len();
                        let mut added_scroll_rect: bool = false;
                        for idx in 0..scroll_count {
                            let sid: NodeId = tree.scroll_nodes()[idx];
                            if let Some(scroll_node) = tree.get_node(sid)
                                && scroll_node.get_dirty().intersects(DIRTY_SCROLL)
                                && let Some(logical_rect) = tree.node_conservative_logical_rect(sid)
                            {
                                damage.add_rect(SceneTree::scale_logical_to_phys_rect(
                                    logical_rect,
                                    scale,
                                ));
                                added_scroll_rect = true;
                            }
                        }
                        if programmatic_scroll_hit && !added_scroll_rect {
                            damage = DamageRegion::full();
                            if full_reason == FullRedrawReason::None {
                                full_reason = FullRedrawReason::Forced;
                            }
                        }
                    }
                    programmatic_scroll_moved = scroll_adjusted_after_layout;
                    let l_us: u64 = Self::phase_lap_us(&mut phase_mark);
                    let mut clipped_scroll_contained: bool = false;
                    if l_stats.get_nodes_computed() > 0 && !damage.get_full_damage() {
                        let contained_in_scroll: bool = all_dirty_in_clipped_scroll
                            && frame_arena.stashed_scroll_nodes.iter().all(
                                |(sid, old_b): &(NodeId, Rect)| {
                                    tree.get_node(*sid)
                                        .map(|scene_node: &SceneNode| {
                                            scene_node.get_layout_box().get_bounds() == *old_b
                                        })
                                        .unwrap_or(false)
                                },
                            );
                        clipped_scroll_contained = contained_in_scroll;
                        if !allow_partial_layout {
                            damage = DamageRegion::full();
                            if full_reason == FullRedrawReason::None {
                                full_reason = FullRedrawReason::Forced;
                            }
                        } else if contained_in_scroll
                            && !anim_ticked
                            && !tree.has_active_transitions()
                        {
                            let mut tight_scroll: DamageRegion = DamageRegion::default();
                            for &(sid, _) in frame_arena.stashed_scroll_nodes.iter() {
                                if let Some(logical_rect) = tree.node_conservative_logical_rect(sid)
                                {
                                    tight_scroll.add_rect(SceneTree::scale_logical_to_phys_rect(
                                        logical_rect,
                                        scale,
                                    ));
                                }
                            }
                            if tight_scroll.bounds_rect().is_some() {
                                if had_external_damage {
                                    Self::merge_damage(&mut damage, tight_scroll, phys_w, phys_h);
                                } else {
                                    damage = tight_scroll;
                                }
                            }
                        } else if contained_in_scroll {
                            for &(sid, _) in frame_arena.stashed_scroll_nodes.iter() {
                                if let Some(logical_rect) = tree.node_conservative_logical_rect(sid)
                                {
                                    damage.add_rect(SceneTree::scale_logical_to_phys_rect(
                                        logical_rect,
                                        scale,
                                    ));
                                }
                            }
                        } else if l_report.fallback_kind != LAYOUT_FALLBACK_NONE {
                            damage = DamageRegion::full();
                            if full_reason == FullRedrawReason::None {
                                full_reason = match l_report.fallback_kind {
                                    LAYOUT_FALLBACK_PORTAL => FullRedrawReason::PortalBackdrop,
                                    LAYOUT_FALLBACK_OVERFLOW => FullRedrawReason::DamageOverflow,
                                    _ => FullRedrawReason::LayoutFallback,
                                };
                            }
                        } else if l_report.damage.bounds_rect().is_some() {
                            Self::merge_damage(&mut damage, l_report.damage, phys_w, phys_h);
                        }
                    }
                    let keep_clipped_scroll: bool = clipped_scroll_contained
                        || (clipped_scroll_update && comp_only)
                        || (any_clipped_scroll_dirty && !layout_pending);
                    if let Some(webview_node) = tree.active_webview_node() {
                        if !tree.is_node_structurally_visible(webview_node) {
                            tree.set_active_webview_node(None);
                            webview_sync_close = true;
                        } else if let Some(webview_bounds) = tree.node_screen_bounds(webview_node) {
                            let webview_alpha: f32 = tree.node_effective_opacity(webview_node);
                            webview_sync_rect = Some((webview_bounds, webview_alpha));
                        }
                    }
                    needs_ime_sync |= tree.get_focus().focused_node().is_some();
                    (
                        s_rev,
                        trans_after,
                        comp_only,
                        keep_clipped_scroll,
                        l_stats,
                        l_us,
                        r_us,
                        false,
                    )
                },
                (0, false, false, false, LayoutStats::default(), 0, 0, false),
            )
        };
        let has_clamp_callbacks: bool = {
            let Self { frame_arena, .. } = self;
            !frame_arena.callbacks.is_empty()
        };
        if programmatic_scroll_moved || has_clamp_callbacks {
            if has_clamp_callbacks {
                self.invoke_reused_callbacks();
            }
            if programmatic_scroll_moved {
                self.clear_hover_for_scroll();
            }
            self.flush_reactive_and_scene_updates();
            let post_scroll_rev: u64 = self
                .get_scene()
                .with_read(SceneTree::get_revision, scene_rev);
            if post_scroll_rev != scene_rev {
                let mut clamp_mutated_layout: bool = false;
                let Self {
                    scene,
                    layout_engine,
                    frame_arena,
                    ..
                } = self;
                scene_rev = scene.with_write(
                    |tree: &mut SceneTree| {
                        let (extra_dmg, extra_layout): (DamageRegion, bool) =
                            tree.collect_surgical_paint_damage(scale, allow_partial_layout);
                        let _: bool = tree.take_full_damage_overflow();
                        if extra_dmg.get_full_damage() {
                            damage = DamageRegion::full();
                            if full_reason == FullRedrawReason::None {
                                full_reason = FullRedrawReason::LayoutFallback;
                            }
                        } else if extra_dmg.bounds_rect().is_some() {
                            Self::merge_damage(&mut damage, extra_dmg, phys_w, phys_h);
                        }
                        if extra_layout || tree.root_has_layout_dirty() {
                            let (sub_stats, sub_report): (LayoutStats, LayoutDamageReport) =
                                with_native_text_metrics(use_native_text_metrics, scale, || {
                                    if allow_partial_layout && !damage.get_full_damage() {
                                        layout_engine.compute_with_damage(tree, viewport, scale)
                                    } else {
                                        let st: LayoutStats = layout_engine.compute(tree, viewport);
                                        (st, LayoutDamageReport::default())
                                    }
                                });
                            if sub_stats.get_nodes_computed() > 0 {
                                if clamp_tree_scroll_offsets(tree) {
                                    let (clamp_dmg, _): (DamageRegion, bool) = tree
                                        .collect_surgical_paint_damage(scale, allow_partial_layout);
                                    let _: bool = tree.take_full_damage_overflow();
                                    if clamp_dmg.get_full_damage() {
                                        damage = DamageRegion::full();
                                        if full_reason == FullRedrawReason::None {
                                            full_reason = FullRedrawReason::LayoutFallback;
                                        }
                                    } else if clamp_dmg.bounds_rect().is_some() {
                                        Self::merge_damage(&mut damage, clamp_dmg, phys_w, phys_h);
                                    }
                                }
                                if has_clamp_callbacks {
                                    clamp_mutated_layout = true;
                                }
                            }
                            if sub_stats.get_nodes_computed() > 0 && !damage.get_full_damage() {
                                if sub_report.fallback_kind != LAYOUT_FALLBACK_NONE {
                                    damage = DamageRegion::full();
                                    if full_reason == FullRedrawReason::None {
                                        full_reason = FullRedrawReason::LayoutFallback;
                                    }
                                } else if sub_report.damage.bounds_rect().is_some() {
                                    Self::merge_damage(
                                        &mut damage,
                                        sub_report.damage,
                                        phys_w,
                                        phys_h,
                                    );
                                }
                            }
                            layout_stats = sub_stats;
                        }
                        needs_ime_sync |= tree.get_focus().focused_node().is_some();
                        tree.get_revision()
                    },
                    post_scroll_rev,
                );
                if clamp_mutated_layout {
                    frame_arena.suppress_clamp_scroll_events = true;
                }
            }
        }
        if needs_ime_sync {
            self.sync_ime_focus();
        }
        if let Some((webview_bounds, webview_alpha)) = webview_sync_rect {
            let _: bool = sync_webview_sheet_frame(webview_bounds, webview_alpha);
        } else if webview_sync_close {
            let _: bool = close_webview_sheet_bridge();
        }
        let vel_after: Point = self.get_scroll_velocity();
        let smooth_after: Point = self.get_smooth_scroll_pending();
        let vel_moving_after: bool = vel_after.get_x().hypot(vel_after.get_y()) > 1.5;
        let smooth_moving_after: bool = smooth_after.get_x().hypot(smooth_after.get_y()) > 0.05;
        let active_scroll_after: bool = vel_moving_after || smooth_moving_after;
        let active_anim_after: bool = has_active_game || has_transitions_after;
        self.set_was_animating(active_anim_after || active_scroll_after);
        if early_skip_layout || damage.resolve(phys_w, phys_h).is_none() {
            let skipped: FrameStats = self.get_mut_renderer().record_skipped_frame();
            self.get_mut_surface_present().record_skipped_no_damage();
            let layout_telemetry: LayoutTelemetry = self.get_layout_engine().layout_telemetry();
            if !early_skip_layout {
                self.set_last_rendered_revision(scene_rev);
                self.set_pending_damage(DamageRegion::default());
                self.set_pending_full_redraw_reason(FullRedrawReason::None);
            }
            #[cfg(not(target_arch = "wasm32"))]
            let wall_elapsed_secs: f32 = self
                .get_last_active_present_at()
                .map(|stamp: Instant| stamp.elapsed().as_secs_f32())
                .unwrap_or(0.0);
            #[cfg(target_arch = "wasm32")]
            let wall_elapsed_secs: f32 = 0.0;
            let idle_secs: f32 =
                (self.get_idle_secs_since_present() + anim_dt).max(wall_elapsed_secs);
            self.set_idle_secs_since_present(idle_secs);
            self.set_is_idle_frame(true);
            let idle_changed: bool = self.get_context().set_is_idle(true);
            let mut fps_changed: bool = false;
            if idle_secs >= IDLE_SETTLE_SECS || self.get_fps_accum_frames() == 0 {
                self.set_fps_accum_secs(0.0);
                self.set_fps_accum_frames(0);
                self.set_active_present_fps(0.0);
                fps_changed = self.get_context().set_present_fps(0.0);
                fps_changed |= self.get_context().set_live_fps(0.0);
            } else if idle_changed {
                fps_changed |= self.get_context().set_live_fps(0.0);
            }
            if idle_changed || fps_changed {
                self.flush_reactive_and_scene_updates();
                if self.has_dirty_scene() {
                    self.set_idle_badge_paint_pending(true);
                    notify_frame_needed();
                }
            }
            if prev_rev > 0
                && !self.get_was_animating()
                && !self.get_route_prewarmer().get_pending().is_empty()
            {
                let ctx_key: PrewarmContextKey = self.get_route_prewarmer().get_active_context();
                let spent_us: u64 = input_us
                    .saturating_add(reactive_us)
                    .saturating_add(layout_us);
                let _: usize = self.get_mut_route_prewarmer().step_idle_post_frame1(
                    ctx_key,
                    spent_us,
                    had_input_events,
                );
            }
            self.set_last_frame_telemetry(FrameTelemetry {
                frame_id: skipped.get_frame_index(),
                phases: FramePhaseMetrics {
                    input_us,
                    reactive_us,
                    layout_us,
                    paint_list_us: 0,
                    raster_us: 0,
                    present_us: 0,
                },
                dirty_area_ratio: 0.0,
                full_redraw_reason: FullRedrawReason::None,
                target_hz,
                present_fps: self.get_active_present_fps(),
                is_idle: true,
                layout_nodes: layout_stats.get_nodes_computed(),
                draw_commands: 0,
                pixels_shaded: 0,
                target_refresh_mode_hz: native_hz,
                callback_rate_hz: cb_rate_now,
                has_callback_sample: has_cb_now,
                completed_frame_rate_hz: 0.0,
                has_completed_sample: false,
                present_timestamp_ns: 0,
                has_present_timestamp: false,
                submit_outcome: FrameSubmitOutcome::SkippedNoDamage,
                composite_only: false,
                layout_telemetry,
            });
            return Ok(skipped);
        }
        let high_freq_active: bool = active_anim_after || active_scroll_after;
        self.get_mut_renderer()
            .set_high_frequency_active(high_freq_active);
        if viewport != self.get_last_rendered_viewport()
            || scale.to_bits() != self.get_last_rendered_scale().to_bits()
        {
            self.get_mut_frame_budget_stabilizer()
                .on_viewport_or_route_changed();
        }
        set_active_scene_workload_scale(1.0);
        let prev_frame_index: u64 = self.get_renderer().get_frame_index();
        let prev_stats: FrameStats = self.get_renderer().get_last_stats();
        let prev_active_mode: RenderMode = prev_stats.get_active_mode();
        let prev_gpu_direct: bool = prev_stats.get_gpu_direct_draw();
        let (mut frame_stats, composite_only, mut frame_dirty_set, mut frame_dirty_strategy): (
            FrameStats,
            bool,
            DirtyRectSet,
            DirtyRectStrategy,
        ) = {
            let Self {
                scene,
                renderer,
                frame_arena,
                ..
            } = self;
            scene.with_read(
                |tree: &SceneTree| -> Result<
                    (FrameStats, bool, DirtyRectSet, DirtyRectStrategy),
                    PlatformError,
                > {
                    let pre_opt_composite_only: bool = tree_composite_only
                        && layout_stats.get_nodes_computed() == 0
                        && !damage.get_full_damage();
                    let keep_tight_scroll: bool = pre_opt_composite_only
                        || (had_clipped_scroll_update && !damage.get_full_damage());
                    let opt_threshold: f32 = if keep_tight_scroll {
                        1.0
                    } else {
                        DIRTY_RECT_FULL_FRAME_THRESHOLD
                    };
                    for &nid in tree.portal_nodes() {
                        if let Some(p_node) = tree.get_node(nid)
                            && tree.is_node_visible(nid)
                            && Self::portal_needs_backdrop_damage(tree, nid, p_node)
                        {
                            let bounds: Rect = tree
                                .node_screen_bounds(nid)
                                .unwrap_or_else(|| p_node.get_layout_box().get_bounds());
                            if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                                let blur_radius: f32 = tree.backdrop_blur_radius(nid);
                                let portal_dirty: bool =
                                    p_node.get_dirty().get_bits() != DIRTY_NONE;
                                let is_new_or_moved: bool = !frame_arena.visible_portals.iter().any(
                                    |existing: &PortalBackdropRegion| {
                                        existing.get_bounds() == bounds
                                            && existing.get_blur_radius().to_bits()
                                                == blur_radius.to_bits()
                                    },
                                );
                                if is_new_or_moved {
                                    frame_arena.visible_portals.push(PortalBackdropRegion::new(
                                        bounds,
                                        blur_radius,
                                        portal_dirty,
                                    ));
                                }
                            }
                        }
                    }
                    let mut dirty_set: DirtyRectSet =
                        DirtyRectSet::from_damage_region(damage, phys_w, phys_h);
                    let effect_report: EffectDamageReport = if !dirty_set.get_full_frame() {
                        tree.effect_dependency_damage_with_scratch(
                            &mut dirty_set,
                            &frame_arena.visible_portals,
                            (phys_w, phys_h),
                            scale,
                            opt_threshold,
                            &mut frame_arena.effect_regions_scratch,
                        )
                    } else {
                        EffectDamageReport::new(0, frame_arena.visible_portals.len(), true)
                    };
                    if effect_report.get_escalated_full_frame()
                        && full_reason == FullRedrawReason::None
                    {
                        full_reason = FullRedrawReason::PortalBackdrop;
                    }
                    let dirty_strategy: DirtyRectStrategy = dirty_set.select_strategy(
                        phys_w,
                        phys_h,
                        opt_threshold,
                        DIRTY_RECT_MERGE_WASTE_RATIO,
                    );
                    if dirty_strategy == DirtyRectStrategy::FullFrame
                        && full_reason == FullRedrawReason::None
                    {
                        full_reason = FullRedrawReason::DamageOverflow;
                    }
                    damage = dirty_set.to_damage_region(phys_w, phys_h, dirty_strategy);
                    if !damage.get_full_damage() {
                        full_reason = FullRedrawReason::None;
                    }
                    let final_composite_only: bool = pre_opt_composite_only
                        && effect_report.get_expanded_regions() == 0
                        && !damage.get_full_damage();
                    let mut render_params: FrameRenderParams = FrameRenderParams::new(viewport)
                        .with_scale(scale)
                        .with_physical_size(phys_w, phys_h);
                    let _: &mut FrameRenderParams = render_params.set_clear_color(clear).set_layout_stats(layout_stats).set_damage(damage);
                    let stats: FrameStats = renderer.render_frame_composite_aware(
                        tree,
                        &render_params,
                        final_composite_only,
                    )?;
                    Ok((stats, final_composite_only, dirty_set, dirty_strategy))
                },
                Ok((
                    FrameStats::default(),
                    false,
                    DirtyRectSet::default(),
                    DirtyRectStrategy::Empty,
                )),
            )?
        };
        if has_pending_paint_faults() {
            let paint_faults: usize = drain_pending_paint_faults();
            if paint_faults > 0 {
                core_flush_updates();
                let _: usize = self.get_scene().flush_deferred_writes();
                damage = DamageRegion::full();
                full_reason = FullRedrawReason::Forced;
                frame_dirty_set = DirtyRectSet::full();
                frame_dirty_strategy = DirtyRectStrategy::FullFrame;
                let (recovery_layout, recovery_rev): (LayoutStats, u64) = {
                    let Self {
                        scene,
                        layout_engine,
                        ..
                    } = self;
                    scene.with_write(
                        |tree: &mut SceneTree| {
                            let st: LayoutStats =
                                with_native_text_metrics(use_native_text_metrics, scale, || {
                                    layout_engine.compute(tree, viewport)
                                });
                            let _: (DamageRegion, bool) =
                                tree.collect_surgical_paint_damage(scale, false);
                            let _: bool = tree.take_full_damage_overflow();
                            (st, tree.get_revision())
                        },
                        (LayoutStats::default(), scene_rev),
                    )
                };
                scene_rev = recovery_rev;
                let Self {
                    scene, renderer, ..
                } = self;
                frame_stats = scene.with_read(
                    |tree: &SceneTree| -> Result<FrameStats, PlatformError> {
                        let mut recovery_params: FrameRenderParams =
                            FrameRenderParams::new(viewport)
                                .with_scale(scale)
                                .with_physical_size(phys_w, phys_h);
                        let _: &mut FrameRenderParams = recovery_params
                            .set_clear_color(clear)
                            .set_layout_stats(recovery_layout)
                            .set_damage(DamageRegion::full());
                        renderer.render_frame_composite_aware(tree, &recovery_params, false)
                    },
                    Ok(frame_stats),
                )?;
                let _: usize = drain_pending_paint_faults();
            }
        }
        self.sync_window_background_from_display_list(viewport);
        if prev_frame_index > 0
            && frame_stats.get_active_mode() == RenderMode::Software
            && (prev_active_mode != RenderMode::Software || prev_gpu_direct)
        {
            damage = DamageRegion::full();
            if full_reason == FullRedrawReason::None {
                full_reason = FullRedrawReason::Forced;
            }
        }
        self.set_last_dirty_rect_set(frame_dirty_set);
        self.set_last_dirty_strategy(frame_dirty_strategy);
        let raster_us: u64 = Self::phase_lap_us(&mut phase_mark);
        let window_id: WindowId = self.get_window_state().get_id();
        let mut gpu_presented_ts_ns: u64 = 0;
        let mut gpu_exec_ns: u64 = 0;
        let present_res: Result<(), PlatformError> = {
            let Self {
                platform, renderer, ..
            } = self;
            let try_direct_gpu: bool =
                frame_stats.get_gpu_direct_draw() || renderer.framebuffer().is_none();
            if try_direct_gpu {
                if let Some(submit_res) =
                    renderer.with_direct_gpu_submission(clear, |submission: &GpuFrameSubmission| {
                        platform.present_gpu_frame(window_id, submission)
                    })
                {
                    match submit_res {
                        Ok(receipt) if receipt.get_presented() && !receipt.get_device_lost() => {
                            gpu_presented_ts_ns = receipt.get_presented_time_ns();
                            gpu_exec_ns = receipt.get_gpu_exec_ns();
                            Ok(())
                        }
                        Ok(receipt) if receipt.get_device_lost() => {
                            renderer.invalidate_gpu_surface_resources();
                            let _: bool = renderer.recover_gpu_present_fault(DamageRegion::full());
                            frame_stats.set_active_mode(RenderMode::Software);
                            frame_stats.set_gpu_direct_draw(false);
                            if let Some(fb) = renderer.framebuffer() {
                                platform.present_framebuffer_region(
                                    window_id,
                                    fb,
                                    DamageRegion::full(),
                                )
                            } else {
                                Err(PlatformError::SurfaceError(
                                    ERR_GPU_PRESENT_NO_FRAME.to_string(),
                                ))
                            }
                        }
                        Ok(_) => {
                            renderer.invalidate_gpu_surface_resources();
                            let _: bool = renderer.recover_gpu_present_fault(DamageRegion::full());
                            frame_stats.set_active_mode(RenderMode::Software);
                            frame_stats.set_gpu_direct_draw(false);
                            if let Some(fb) = renderer.framebuffer() {
                                platform.present_framebuffer_region(
                                    window_id,
                                    fb,
                                    DamageRegion::full(),
                                )
                            } else {
                                Err(PlatformError::SurfaceError(
                                    ERR_GPU_PRESENT_NO_FRAME.to_string(),
                                ))
                            }
                        }
                        Err(PlatformError::SurfaceError(msg)) => {
                            renderer.invalidate_gpu_surface_resources();
                            let _: bool = renderer.recover_gpu_present_fault(DamageRegion::full());
                            frame_stats.set_active_mode(RenderMode::Software);
                            frame_stats.set_gpu_direct_draw(false);
                            if let Some(fb) = renderer.framebuffer() {
                                platform.present_framebuffer_region(
                                    window_id,
                                    fb,
                                    DamageRegion::full(),
                                )
                            } else {
                                Err(PlatformError::SurfaceError(msg))
                            }
                        }
                        Err(other_err) => Err(other_err),
                    }
                } else if let Some(frame_pixels) = renderer.framebuffer() {
                    platform.present_framebuffer_region(window_id, frame_pixels, damage)
                } else {
                    renderer.invalidate_gpu_surface_resources();
                    Err(PlatformError::SurfaceError(
                        ERR_GPU_PRESENT_NO_FRAME.to_string(),
                    ))
                }
            } else if let Some(frame_pixels) = renderer.framebuffer() {
                platform.present_framebuffer_region(window_id, frame_pixels, damage)
            } else {
                renderer.invalidate_gpu_surface_resources();
                Err(PlatformError::SurfaceError(
                    ERR_GPU_PRESENT_NO_FRAME.to_string(),
                ))
            }
        };
        let present_us: u64 = Self::phase_lap_us(&mut phase_mark);
        let layout_telemetry: LayoutTelemetry = self.get_layout_engine().layout_telemetry();
        let dirty_area_ratio: f32 = Self::compute_dirty_area_ratio(damage, phys_w, phys_h);
        if let Err(err) = present_res {
            self.get_mut_renderer().invalidate_gpu_surface_resources();
            self.get_mut_surface_present().record_submit_failed();
            self.set_pending_full_damage(FullRedrawReason::Forced);
            notify_frame_needed();
            frame_stats.set_submit_outcome(FrameSubmitOutcome::SubmitFailed);
            self.set_last_frame_telemetry(FrameTelemetry {
                frame_id: frame_stats.get_frame_index(),
                phases: FramePhaseMetrics {
                    input_us,
                    reactive_us,
                    layout_us,
                    paint_list_us: 0,
                    raster_us,
                    present_us,
                },
                dirty_area_ratio,
                full_redraw_reason: full_reason,
                target_hz,
                present_fps: self.get_active_present_fps(),
                is_idle: false,
                layout_nodes: frame_stats.get_layout_nodes(),
                draw_commands: frame_stats.get_draw_commands(),
                pixels_shaded: frame_stats.get_pixels_shaded(),
                target_refresh_mode_hz: native_hz,
                callback_rate_hz: cb_rate_now,
                has_callback_sample: has_cb_now,
                completed_frame_rate_hz: 0.0,
                has_completed_sample: false,
                present_timestamp_ns: 0,
                has_present_timestamp: false,
                submit_outcome: FrameSubmitOutcome::SubmitFailed,
                composite_only,
                layout_telemetry,
            });
            return Err(err);
        }
        let present_ts_ns: u64 = if gpu_presented_ts_ns > 0 {
            gpu_presented_ts_ns
        } else {
            self.get_monotonic_clock_ns()
        };
        self.get_mut_surface_present()
            .record_submitted(Some(present_ts_ns));
        frame_stats.set_submit_outcome(FrameSubmitOutcome::Submitted);
        let was_idle_badge_paint: bool = self.get_idle_badge_paint_pending()
            && !active_anim_after
            && !active_scroll_after
            && self.get_active_pointers().is_empty()
            && viewport == self.get_last_rendered_viewport()
            && scale.to_bits() == self.get_last_rendered_scale().to_bits();
        self.set_idle_badge_paint_pending(false);
        let prev_rendered_rev: u64 = self.get_last_rendered_revision();
        self.set_last_frame_damage(damage);
        self.set_last_rendered_revision(scene_rev);
        self.set_last_rendered_viewport(viewport);
        self.set_last_rendered_scale(scale);
        self.set_last_native_text_metrics(use_native_text_metrics);
        self.set_pending_damage(DamageRegion::default());
        self.set_pending_full_redraw_reason(FullRedrawReason::None);
        let (has_prev_a11y, prev_focus_id): (bool, Option<NodeId>) = {
            let Self { last_a11y_tree, .. } = self;
            (
                last_a11y_tree.is_some(),
                last_a11y_tree.as_ref().and_then(A11yTree::focused_node),
            )
        };
        let cur_focus_id: Option<NodeId> = self
            .get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
        let a11y_needs_sync: bool = !has_prev_a11y
            || prev_rendered_rev != scene_rev
            || prev_focus_id != cur_focus_id
            || !self.get_services().get_announcements().is_empty();
        if a11y_needs_sync {
            let _: A11yTreeDiff = self.sync_accessibility_to_platform();
        }
        let post_rev: u64 = self
            .get_scene()
            .with_read(SceneTree::get_revision, scene_rev);
        if post_rev != scene_rev {
            notify_frame_needed();
        }
        if was_idle_badge_paint {
            self.set_is_idle_frame(true);
            self.set_active_present_fps(0.0);
            let _: bool = self.get_context().set_is_idle(true);
            let _: bool = self.get_context().set_present_fps(0.0);
            let _: bool = self.get_context().set_live_fps(0.0);
        } else {
            self.set_idle_secs_since_present(0.0);
            #[cfg(not(target_arch = "wasm32"))]
            self.set_last_active_present_at(Some(Instant::now()));
            self.set_is_idle_frame(false);
            let _: bool = self.get_context().set_is_idle(false);
            let next_fps_secs: f32 = self.get_fps_accum_secs() + raw_wall_dt;
            let next_fps_frames: u32 = self.get_fps_accum_frames().saturating_add(1);
            if next_fps_secs >= 0.35 {
                let measured: f32 = ((next_fps_frames as f32) / next_fps_secs).max(0.1);
                let rounded: f32 = (measured * 2.0).round() * 0.5;
                self.set_active_present_fps(rounded);
                let _: bool = self.get_context().set_present_fps(rounded);
                let _: bool = self.get_context().set_live_fps(rounded);
                self.set_fps_accum_secs(0.0);
                self.set_fps_accum_frames(0);
            } else {
                self.set_fps_accum_secs(next_fps_secs);
                self.set_fps_accum_frames(next_fps_frames);
                if self.get_active_present_fps() <= 0.0 {
                    let instant_fps: f32 = if raw_wall_dt > RUNNER_MIN_FRAME_DT_SECS {
                        (((1.0 / raw_wall_dt).max(0.1)) * 2.0).round() * 0.5
                    } else {
                        target_hz
                    };
                    self.set_active_present_fps(instant_fps);
                    let _: bool = self.get_context().set_present_fps(instant_fps);
                    let _: bool = self.get_context().set_live_fps(instant_fps);
                }
            }
        }
        let active_completed_hz: f32 = self.get_active_present_fps();
        let frame_work_us: u64 = layout_us
            .saturating_add(raster_us)
            .saturating_add(present_us);
        let frame_work_ms: f32 = (frame_work_us as f32) * 0.001;
        if self.platform_kind() != PlatformKind::Headless
            && !was_idle_badge_paint
            && has_active_game
            && raw_wall_dt > RUNNER_MIN_FRAME_DT_SECS
        {
            let wall_ms: f32 = raw_wall_dt * 1000.0;
            let gpu_ms: f32 = (gpu_exec_ns as f32) * 1.0e-6;
            let active_cpu_ms: f32 = if frame_stats.get_gpu_direct_draw() {
                (input_us
                    .saturating_add(reactive_us)
                    .saturating_add(layout_us)
                    .saturating_add(raster_us) as f32)
                    * 0.001
            } else {
                frame_work_ms
            };
            let work_ms: f32 = if active_cpu_ms > 0.0 || gpu_ms > 0.0 {
                active_cpu_ms.max(gpu_ms)
            } else {
                0.0
            };
            let stabilizer: &mut FrameBudgetStabilizer =
                self.get_mut_frame_budget_stabilizer().as_mut();
            stabilizer.set_min_scale(1.0);
            let _: f32 = stabilizer.record_frame(wall_ms, work_ms, target_hz);
        }
        if telemetry_on && frame_work_ms > 0.0 {
            let now_ms: u64 = present_ts_ns / 1_000_000;
            let policy_action: FallbackAction = self
                .get_mut_renderer()
                .get_mut_fallback_policy()
                .record_frame_duration_ms(frame_work_ms, now_ms);
            if matches!(
                policy_action,
                FallbackAction::TrimPrefetchAndColdCache { .. }
            ) {
                let _: usize = self.get_mut_route_prewarmer().cancel_all();
            }
        }
        if prev_rev > 0
            && !self.get_was_animating()
            && !self.get_route_prewarmer().get_pending().is_empty()
        {
            let ctx_key: PrewarmContextKey = self.get_route_prewarmer().get_active_context();
            let _: usize = self.get_mut_route_prewarmer().step_idle_post_frame1(
                ctx_key,
                frame_work_us,
                had_input_events,
            );
        }
        self.set_last_frame_telemetry(FrameTelemetry {
            frame_id: frame_stats.get_frame_index(),
            phases: FramePhaseMetrics {
                input_us,
                reactive_us,
                layout_us,
                paint_list_us: 0,
                raster_us,
                present_us,
            },
            dirty_area_ratio,
            full_redraw_reason: full_reason,
            target_hz,
            present_fps: active_completed_hz,
            is_idle: was_idle_badge_paint,
            layout_nodes: frame_stats.get_layout_nodes(),
            draw_commands: frame_stats.get_draw_commands(),
            pixels_shaded: frame_stats.get_pixels_shaded(),
            target_refresh_mode_hz: native_hz,
            callback_rate_hz: cb_rate_now,
            has_callback_sample: has_cb_now,
            completed_frame_rate_hz: active_completed_hz,
            has_completed_sample: true,
            present_timestamp_ns: present_ts_ns,
            has_present_timestamp: true,
            submit_outcome: FrameSubmitOutcome::Submitted,
            composite_only,
            layout_telemetry,
        });
        self.flush_window_commands()?;
        Ok(frame_stats)
    }

    /// Advances the internal `FrameClock` by `dt_secs`, executes one full UI/game frame, and resets transient input deltas.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `f32` - Elapsed seconds since the previous frame.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame telemetry for the rendered frame.
    pub fn step_game_frame(&mut self, dt_secs: f32) -> Result<FrameStats, PlatformError> {
        if !self.get_background_frozen() && !self.get_resume_zero_dt_pending() {
            let _: u32 = self.get_mut_frame_clock().tick(dt_secs);
        }
        let stats: FrameStats = self.step_frame()?;
        if !self.get_background_frozen() {
            self.get_mut_input_state().begin_frame();
        }
        Ok(stats)
    }

    /// Blocks on OS events while foreground-idle with zero wakeups per second and dispatches waking events immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when one or more OS events arrived upon waking.
    pub fn wait_idle_events(&mut self) -> Result<bool, PlatformError> {
        self.flush_window_commands()?;
        let events: Vec<WindowEvent> = self.poll_or_wait_events(NativeEventWait::Infinite);
        let received: bool = !events.is_empty();
        if received {
            self.dispatch_coalesced_events(events);
        }
        Ok(received)
    }

    /// Blocks on OS events up to `timeout_ms` while waiting to settle into `Idle`, dispatching any waking events immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application.
    /// - `u32` - Maximum wait duration in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PlatformError>` - `Ok(true)` when one or more OS events arrived before timeout.
    pub fn wait_idle_events_timeout(&mut self, timeout_ms: u32) -> Result<bool, PlatformError> {
        self.flush_window_commands()?;
        let events: Vec<WindowEvent> =
            self.poll_or_wait_events(NativeEventWait::Timeout(timeout_ms));
        let received: bool = !events.is_empty();
        if received {
            self.dispatch_coalesced_events(events);
        }
        Ok(received)
    }

    /// Runs the interactive frame loop until `max_frames` is reached or the window closes.
    ///
    /// Parks cleanly on kernel OS events (`wait_for_events`) with zero wakeups per second whenever the foreground
    /// scene is completely static (`!has_pending_work()`), while OS window delegates drive synchronous zero-lag live resizing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Option<u64>` - Optional frame limit (`None` loops until `CloseRequested` or termination).
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Telemetry from the final rendered frame.
    pub fn run_frames(&mut self, max_frames: Option<u64>) -> Result<FrameStats, PlatformError> {
        self.run_loop_internal(
            max_frames,
            true,
            |_: &mut Context, _: f32| true,
            |_: &SceneHandle| {},
        )
    }

    /// Runs up to `max_frames` frames (`None` loops until window closure), invoking `on_post_frame` immediately after each successful frame layout and paint pass.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Option<u64>` - Optional frame limit (`None` loops until `CloseRequested` or termination).
    /// - `PostFrameFn` - Post-frame callback invoked with `&SceneHandle` right after `step_frame` completes.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Telemetry from the final rendered frame.
    pub fn run_frames_with_post_frame<PostFrameFn>(
        &mut self,
        max_frames: Option<u64>,
        on_post_frame: PostFrameFn,
    ) -> Result<FrameStats, PlatformError>
    where
        PostFrameFn: FnMut(&SceneHandle),
    {
        self.run_loop_internal(
            max_frames,
            true,
            |_: &mut Context, _: f32| true,
            on_post_frame,
        )
    }

    /// Runs the interactive frame loop while invoking `on_tick` before each rendered frame until the callback returns `false` or the window closes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `F` - Per-frame callback receiving `(&mut Context, f32)` frame delta seconds and returning `true` to continue or `false` to stop.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Telemetry from the final rendered frame.
    pub fn run_with_tick<F>(&mut self, on_tick: F) -> Result<FrameStats, PlatformError>
    where
        F: FnMut(&mut Context, f32) -> bool,
    {
        self.run_loop_internal(None, false, on_tick, |_: &SceneHandle| {})
    }

    /// Runs the core frame loop with optional idle-parking, a per-frame pre-step tick hook, and a post-frame hook.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Option<u64>` - Optional frame limit (`None` loops until `on_tick` returns `false` or window closure).
    /// - `bool` - Whether foreground static scenes may park on kernel idle waits.
    /// - `F` - Per-frame callback invoked immediately before `step_frame`.
    /// - `PostFrameFn` - Per-frame callback invoked immediately after a successful `step_frame`.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Telemetry from the final rendered frame.
    fn run_loop_internal<F, PostFrameFn>(
        &mut self,
        max_frames: Option<u64>,
        allow_idle_park: bool,
        mut on_tick: F,
        mut on_post_frame: PostFrameFn,
    ) -> Result<FrameStats, PlatformError>
    where
        F: FnMut(&mut Context, f32) -> bool,
        PostFrameFn: FnMut(&SceneHandle),
    {
        let mut idle_pump_paused: bool = false;
        let mut last_stats: FrameStats = FrameStats::default();
        let mut rendered: u64 = 0;
        let mut consecutive_surface_errors: u32 = 0;
        let mut loop_err: Option<PlatformError> = None;
        #[cfg(not(target_arch = "wasm32"))]
        let mut prev_instant: Instant = Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        let mut next_deadline: Instant = prev_instant;
        while self.get_running() {
            if self.get_background_frozen() && max_frames.is_none() {
                self.set_in_step_frame(true);
                let wait_res: Result<FrameStats, PlatformError> = self.wait_background_events();
                self.set_in_step_frame(false);
                match wait_res {
                    Ok(stats) => last_stats = stats,
                    Err(err) => {
                        loop_err = Some(err);
                        break;
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let resume_now: Instant = Instant::now();
                    prev_instant = resume_now;
                    next_deadline = resume_now;
                }
                continue;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if allow_idle_park
                && max_frames.is_none()
                && rendered > 0
                && self.platform_kind() != PlatformKind::Headless
                && !self.has_pending_work()
            {
                if !idle_pump_paused {
                    let Self { platform, .. } = self;
                    platform.set_frame_pump_paused(true);
                    idle_pump_paused = true;
                }
                let settle_delay: Option<u64> = self.idle_settle_delay_ms();
                if settle_delay.is_some()
                    && self.has_idle_settle_elapsed()
                    && self.transition_to_idle_if_settled()
                {
                    let wake_now: Instant = Instant::now();
                    prev_instant = wake_now;
                    next_deadline = wake_now;
                    if self.get_running() && !self.get_background_frozen() && idle_pump_paused {
                        let Self { platform, .. } = self;
                        platform.set_frame_pump_paused(false);
                        idle_pump_paused = false;
                    }
                    continue;
                }
                let idle_res: Result<bool, PlatformError> = match settle_delay {
                    Some(delay_ms) => {
                        self.wait_idle_events_timeout(delay_ms.min(u32::MAX as u64) as u32)
                    }
                    None => self.wait_idle_events(),
                };
                match idle_res {
                    Ok(received) => {
                        if settle_delay.is_some()
                            && !self.has_pending_work()
                            && (!received || self.has_idle_settle_elapsed())
                        {
                            let _: bool = self.transition_to_idle_if_settled();
                        }
                    }
                    Err(err) => {
                        loop_err = Some(err);
                        break;
                    }
                }
                let wake_now: Instant = Instant::now();
                prev_instant = wake_now;
                next_deadline = wake_now;
                if self.get_running()
                    && !self.get_background_frozen()
                    && self.has_pending_work()
                    && idle_pump_paused
                {
                    let Self { platform, .. } = self;
                    platform.set_frame_pump_paused(false);
                    idle_pump_paused = false;
                }
                continue;
            }
            if idle_pump_paused && !self.get_background_frozen() {
                let Self { platform, .. } = self;
                platform.set_frame_pump_paused(false);
                idle_pump_paused = false;
            }
            #[cfg(not(target_arch = "wasm32"))]
            let frame_start: Instant = Instant::now();
            #[cfg(not(target_arch = "wasm32"))]
            if max_frames.is_none() {
                if self.get_resume_zero_dt_pending() {
                    prev_instant = frame_start;
                    next_deadline = frame_start;
                } else {
                    let real_dt: f32 = frame_start
                        .duration_since(prev_instant)
                        .as_secs_f32()
                        .clamp(RUNNER_MIN_FRAME_DT_SECS, 0.05);
                    prev_instant = frame_start;
                    let _: u32 = self.get_mut_frame_clock().tick(real_dt);
                }
            }
            #[cfg(target_arch = "wasm32")]
            let _: bool = allow_idle_park;
            let tick_dt: f32 = self.get_frame_clock().get_delta_secs();
            if !on_tick(self.get_mut_context(), tick_dt) {
                break;
            }
            self.set_in_step_frame(true);
            let step_res: Result<FrameStats, PlatformError> = self.step_frame();
            self.set_in_step_frame(false);
            match step_res {
                Ok(stats) => {
                    consecutive_surface_errors = 0;
                    last_stats = stats;
                    let post_scene: SceneHandle = self.get_scene().clone();
                    on_post_frame(&post_scene);
                }
                Err(PlatformError::SurfaceError(msg)) => {
                    consecutive_surface_errors = consecutive_surface_errors.saturating_add(1);
                    self.set_pending_full_damage(FullRedrawReason::Forced);
                    notify_frame_needed();
                    if consecutive_surface_errors >= RUNNER_MAX_CONSECUTIVE_SURFACE_ERRORS {
                        loop_err = Some(PlatformError::SurfaceError(msg));
                        break;
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if max_frames.is_none() {
                        let _: bool = self
                            .wait_idle_events_timeout(RUNNER_SURFACE_RETRY_BACKOFF_MS)
                            .unwrap_or(false);
                    }
                }
                Err(err) => {
                    loop_err = Some(err);
                    break;
                }
            }
            rendered = rendered.saturating_add(1);
            if let Some(limit) = max_frames
                && rendered >= limit
            {
                break;
            }
            if !self.get_running() {
                break;
            }
            if self.get_background_frozen() && max_frames.is_none() {
                continue;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if max_frames.is_none() {
                let min_interval_secs: f32 = self.min_frame_interval_secs();
                if min_interval_secs > 0.0 {
                    let target_budget: Duration =
                        Duration::from_secs_f64(f64::from(min_interval_secs));
                    next_deadline = next_deadline
                        .checked_add(target_budget)
                        .unwrap_or(frame_start);
                    let now: Instant = Instant::now();
                    if now >= next_deadline {
                        if now.duration_since(next_deadline) > target_budget {
                            next_deadline = now;
                        }
                    } else {
                        #[cfg(target_os = "windows")]
                        {
                            let wait_us: u64 = next_deadline.duration_since(now).as_micros() as u64;
                            win32_sleep_precise_us(wait_us);
                        }
                        #[cfg(not(target_os = "windows"))]
                        {
                            sleep(next_deadline.duration_since(now));
                        }
                    }
                } else {
                    next_deadline = frame_start;
                }
            }
        }
        if idle_pump_paused && self.get_running() && !self.get_background_frozen() {
            let Self { platform, .. } = self;
            platform.set_frame_pump_paused(false);
        }
        if let Some(err) = loop_err {
            return Err(err);
        }
        Ok(last_stats)
    }

    /// Cancels all active pointer/touch contacts and resets transient gesture, drag, hover, and pressed UI state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    pub(crate) fn cancel_all_active_pointers(&mut self) {
        let had_pointers: bool = !self.get_active_pointers().is_empty();
        self.get_mut_active_pointers().clear();
        self.get_mut_active_pointer_devices().clear();
        if had_pointers {
            self.publish_active_touches();
        }
        let _: bool = self.get_context().set_swipe_drag_offset(0.0);
        self.get_mut_gesture_arena().reset_all();
        self.set_gesture_origin(None);
        self.set_gesture_suppressed(false);
        self.set_pinch_base_dist(0.0);
        self.set_gesture_hold_secs(0.0);
        self.set_long_press_fired(false);
        self.set_touch_drag_pointer_id(None);
        self.set_touch_drag_origin(None);
        self.set_touch_drag_last(None);
        self.set_touch_dragging(false);
        self.set_touch_drag_travel(0.0);
        self.set_touch_scroll_axis(0);
        self.set_touch_vel_accum_delta(Point::default());
        self.clear_touch_vel_samples();
        self.clear_input_resample_ring();
        self.set_touch_vel_idle_secs(0.0);
        self.set_scrollbar_dragging(false);
        self.set_scrollbar_drag_axis(SCROLLBAR_AXIS_NONE);
        self.set_scrollbar_grab_offset(0.0);
        self.set_text_selecting_node(None);
        self.set_touch_scroll_target(None);
        self.set_smooth_scroll_pending(Point::default());
        self.set_smooth_scroll_velocity(Point::default());
        self.set_smooth_scroll_target(None);
        self.get_mut_input_state().get_mut_keys_down().clear();
        self.get_mut_input_state().get_mut_buttons_down().clear();
        self.get_mut_input_state()
            .set_modifiers(Modifiers::default());
        self.set_pointer_inside_window(false);
        self.cancel_pressed_node_with_event();
        self.clear_hover_chain();
    }

    /// Reconciles active touch contacts against the OS ground-truth live pointer ID list, pruning any stale/missed touches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `&[u64]` - Currently active OS touch pointer identifiers.
    pub fn reconcile_active_touch_ids(&mut self, live_ids: &[u64]) {
        let stale_ids: Vec<u64> = self
            .get_active_pointers()
            .keys()
            .copied()
            .filter(|id: &u64| {
                self.get_active_pointer_devices().get(id) == Some(&PointerDevice::Touch)
                    && !live_ids.contains(id)
            })
            .collect();
        if stale_ids.is_empty() {
            return;
        }
        for stale_id in stale_ids.into_iter() {
            let _: Option<Point> = self.get_mut_active_pointers().remove(&stale_id);
            let _: Option<PointerDevice> = self.get_mut_active_pointer_devices().remove(&stale_id);
            self.get_mut_gesture_arena().remove_pointer(stale_id);
        }
        self.publish_active_touches();
        if self.get_active_pointers().is_empty() {
            let _: bool = self.get_context().set_swipe_drag_offset(0.0);
            self.get_mut_gesture_arena().reset_sequence();
            self.set_gesture_origin(None);
            self.set_gesture_suppressed(false);
            self.set_pinch_base_dist(0.0);
            self.set_gesture_hold_secs(0.0);
            self.set_long_press_fired(false);
            self.set_touch_drag_pointer_id(None);
            self.set_touch_drag_origin(None);
            self.set_touch_drag_last(None);
            self.set_touch_dragging(false);
            self.set_touch_drag_travel(0.0);
            self.set_touch_scroll_axis(0);
            self.set_touch_vel_accum_delta(Point::default());
            self.clear_touch_vel_samples();
            self.set_touch_vel_idle_secs(0.0);
            self.set_scrollbar_dragging(false);
            self.set_scrollbar_drag_axis(SCROLLBAR_AXIS_NONE);
            self.set_scrollbar_grab_offset(0.0);
            self.set_text_selecting_node(None);
            self.cancel_pressed_node_with_event();
            self.clear_hover_chain();
        } else {
            self.sync_remaining_pointer_state();
        }
    }

    /// Clears the pressed scene node, marks it dirty, and emits `EventKind::PointerCancel` (or `PointerLeave` fallback when unhovered) outside the scene borrow.
    fn cancel_pressed_node_with_event(&mut self) {
        self.get_mut_gesture_arena().set_pressed_target(None);
        {
            let Self {
                scene, frame_arena, ..
            } = self;
            frame_arena.callbacks.clear();
            scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(prev_id) = tree.get_focus().pressed_node() {
                        let hovered_now: Option<NodeId> = tree.get_focus().hovered_node();
                        let in_hover_chain: bool = Self::has_ancestor(tree, hovered_now, prev_id);
                        tree.get_mut_focus().set_pressed(None);
                        if let Some(node) = tree.get_node_mut(prev_id) {
                            node.get_mut_interaction().set_pressed(false);
                            if let Some(height_val) =
                                node.get_handlers().handler_for(&EventKind::PointerCancel)
                            {
                                frame_arena.callbacks.push((
                                    height_val,
                                    Event::new(prev_id, EventKind::PointerCancel),
                                ));
                            } else if !in_hover_chain
                                && let Some(leave_handler) =
                                    node.get_handlers().handler_for(&EventKind::PointerLeave)
                            {
                                frame_arena.callbacks.push((
                                    leave_handler,
                                    Event::new(prev_id, EventKind::PointerLeave),
                                ));
                            }
                        }
                        tree.mark_dirty_paint_only(prev_id, DIRTY_PAINT);
                    }
                },
                (),
            );
        }
        self.invoke_reused_callbacks();
    }

    /// Clears the hovered ancestor chain, resets the OS cursor icon when idle, and invokes any `PointerLeave` callbacks outside the scene borrow.
    fn clear_hover_chain(&mut self) {
        let show_desktop_scrollbar: bool = self.shows_desktop_scrollbars();
        {
            let Self {
                scene, frame_arena, ..
            } = self;
            frame_arena.callbacks.clear();
            scene.with_write(
                |tree: &mut SceneTree| {
                    Self::sync_hover_chain(
                        tree,
                        None,
                        show_desktop_scrollbar,
                        &mut frame_arena.callbacks,
                    );
                },
                (),
            );
        }
        if self.get_last_cursor() != CursorIcon::Default
            && self.get_active_pointers().is_empty()
            && !self.get_scrollbar_dragging()
        {
            self.set_last_cursor(CursorIcon::Default);
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::SetCursor(wid, CursorIcon::Default));
        }
        self.invoke_reused_callbacks();
    }

    /// Clears hover from all descendant content inside a scrolling container while preserving a passive desktop `ScrollView` ancestor's scrollbar hover so composite-only scroll frames avoid spurious `DIRTY_PAINT` invalidations.
    fn clear_hover_for_scroll(&mut self) {
        let show_desktop_scrollbar: bool = self.shows_desktop_scrollbars();
        let keep_scroll_ancestor: bool = show_desktop_scrollbar
            && self.get_pointer_inside_window()
            && self.get_active_pointers().is_empty()
            && !self.get_scrollbar_dragging()
            && self.get_last_pointer_device() == PointerDevice::Mouse;
        {
            let Self {
                scene, frame_arena, ..
            } = self;
            frame_arena.callbacks.clear();
            scene.with_write(
                |tree: &mut SceneTree| {
                    let prev: Option<NodeId> = tree.get_focus().hovered_node();
                    if prev.is_none() {
                        return;
                    }
                    let next_hover: Option<NodeId> = if keep_scroll_ancestor {
                        let mut walk: Option<NodeId> = prev;
                        let mut anchor: Option<NodeId> = None;
                        while let Some(nid) = walk {
                            let Some(node) = tree.get_node(nid) else {
                                break;
                            };
                            if node.style_ref().layout_ref().get_overflow() == Overflow::Scroll
                                && node.hover_paint().is_none()
                                && !node
                                    .get_handlers()
                                    .has_handler_for(&EventKind::PointerLeave)
                            {
                                anchor = Some(nid);
                                break;
                            }
                            walk = node.parent_id();
                        }
                        anchor
                    } else {
                        None
                    };
                    Self::sync_hover_chain(
                        tree,
                        next_hover,
                        show_desktop_scrollbar,
                        &mut frame_arena.callbacks,
                    );
                },
                (),
            );
        }
        if self.get_last_cursor() != CursorIcon::Default
            && self.get_active_pointers().is_empty()
            && !self.get_scrollbar_dragging()
        {
            self.set_last_cursor(CursorIcon::Default);
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::SetCursor(wid, CursorIcon::Default));
        }
        self.invoke_reused_callbacks();
    }

    /// Returns whether logical `point` lies strictly inside `[0, viewport.width) x [0, viewport.height)`.
    ///
    /// # Arguments
    ///
    /// - `Point` - Candidate logical pointer coordinates.
    /// - `Size` - Active logical window viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when `point` and `viewport` are finite, non-empty, and `point` is inside the viewport bounds.
    #[must_use]
    fn point_in_viewport(point: Point, viewport: Size) -> bool {
        let pos_x: f32 = point.get_x();
        let pos_y: f32 = point.get_y();
        let width: f32 = viewport.get_width();
        let height: f32 = viewport.get_height();
        pos_x.is_finite()
            && pos_y.is_finite()
            && width.is_finite()
            && height.is_finite()
            && width > 0.0
            && height > 0.0
            && pos_x >= 0.0
            && pos_y >= 0.0
            && pos_x < width
            && pos_y < height
    }

    /// Handles a platform pointer-leave notification by clearing active hover state and resetting cursor without aborting captured drags.
    fn handle_pointer_leave_event(&mut self) {
        self.set_pointer_inside_window(false);
        self.clear_hover_chain();
    }

    /// Cancels a single active pointer identifier and cleanly hands off remaining contacts without freezing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `u64` - Cancelled pointer identifier.
    fn handle_pointer_cancel_single(&mut self, pointer_id: u64) {
        let removed_pt: bool = self.get_mut_active_pointers().remove(&pointer_id).is_some();
        let _: Option<PointerDevice> = self.get_mut_active_pointer_devices().remove(&pointer_id);
        self.get_mut_gesture_arena().remove_pointer(pointer_id);
        if removed_pt {
            self.publish_active_touches();
        }
        if self.get_active_pointers().is_empty() {
            let _: bool = self.get_context().set_swipe_drag_offset(0.0);
            self.get_mut_gesture_arena().reset_sequence();
            self.set_gesture_origin(None);
            self.set_gesture_suppressed(false);
            self.set_pinch_base_dist(0.0);
            self.set_gesture_hold_secs(0.0);
            self.set_long_press_fired(false);
            self.set_touch_drag_pointer_id(None);
            self.set_touch_drag_origin(None);
            self.set_touch_drag_last(None);
            self.set_touch_dragging(false);
            self.set_touch_drag_travel(0.0);
            self.set_touch_scroll_axis(0);
            self.set_touch_vel_accum_delta(Point::default());
            self.clear_touch_vel_samples();
            self.set_touch_vel_idle_secs(0.0);
            self.set_scrollbar_dragging(false);
            self.set_scrollbar_drag_axis(SCROLLBAR_AXIS_NONE);
            self.set_scrollbar_grab_offset(0.0);
            self.set_text_selecting_node(None);
            self.cancel_pressed_node_with_event();
            self.clear_hover_chain();
        } else {
            self.sync_remaining_pointer_state();
        }
    }

    /// Re-anchors pinch baseline or single-finger touch scroll state when transitioning from N pointers to N-1.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    fn sync_remaining_pointer_state(&mut self) {
        if self.get_active_pointers().len() >= 2 {
            let next_base: f32 = self
                .active_pinch_span()
                .map(|(dist, _): (f32, Point)| dist)
                .unwrap_or(0.0);
            self.set_pinch_base_dist(next_base);
            self.get_mut_gesture_arena()
                .claim(ActiveGesture::Pinch, true);
            self.set_touch_drag_pointer_id(None);
            self.set_touch_drag_origin(None);
            self.set_touch_drag_last(None);
            self.set_touch_dragging(false);
            self.set_touch_drag_travel(0.0);
            self.set_touch_scroll_axis(0);
            self.clear_touch_vel_samples();
            return;
        }
        self.set_pinch_base_dist(0.0);
        let remaining: Option<(u64, Point, PointerDevice)> = self
            .get_active_pointers()
            .iter()
            .next()
            .map(|(id, point_coords): (&u64, &Point)| {
                let dev: PointerDevice = self
                    .get_active_pointer_devices()
                    .get(id)
                    .copied()
                    .unwrap_or(PointerDevice::Touch);
                (*id, *point_coords, dev)
            });
        if let Some((rem_id, rem_pos, PointerDevice::Touch)) = remaining {
            let cur_drag_id: Option<u64> = {
                let Self {
                    touch_drag_pointer_id,
                    ..
                } = self;
                *touch_drag_pointer_id
            };
            if cur_drag_id != Some(rem_id)
                || self.get_gesture_arena().primary_pointer() != Some(rem_id)
                || self.get_gesture_arena().get_active() == ActiveGesture::Pinch
            {
                let locked: Option<NodeId> = self.resolve_touch_scroll_target(rem_pos);
                let (origin_hit, overlay_barrier): (Option<NodeId>, Option<NodeId>) =
                    self.get_scene().with_read(
                        |tree: &SceneTree| {
                            let height_val: Option<NodeId> =
                                self.get_layout_engine().hit_test(tree, rem_pos);
                            let target_node_id: Option<NodeId> =
                                GestureArena::find_overlay_barrier(tree, height_val);
                            (height_val, target_node_id)
                        },
                        (None, None),
                    );
                let now_ms: u64 = self.get_context().elapsed_ms();
                self.get_mut_gesture_arena().begin_primary(
                    rem_id,
                    PointerDevice::Touch,
                    rem_pos,
                    now_ms,
                    false,
                );
                self.get_mut_gesture_arena().set_suppress_click(true);
                self.get_mut_gesture_arena().bind_targets(
                    origin_hit,
                    locked,
                    None,
                    None,
                    overlay_barrier,
                    false,
                );
                self.set_touch_drag_pointer_id(Some(rem_id));
                self.set_touch_drag_origin(Some(rem_pos));
                self.set_touch_drag_last(Some(rem_pos));
                self.set_touch_dragging(false);
                self.set_touch_drag_travel(0.0);
                self.set_touch_scroll_axis(0);
                self.set_touch_vel_accum_delta(Point::default());
                self.clear_touch_vel_samples();
                self.set_touch_vel_idle_secs(0.0);
                self.set_scroll_velocity(Point::default());
                self.set_scroll_fling_pos(rem_pos);
                self.set_touch_scroll_target(locked);
            }
        }
    }

    /// Resolves the innermost scrollable or scroll-isolating node under `pos`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    /// - `Point` - Logical pointer coordinates.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Locked scroll or isolation target under `pos`.
    #[must_use]
    fn resolve_touch_scroll_target(&self, pos: Point) -> Option<NodeId> {
        self.get_scene().with_read(
            |tree: &SceneTree| {
                let mut cursor: Option<NodeId> = self.get_layout_engine().hit_test(tree, pos);
                while let Some(aid) = cursor {
                    if let Some(node) = tree.get_node(aid) {
                        if node.layout_ref().get_overflow() == Overflow::Scroll {
                            return Some(aid);
                        }
                        if node.style_ref().get_paint().get_stop_scroll_propagation()
                            || matches!(node.get_kind(), NodeKind::Portal)
                            || node.layout_ref().get_position() == Position::Fixed
                        {
                            return Some(aid);
                        }
                        cursor = node.parent_id();
                    } else {
                        break;
                    }
                }
                None
            },
            None,
        )
    }

    /// Resets the stack-allocated touch velocity sample ring buffer in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    #[inline(always)]
    fn clear_touch_vel_samples(&mut self) {
        self.set_touch_vel_head(0);
        self.set_touch_vel_len(0);
    }

    /// Reads the `logical_idx`-th live sample (oldest first) from `touch_vel_ring`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    /// - `usize` - Zero-based logical sample index in `0..touch_vel_len`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Sample tuple `(dt_secs, dx, dy)`.
    #[must_use]
    #[inline(always)]
    fn touch_vel_sample_at(&self, logical_idx: usize) -> (f32, f32, f32) {
        let Self {
            touch_vel_ring,
            touch_vel_head,
            ..
        } = self;
        touch_vel_ring[(*touch_vel_head + logical_idx) & 7]
    }

    /// Appends a frame velocity sample into `touch_vel_ring` and evicts aged samples in O(1) without shifting memory.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `(f32, f32, f32)` - Sample tuple `(dt_secs, dx, dy)`.
    fn push_touch_vel_sample(&mut self, sample: (f32, f32, f32)) {
        let Self {
            touch_vel_ring,
            touch_vel_head,
            touch_vel_len,
            ..
        } = self;
        if *touch_vel_len < 8 {
            let slot: usize = (*touch_vel_head + *touch_vel_len) & 7;
            touch_vel_ring[slot] = sample;
            *touch_vel_len += 1;
        } else {
            let slot: usize = *touch_vel_head;
            touch_vel_ring[slot] = sample;
            *touch_vel_head = (*touch_vel_head + 1) & 7;
        }
        let mut total_dt: f32 = 0.0;
        for item_index in 0..*touch_vel_len {
            total_dt += touch_vel_ring[(*touch_vel_head + item_index) & 7].0;
        }
        while *touch_vel_len > 2 && total_dt > 0.11 {
            let oldest: (f32, f32, f32) = touch_vel_ring[*touch_vel_head];
            total_dt -= oldest.0;
            *touch_vel_head = (*touch_vel_head + 1) & 7;
            *touch_vel_len -= 1;
        }
    }

    /// Projects a raw touch scroll delta onto the active gesture-locked scroll axis.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    /// - `f32` - Raw horizontal scroll delta.
    /// - `f32` - Raw vertical scroll delta.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Axis-filtered scroll delta `(scroll_dx, scroll_dy)`.
    #[must_use]
    fn project_touch_scroll_delta(&self, raw_dx: f32, raw_dy: f32) -> (f32, f32) {
        match self.get_touch_scroll_axis() {
            1 => (0.0, raw_dy),
            2 => (raw_dx, 0.0),
            _ => (raw_dx, raw_dy),
        }
    }

    /// Computes a clean, reversal-free inertial release velocity from recent touch-pan samples and pending in-frame displacement.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    /// - `Point` - Unsampled displacement accumulated since the last frame tick.
    ///
    /// # Returns
    ///
    /// - `Point` - Reversal-safe release velocity in logical pixels per second.
    #[must_use]
    fn compute_touch_release_velocity(&self, pending_accum: Point) -> Point {
        if self.get_touch_vel_idle_secs() >= 0.075 {
            return Point::default();
        }
        let sample_len: usize = self.get_touch_vel_len();
        let mut trimmed_len: usize = sample_len;
        let mut tail_dt: f32 = 0.0;
        while trimmed_len > 1 && tail_dt < 0.028 {
            let (sample_dt, sample_dx, sample_dy): (f32, f32, f32) =
                self.touch_vel_sample_at(trimmed_len - 1);
            let prev_sample: (f32, f32, f32) = self.touch_vel_sample_at(trimmed_len - 2);
            let micro_rev_x: bool = prev_sample.1.abs() >= 4.0
                && sample_dx.abs() > 0.01
                && sample_dx.signum() != prev_sample.1.signum()
                && sample_dx.abs() < 12.0;
            let micro_rev_y: bool = prev_sample.2.abs() >= 4.0
                && sample_dy.abs() > 0.01
                && sample_dy.signum() != prev_sample.2.signum()
                && sample_dy.abs() < 12.0;
            let zero_lift: bool =
                sample_dx.hypot(sample_dy) <= 0.2 && prev_sample.1.hypot(prev_sample.2) > 0.2;
            let trim_tail: bool = micro_rev_x || micro_rev_y;
            if trim_tail || zero_lift {
                trimmed_len -= 1;
                tail_dt += sample_dt;
            } else {
                break;
            }
        }
        let mut lead_dx: f32 = 0.0;
        let mut lead_dy: f32 = 0.0;
        for idx in (0..trimmed_len).rev() {
            let (_, sample_dx, sample_dy): (f32, f32, f32) = self.touch_vel_sample_at(idx);
            if lead_dx.abs() < 1.5 && sample_dx.abs() >= 1.5 {
                lead_dx = sample_dx;
            }
            if lead_dy.abs() < 1.5 && sample_dy.abs() >= 1.5 {
                lead_dy = sample_dy;
            }
            if lead_dx.abs() >= 1.5 || lead_dy.abs() >= 1.5 {
                break;
            }
        }
        if lead_dx.abs() < 1.5 && lead_dy.abs() < 1.5 {
            lead_dx = pending_accum.get_x();
            lead_dy = pending_accum.get_y();
        }
        let mut weighted_dx: f32 = 0.0;
        let mut weighted_dy: f32 = 0.0;
        let mut weighted_dt: f32 = 0.0;
        let mut raw_window_dt: f32 = 0.0;
        let mut sample_weight: f32 = 1.0;
        let valid_pend_x: f32 = if lead_dx.abs() >= 3.0
            && pending_accum.get_x().abs() > 0.01
            && pending_accum.get_x().signum() != lead_dx.signum()
            && pending_accum.get_x().abs() < 12.0
        {
            0.0
        } else {
            pending_accum.get_x()
        };
        let valid_pend_y: f32 = if lead_dy.abs() >= 3.0
            && pending_accum.get_y().abs() > 0.01
            && pending_accum.get_y().signum() != lead_dy.signum()
            && pending_accum.get_y().abs() < 12.0
        {
            0.0
        } else {
            pending_accum.get_y()
        };
        if valid_pend_x.hypot(valid_pend_y) > 0.25 {
            let raw_clock_dt: f32 = self.get_frame_clock().get_delta_secs();
            let nominal_dt: f32 =
                (1.0 / self.display_refresh_rate_hz().max(30.0)).clamp(0.004, 0.020);
            let dt_est: f32 = if raw_clock_dt > 0.0015 {
                raw_clock_dt.clamp(0.004, 0.020)
            } else {
                nominal_dt
            };
            weighted_dx += valid_pend_x;
            weighted_dy += valid_pend_y;
            weighted_dt += dt_est;
            raw_window_dt += dt_est;
            sample_weight *= 0.76;
        }
        for idx in (0..trimmed_len).rev() {
            if raw_window_dt >= 0.080 {
                break;
            }
            let (sample_dt, sample_dx, sample_dy): (f32, f32, f32) = self.touch_vel_sample_at(idx);
            let reversed_x: bool = lead_dx.abs() >= 2.5
                && sample_dx.abs() >= 3.0
                && sample_dx.signum() != lead_dx.signum();
            let reversed_y: bool = lead_dy.abs() >= 2.5
                && sample_dy.abs() >= 3.0
                && sample_dy.signum() != lead_dy.signum();
            if reversed_x || reversed_y {
                break;
            }
            let clamped_dt: f32 = sample_dt.clamp(RUNNER_MIN_FRAME_DT_SECS, 0.034);
            weighted_dx += sample_dx * sample_weight;
            weighted_dy += sample_dy * sample_weight;
            weighted_dt += clamped_dt * sample_weight;
            raw_window_dt += clamped_dt;
            sample_weight *= 0.76;
        }
        if weighted_dt <= 0.0015 {
            return Point::default();
        }
        let mut vel_x: f32 = (weighted_dx / weighted_dt).clamp(-4400.0, 4400.0);
        let mut vel_y: f32 = (weighted_dy / weighted_dt).clamp(-4400.0, 4400.0);
        if lead_dx.abs() >= 3.0 && vel_x.signum() != lead_dx.signum() {
            vel_x = 0.0;
        }
        if lead_dy.abs() >= 3.0 && vel_y.signum() != lead_dy.signum() {
            vel_y = 0.0;
        }
        let (axis_vx, axis_vy): (f32, f32) = self.project_touch_scroll_delta(vel_x, vel_y);
        let speed: f32 = axis_vx.hypot(axis_vy);
        if speed < TOUCH_MIN_FLING_SPEED_DP_S {
            Point::default()
        } else {
            Point::new(axis_vx, axis_vy)
        }
    }

    /// Clears the monotonic 4-sample input timestamp resampling ring when a drag or scroll sequence ends.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    fn clear_input_resample_ring(&mut self) {
        self.set_input_resample_head(0);
        self.set_input_resample_len(0);
    }

    /// Appends one monotonic `(timestamp_ns, x, y)` sample into the 4-sample resampling ring buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `u64` - Monotonic input timestamp in nanoseconds.
    /// - `f32` - X coordinate or scroll delta component.
    /// - `f32` - Y coordinate or scroll delta component.
    fn record_input_sample(&mut self, ts_ns: u64, pos_x: f32, pos_y: f32) {
        let len: usize = self.get_input_resample_len();
        let head: usize = self.get_input_resample_head();
        let mut mono_ts: u64 = ts_ns.max(1);
        if len > 0 {
            let prev_idx: usize = (head + 3) & 3;
            let prev_ts: u64 = {
                let Self {
                    input_resample_ring,
                    ..
                } = self;
                input_resample_ring[prev_idx].0
            };
            if mono_ts <= prev_ts {
                mono_ts = prev_ts.saturating_add(1);
            }
        }
        {
            let Self {
                input_resample_ring,
                ..
            } = self;
            input_resample_ring[head] = (mono_ts, pos_x, pos_y);
        }
        self.set_input_resample_head((head + 1) & 3);
        self.set_input_resample_len((len + 1).min(4));
    }

    /// Resamples the monotonic 4-sample input history toward `target_present_ns` with extrapolation clamped to `<= 0.5 * display_period_ns`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    /// - `u64` - Target presentation timestamp in nanoseconds.
    /// - `u64` - Active display refresh period in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `Option<Point>` - Resampled `(x, y)` value when at least two valid monotonic samples exist.
    #[must_use]
    fn resample_input_toward(
        &self,
        target_present_ns: u64,
        display_period_ns: u64,
    ) -> Option<Point> {
        let len: usize = self.get_input_resample_len();
        if len < 2 {
            return None;
        }
        let head: usize = self.get_input_resample_head();
        let idx1: usize = (head + 3) & 3;
        let idx0: usize = (head + 2) & 3;
        let (t0, x0, y0): (u64, f32, f32) = {
            let Self {
                input_resample_ring,
                ..
            } = self;
            input_resample_ring[idx0]
        };
        let (t1, x1, y1): (u64, f32, f32) = {
            let Self {
                input_resample_ring,
                ..
            } = self;
            input_resample_ring[idx1]
        };
        let dt_ns: u64 = t1.saturating_sub(t0);
        if dt_ns == 0 || dt_ns > 50_000_000 {
            return Some(Point::new(x1, y1));
        }
        let max_extrap: u64 = (display_period_ns / 2).max(1);
        let clamped_target: u64 = target_present_ns.min(t1.saturating_add(max_extrap));
        if clamped_target <= t1 {
            let alpha: f32 = ((clamped_target.saturating_sub(t0)) as f32) / (dt_ns as f32);
            return Some(Point::new(x0 + (x1 - x0) * alpha, y0 + (y1 - y0) * alpha));
        }
        let extra_ns: u64 = clamped_target.saturating_sub(t1);
        let factor: f32 = ((extra_ns as f32) / (dt_ns as f32)).clamp(0.0, 0.5);
        let next_x: f32 = if x1.abs() <= x0.abs() || x0 * x1 <= 0.0 {
            x1
        } else {
            x1 + (x1 - x0) * factor
        };
        let next_y: f32 = if y1.abs() <= y0.abs() || y0 * y1 <= 0.0 {
            y1
        } else {
            y1 + (y1 - y0) * factor
        };
        Some(Point::new(next_x, next_y))
    }

    /// Invokes queued UI event handlers from the reusable `frame_arena.callbacks` buffer without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    fn invoke_reused_callbacks(&mut self) {
        let mut callbacks: Vec<(EventHandler, Event)> = {
            let Self { frame_arena, .. } = self;
            take(&mut frame_arena.callbacks)
        };
        if !callbacks.is_empty() {
            let has_boundaries: bool = self.get_scene().has_error_boundaries();
            let ctx: Context = self.get_context().clone();
            with_context(ctx, || {
                for (handler, event) in callbacks.drain(..) {
                    self.invoke_single_callback(has_boundaries, handler, &event);
                }
            });
        }
        let Self { frame_arena, .. } = self;
        if frame_arena.callbacks.capacity() < callbacks.capacity() {
            frame_arena.callbacks = callbacks;
        }
    }

    /// Samples touch drag displacement once per frame into a timestamped window to prevent jitter and backward fling reversals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `f32` - Elapsed frame delta in seconds.
    fn sample_touch_drag_velocity(&mut self, dt_secs: f32) {
        if !self.get_touch_dragging() || !dt_secs.is_finite() || dt_secs <= RUNNER_MIN_FRAME_DT_SECS
        {
            return;
        }
        let accum: Point = self.get_touch_vel_accum_delta();
        self.set_touch_vel_accum_delta(Point::default());
        let safe_dt: f32 = dt_secs.clamp(RUNNER_MIN_FRAME_DT_SECS, 0.05);
        let dist: f32 = accum.get_x().hypot(accum.get_y());
        if dist > 0.2 {
            self.set_touch_vel_idle_secs(0.0);
        } else {
            let idle: f32 = self.get_touch_vel_idle_secs() + safe_dt;
            self.set_touch_vel_idle_secs(idle);
        }
        self.push_touch_vel_sample((safe_dt, accum.get_x(), accum.get_y()));
    }

    /// Advances one axis of critically-damped smooth scroll interpolation without overshoot.
    ///
    /// # Arguments
    ///
    /// - `f32` - Remaining scroll delta on this axis in logical pixels.
    /// - `f32` - Current scroll velocity on this axis in logical pixels per second.
    /// - `f32` - Clamped integration timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Tuple of `(step_delta, next_velocity)`.
    fn advance_smooth_scroll_axis(remaining: f32, velocity: f32, dt_secs: f32) -> (f32, f32) {
        if !remaining.is_finite() || !dt_secs.is_finite() || remaining.abs() <= 1.0e-5 {
            return (0.0, 0.0);
        }
        let safe_vel: f32 = if velocity.is_finite() { velocity } else { 0.0 };
        let omega: f32 = SMOOTH_SCROLL_SPRING_OMEGA;
        let same_dir_vel: f32 = if remaining * safe_vel > 0.0 {
            let max_v: f32 = omega * remaining.abs();
            safe_clamp_f32(safe_vel, -max_v, max_v)
        } else {
            0.0
        };
        let decay: f32 = (-omega * dt_secs).exp();
        let coeff: f32 = omega * remaining - same_dir_vel;
        let next_remaining: f32 = (remaining + coeff * dt_secs) * decay;
        let clamped_next: f32 = if remaining > 0.0 {
            safe_clamp_f32(next_remaining, 0.0, remaining)
        } else {
            safe_clamp_f32(next_remaining, remaining, 0.0)
        };
        let step: f32 = remaining - clamped_next;
        let next_vel: f32 = (same_dir_vel + omega * coeff * dt_secs) * decay;
        (step, next_vel)
    }

    /// Accumulates a discrete scroll delta into the critically-damped smooth-scroll queue while preserving same-direction momentum.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Point` - Logical scroll delta `(dx, dy)` to enqueue.
    /// - `Point` - Logical pointer anchor coordinate for scroll target resolution.
    /// - `Option<NodeId>` - Optional locked scroll container target.
    /// - `f32` - Per-axis maximum pending backlog magnitude in logical pixels.
    fn enqueue_smooth_scroll(
        &mut self,
        delta: Point,
        pos: Point,
        locked: Option<NodeId>,
        max_pending: f32,
    ) {
        let cur_pending: Point = self.get_smooth_scroll_pending();
        let cur_vel: Point = self.get_smooth_scroll_velocity();
        let (base_x, keep_vx): (f32, f32) = if cur_pending.get_x() * delta.get_x() < 0.0 {
            (0.0, 0.0)
        } else {
            (cur_pending.get_x(), cur_vel.get_x())
        };
        let (base_y, keep_vy): (f32, f32) = if cur_pending.get_y() * delta.get_y() < 0.0 {
            (0.0, 0.0)
        } else {
            (cur_pending.get_y(), cur_vel.get_y())
        };
        let safe_max_pending: f32 = if max_pending.is_finite() {
            max_pending
        } else {
            SMOOTH_SCROLL_MAX_PENDING_DP
        };
        let limit: f32 = safe_max_pending.max(SMOOTH_SCROLL_MAX_PENDING_DP);
        let dx: f32 = if delta.get_x().is_finite() {
            delta.get_x()
        } else {
            0.0
        };
        let dy: f32 = if delta.get_y().is_finite() {
            delta.get_y()
        } else {
            0.0
        };
        let next_x: f32 = safe_clamp_f32(base_x + dx, -limit, limit);
        let next_y: f32 = safe_clamp_f32(base_y + dy, -limit, limit);
        self.set_smooth_scroll_pending(Point::new(next_x, next_y));
        self.set_smooth_scroll_velocity(Point::new(keep_vx, keep_vy));
        self.set_smooth_scroll_pos(pos);
        self.set_smooth_scroll_target(locked);
    }

    /// Advances frame-rate-independent critically-damped interpolation for discrete wheel, scrollbar track-click, and keyboard scrolling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `f32` - Elapsed frame delta in seconds.
    fn tick_smooth_scroll(&mut self, dt_secs: f32) {
        if take_cancel_scroll_inertia_request() {
            self.clear_scroll_momentum();
            return;
        }
        let pending: Point = self.get_smooth_scroll_pending();
        let mag: f32 = pending.get_x().hypot(pending.get_y());
        if mag <= 0.0 {
            if self.get_smooth_scroll_velocity() != Point::default() {
                self.set_smooth_scroll_velocity(Point::default());
            }
            return;
        }
        let locked: Option<NodeId> = {
            let Self {
                smooth_scroll_target,
                ..
            } = self;
            *smooth_scroll_target
        };
        if let Some(tid) = locked {
            let target_interactive: bool = self
                .get_scene()
                .with_read(|tree: &SceneTree| tree.is_node_interactive(tid), false);
            if !target_interactive {
                self.set_smooth_scroll_pending(Point::default());
                self.set_smooth_scroll_velocity(Point::default());
                self.set_smooth_scroll_target(None);
                return;
            }
        }
        if mag <= SMOOTH_SCROLL_SETTLE_EPS {
            let target_pos: Point = self.get_smooth_scroll_pos();
            let _: ScrollDispatchOutcome =
                self.handle_scroll_on_target(pending, locked, target_pos, false);
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            return;
        }
        if !dt_secs.is_finite() || dt_secs <= RUNNER_MIN_FRAME_DT_SECS {
            return;
        }
        let nominal_dt: f32 = 1.0 / self.display_refresh_rate_hz().max(30.0);
        let effective_dt: f32 = safe_clamp_f32(
            dt_secs,
            RUNNER_MIN_FRAME_DT_SECS,
            (nominal_dt * 1.5).min(SMOOTH_SCROLL_MAX_DT_SECS),
        );
        let vel: Point = self.get_smooth_scroll_velocity();
        let (step_dx, next_vx): (f32, f32) =
            Self::advance_smooth_scroll_axis(pending.get_x(), vel.get_x(), effective_dt);
        let (step_dy, next_vy): (f32, f32) =
            Self::advance_smooth_scroll_axis(pending.get_y(), vel.get_y(), effective_dt);
        let next_rem_x: f32 = pending.get_x() - step_dx;
        let next_rem_y: f32 = pending.get_y() - step_dy;
        let mut settles_now: bool = next_rem_x.hypot(next_rem_y) <= SMOOTH_SCROLL_SETTLE_EPS;
        let (mut eff_dx, mut eff_dy): (f32, f32) = if settles_now {
            (pending.get_x(), pending.get_y())
        } else {
            (
                if step_dx.abs() > SCROLL_DELTA_EPS {
                    step_dx
                } else {
                    0.0
                },
                if step_dy.abs() > SCROLL_DELTA_EPS {
                    step_dy
                } else {
                    0.0
                },
            )
        };
        if eff_dx == 0.0 && eff_dy == 0.0 {
            let had_velocity: bool = vel.get_x().hypot(vel.get_y()) > 0.0;
            if !had_velocity {
                self.set_smooth_scroll_velocity(Point::new(next_vx, next_vy));
                return;
            }
            let min_progress: f32 = (SCROLL_DELTA_EPS * 2.0).min(mag);
            let scale: f32 = min_progress / mag;
            eff_dx = pending.get_x() * scale;
            eff_dy = pending.get_y() * scale;
            let rem_after_min: f32 = (pending.get_x() - eff_dx).hypot(pending.get_y() - eff_dy);
            if rem_after_min <= SMOOTH_SCROLL_SETTLE_EPS {
                eff_dx = pending.get_x();
                eff_dy = pending.get_y();
                settles_now = true;
            }
        }
        let target_pos: Point = self.get_smooth_scroll_pos();
        let outcome: ScrollDispatchOutcome =
            self.handle_scroll_on_target(Point::new(eff_dx, eff_dy), locked, target_pos, false);
        let has_step: bool = eff_dx != 0.0 || eff_dy != 0.0;
        if settles_now || (!outcome.get_moved() && has_step) {
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
        } else if !outcome.get_moved() {
            self.set_smooth_scroll_velocity(Point::new(next_vx, next_vy));
        } else {
            if let Some(next_target) = outcome.active_target()
                && Some(next_target) != locked
            {
                self.set_smooth_scroll_target(Some(next_target));
            }
            self.set_smooth_scroll_pending(Point::new(
                pending.get_x() - eff_dx,
                pending.get_y() - eff_dy,
            ));
            self.set_smooth_scroll_velocity(Point::new(next_vx, next_vy));
        }
    }

    /// Applies exact frame-rate-independent exponential friction decay for touch inertial fling scrolling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `f32` - Elapsed frame delta in seconds.
    fn tick_scroll_inertia(&mut self, dt_secs: f32) {
        if take_cancel_scroll_inertia_request() {
            self.clear_scroll_momentum();
            return;
        }
        if self.get_touch_dragging() {
            return;
        }
        let vel: Point = self.get_scroll_velocity();
        let speed: f32 = vel.get_x().hypot(vel.get_y());
        if speed < 0.35 {
            if speed > 0.0 {
                self.set_scroll_velocity(Point::default());
                self.set_touch_scroll_target(None);
            }
            return;
        }
        let locked_target: Option<NodeId> = {
            let Self {
                touch_scroll_target,
                ..
            } = self;
            *touch_scroll_target
        };
        if let Some(tid) = locked_target {
            let target_interactive: bool = self
                .get_scene()
                .with_read(|tree: &SceneTree| tree.is_node_interactive(tid), false);
            if !target_interactive {
                self.set_scroll_velocity(Point::default());
                self.set_touch_scroll_target(None);
                return;
            }
        }
        if !dt_secs.is_finite() || dt_secs <= RUNNER_MIN_FRAME_DT_SECS {
            return;
        }
        let nominal_dt: f32 = 1.0 / self.display_refresh_rate_hz().max(30.0);
        let effective_dt: f32 =
            dt_secs.clamp(RUNNER_MIN_FRAME_DT_SECS, (nominal_dt * 1.85).min(0.032));
        let drag_k: f32 = SCROLL_INERTIA_DECAY_RATE;
        let decay: f32 = (-drag_k * effective_dt).exp();
        let integral_scale: f32 = (1.0 - decay) / drag_k;
        let dx: f32 = vel.get_x() * integral_scale;
        let dy: f32 = vel.get_y() * integral_scale;
        let step_mag: f32 = dx.hypot(dy);
        if self.get_last_pointer_device() != PointerDevice::Mouse || locked_target.is_some() {
            self.set_last_touch_event_ns(self.get_monotonic_clock_ns().max(1));
        }
        let fling_pos: Point = self.get_scroll_fling_pos();
        let outcome: ScrollDispatchOutcome =
            self.handle_scroll_on_target(Point::new(dx, dy), locked_target, fling_pos, false);
        let next_vx: f32 = vel.get_x() * decay;
        let next_vy: f32 = vel.get_y() * decay;
        let hit_boundary: bool = step_mag > SCROLL_DELTA_EPS && !outcome.get_moved();
        if hit_boundary || next_vx.hypot(next_vy) < 0.35 {
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
        } else {
            if let Some(next_target) = outcome.active_target()
                && Some(next_target) != locked_target
            {
                self.set_touch_scroll_target(Some(next_target));
            }
            self.set_scroll_velocity(Point::new(next_vx, next_vy));
        }
    }

    /// Returns `true` when visible portal `nid` samples or blends against pixels underneath it and requires backdrop effect damage tracking.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Portal node handle.
    /// - `&SceneNode` - Live portal scene node reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` for fully-opaque unrounded non-blurred portals whose pixels are independent of underlying content.
    #[must_use]
    fn portal_needs_backdrop_damage(tree: &SceneTree, nid: NodeId, node: &SceneNode) -> bool {
        let eff_opacity: f32 = tree.node_effective_opacity(nid);
        if eff_opacity <= 0.001 {
            return false;
        }
        if tree.backdrop_blur_radius(nid) > 0.0 {
            return true;
        }
        let paint: &PaintStyle = node.style_ref().paint_ref();
        let opaque_rect: bool = eff_opacity >= 0.999
            && paint.get_radius().max_radius() <= 0.25
            && paint
                .background_color()
                .is_some_and(|bg: Color| bg.get_alpha() == 255);
        !opaque_rect
    }

    /// Returns `true` when `nid` is a visible non-barrier scroll container that overflows along the requested axis.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate node handle.
    /// - `bool` - `true` to test horizontal overflow (`max_x`), `false` for vertical (`max_y`).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `nid` is an active scrollable container along the requested axis.
    #[must_use]
    fn node_has_scroll_axis(tree: &SceneTree, nid: NodeId, want_x: bool) -> bool {
        tree.is_node_visible(nid)
            && tree.get_node(nid).is_some_and(|scene_node: &SceneNode| {
                if is_overlay_scroll_barrier(scene_node) {
                    return false;
                }
                let metrics: ScrollAxisMetrics = node_scroll_metrics(scene_node);
                metrics.get_is_scroll_box()
                    && if want_x {
                        metrics.get_max_x() > SCROLL_OVERFLOW_EPS
                    } else {
                        metrics.get_max_y() > SCROLL_OVERFLOW_EPS
                    }
            })
    }

    /// Returns `true` when `node_id` or one of its visible direct children scrolls along the requested axis without crossing an overlay barrier.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate descendant container handle.
    /// - `bool` - `true` to test horizontal overflow (`max_x`), `false` for vertical (`max_y`).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a matching scrollable descendant exists within depth 2.
    #[must_use]
    fn node_or_child_has_scroll_axis(tree: &SceneTree, node_id: NodeId, want_x: bool) -> bool {
        if Self::node_has_scroll_axis(tree, node_id, want_x) {
            return true;
        }
        tree.children_iter(node_id)
            .any(|cid: NodeId| Self::node_has_scroll_axis(tree, cid, want_x))
    }

    /// Resolves the inner horizontal `ScrollView` partner when `parent_v` is a single-child vertical scroll container hosting a split-axis V+H layout (such as `EuvCodeBlock`).
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate vertical-only scroll container handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Inner horizontal-only scroll container handle when `parent_v` forms a split-axis V+H pair.
    #[must_use]
    fn find_split_axis_horizontal_partner(tree: &SceneTree, parent_v: NodeId) -> Option<NodeId> {
        let parent_node: &SceneNode = tree.get_node(parent_v)?;
        let parent_metrics: ScrollAxisMetrics = node_scroll_metrics(parent_node);
        if !parent_metrics.get_is_scroll_box()
            || parent_metrics.get_max_y() <= SCROLL_OVERFLOW_EPS
            || parent_metrics.get_max_x() > SCROLL_OVERFLOW_EPS
            || tree.child_count(parent_v) != 1
        {
            return None;
        }
        let child_id: NodeId = tree.children_iter(parent_v).next()?;
        if !tree.is_node_visible(child_id) {
            return None;
        }
        let child: &SceneNode = tree.get_node(child_id)?;
        if child.style_ref().paint_ref().get_pointer_events() == PointerEvents::None
            || is_overlay_scroll_barrier(child)
        {
            return None;
        }
        let cmetrics: ScrollAxisMetrics = node_scroll_metrics(child);
        if cmetrics.get_is_scroll_box() {
            return (cmetrics.get_max_x() > SCROLL_OVERFLOW_EPS
                && cmetrics.get_max_y() <= SCROLL_OVERFLOW_EPS)
                .then_some(child_id);
        }
        if !matches!(
            child.style_ref().layout_ref().get_flex_direction(),
            FlexDirection::Row | FlexDirection::RowReverse
        ) {
            return None;
        }
        for grand_id in tree.children_iter(child_id) {
            if !tree.is_node_visible(grand_id) {
                continue;
            }
            let Some(grand) = tree.get_node(grand_id) else {
                continue;
            };
            if grand.style_ref().paint_ref().get_pointer_events() == PointerEvents::None
                || is_overlay_scroll_barrier(grand)
            {
                continue;
            }
            let gmetrics: ScrollAxisMetrics = node_scroll_metrics(grand);
            if gmetrics.get_is_scroll_box()
                && gmetrics.get_max_x() > SCROLL_OVERFLOW_EPS
                && gmetrics.get_max_y() <= SCROLL_OVERFLOW_EPS
            {
                return Some(grand_id);
            }
            if !gmetrics.get_is_scroll_box()
                && matches!(
                    grand.style_ref().layout_ref().get_flex_direction(),
                    FlexDirection::Row | FlexDirection::RowReverse
                )
            {
                for leaf_id in tree.children_iter(grand_id) {
                    if !tree.is_node_visible(leaf_id) {
                        continue;
                    }
                    let Some(leaf) = tree.get_node(leaf_id) else {
                        continue;
                    };
                    if leaf.style_ref().paint_ref().get_pointer_events() == PointerEvents::None
                        || is_overlay_scroll_barrier(leaf)
                    {
                        continue;
                    }
                    let lmetrics: ScrollAxisMetrics = node_scroll_metrics(leaf);
                    if lmetrics.get_is_scroll_box()
                        && lmetrics.get_max_x() > SCROLL_OVERFLOW_EPS
                        && lmetrics.get_max_y() <= SCROLL_OVERFLOW_EPS
                    {
                        return Some(leaf_id);
                    }
                }
            }
        }
        None
    }

    /// Resolves the enclosing vertical `ScrollView` partner when `child_h` is an inner horizontal-only scroll container inside a split-axis V+H layout.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate horizontal-only scroll container handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Enclosing single-child vertical scroll container handle when `child_h` forms a split-axis V+H pair.
    #[must_use]
    fn find_split_axis_vertical_partner(tree: &SceneTree, child_h: NodeId) -> Option<NodeId> {
        let child_node: &SceneNode = tree.get_node(child_h)?;
        if is_overlay_scroll_barrier(child_node) {
            return None;
        }
        let child_metrics: ScrollAxisMetrics = node_scroll_metrics(child_node);
        if !child_metrics.get_is_scroll_box()
            || child_metrics.get_max_x() <= SCROLL_OVERFLOW_EPS
            || child_metrics.get_max_y() > SCROLL_OVERFLOW_EPS
        {
            return None;
        }
        let mut cursor: Option<NodeId> = child_node.parent_id();
        for depth in 0..3_usize {
            let pid: NodeId = cursor?;
            let pnode: &SceneNode = tree.get_node(pid)?;
            let pmetrics: ScrollAxisMetrics = node_scroll_metrics(pnode);
            if pmetrics.get_is_scroll_box() {
                return (pmetrics.get_max_y() > SCROLL_OVERFLOW_EPS
                    && pmetrics.get_max_x() <= SCROLL_OVERFLOW_EPS
                    && tree.child_count(pid) == 1)
                    .then_some(pid);
            }
            if depth == 2
                || is_overlay_scroll_barrier(pnode)
                || !matches!(
                    pnode.style_ref().layout_ref().get_flex_direction(),
                    FlexDirection::Row | FlexDirection::RowReverse
                )
            {
                return None;
            }
            cursor = pnode.parent_id();
        }
        None
    }

    /// Returns `true` when `scroll_node` supports simultaneous 2D touch or stylus panning, either inside an overlay barrier or on a non-fullscreen 2D / split-axis V+H container.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Active scroll container handle.
    /// - `Option<NodeId>` - Active Tier 0 overlay barrier handle, if any.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether both axes should be dispatched together during touch or stylus drags.
    #[must_use]
    fn scroll_target_supports_2d(
        tree: &SceneTree,
        scroll_node: NodeId,
        overlay_barrier: Option<NodeId>,
    ) -> bool {
        if let Some(barrier_id) = overlay_barrier {
            let mut has_x: bool = false;
            let mut has_y: bool = false;
            let mut cursor: Option<NodeId> = Some(scroll_node);
            while let Some(nid) = cursor {
                let Some(node) = tree.get_node(nid) else {
                    break;
                };
                let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
                if metrics.get_is_scroll_box() {
                    has_x |= metrics.get_max_x() > SCROLL_OVERFLOW_EPS;
                    has_y |= metrics.get_max_y() > SCROLL_OVERFLOW_EPS;
                    if has_x && has_y {
                        return true;
                    }
                }
                if nid == barrier_id || is_overlay_scroll_barrier(node) {
                    break;
                }
                cursor = node.parent_id();
            }
            if !has_x && !has_y {
                return false;
            }
            let want_x: bool = !has_x;
            return tree
                .children_iter(scroll_node)
                .any(|cid: NodeId| Self::node_or_child_has_scroll_axis(tree, cid, want_x));
        }
        let Some(node) = tree.get_node(scroll_node) else {
            return false;
        };
        let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
        if !metrics.get_is_scroll_box() {
            return false;
        }
        let has_x: bool = metrics.get_max_x() > SCROLL_OVERFLOW_EPS;
        let has_y: bool = metrics.get_max_y() > SCROLL_OVERFLOW_EPS;
        if has_x && has_y {
            return true;
        }
        if has_y && !has_x {
            return Self::find_split_axis_horizontal_partner(tree, scroll_node).is_some();
        }
        if has_x && !has_y {
            return Self::find_split_axis_vertical_partner(tree, scroll_node).is_some();
        }
        false
    }

    /// Resolves the deepest split-axis starting scroll target so a 2D overlay drag can scroll an inner horizontal `ScrollView` and chain vertical delta up to `vertical_target` in one pass.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Live starting hit node inside the overlay.
    /// - `NodeId` - Active vertical scroll target.
    /// - `f32` - Horizontal scroll delta to dispatch alongside vertical drag.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Inner horizontal scroll target descending from `vertical_target` when available, otherwise `vertical_target`.
    #[must_use]
    fn resolve_split_2d_vertical_start(
        tree: &SceneTree,
        live_start: Option<NodeId>,
        vertical_target: NodeId,
        dx: f32,
    ) -> NodeId {
        if dx.abs() <= SCROLL_DELTA_EPS {
            return vertical_target;
        }
        let target_has_x: bool = tree
            .get_node(vertical_target)
            .is_some_and(|node: &SceneNode| {
                node_scroll_metrics(node).get_max_x() > SCROLL_OVERFLOW_EPS
            });
        if target_has_x {
            return vertical_target;
        }
        find_scroll_chain_target(tree, live_start, Point::new(dx, 0.0))
            .filter(|&hid: &NodeId| Self::has_ancestor(tree, Some(hid), vertical_target))
            .unwrap_or(vertical_target)
    }

    /// Returns `true` when `target` is equal to `start` or an ancestor of `start` without allocating.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Starting leaf node.
    /// - `NodeId` - Ancestor node handle to match.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `target` lies on the ancestor chain of `start`.
    #[must_use]
    fn has_ancestor(tree: &SceneTree, start: Option<NodeId>, target: NodeId) -> bool {
        let mut cursor: Option<NodeId> = start;
        while let Some(id) = cursor {
            if id == target {
                return true;
            }
            cursor = tree.get_node(id).and_then(SceneNode::parent_id);
        }
        false
    }

    /// Returns `true` when `kind` is a touch-first mobile, tablet, wearable, or mini-container platform that never displays desktop scrollbars.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active host platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when scrollbars must be suppressed regardless of viewport dimensions.
    #[must_use]
    fn is_mobile_scrollbar_suppressed_platform(kind: PlatformKind) -> bool {
        kind.is_mobile_or_tablet() || kind.is_wearable() || kind.is_mini_container()
    }

    /// Returns `true` when the active platform and logical viewport dimensions permit painting and hit-testing desktop overlay scrollbars.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only on non-mobile platforms at desktop viewport sizes (`>= 900x540`).
    #[must_use]
    fn shows_desktop_scrollbars(&self) -> bool {
        !Self::is_mobile_scrollbar_suppressed_platform(self.platform_kind())
            && PaintPass::viewport_shows_desktop_scrollbars(self.get_window_state().logical_size())
    }

    /// Returns `true` only when hovering `node` produces an actual visual style or scrollbar thumb change.
    ///
    /// Passive `Overflow::Scroll` containers without overflow, `CursorIcon::Pointer`, and `Click`-only nodes
    /// without explicit `hover_paint()` never trigger redundant `DIRTY_PAINT` invalidations on mouse motion.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate hovered scene node.
    /// - `bool` - Whether desktop overlay scrollbars are visible for the active platform and viewport.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether entering or leaving `node` requires repainting `node`.
    #[must_use]
    fn node_has_visual_hover_change(node: &SceneNode, show_desktop_scrollbar: bool) -> bool {
        if node.hover_paint().is_some() {
            return true;
        }
        if show_desktop_scrollbar && node.layout_ref().get_overflow() == Overflow::Scroll {
            let computed_box: LayoutBox = node.get_layout_box();
            let view_h: f32 = computed_box.get_content_bounds().get_height().max(1.0);
            let view_w: f32 = computed_box.get_content_bounds().get_width().max(1.0);
            let total_h: f32 = match node.virtual_scroll_metrics() {
                Some((_, virtual_h)) => virtual_h,
                None => computed_box.get_content_size().get_height(),
            };
            let total_w: f32 = computed_box.get_content_size().get_width();
            let has_v_bar: bool = (total_h - view_h) > 1.0;
            let has_h_bar: bool =
                (total_w - view_w) > 1.0 && computed_box.get_bounds().get_width() > 24.0;
            if has_v_bar || has_h_bar {
                return true;
            }
        }
        false
    }

    /// Resolves the single innermost interactive leaf eligible for automatic hover tinting via `PaintPass::resolve_hover_tint_target`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Starting hovered leaf node.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Innermost interactive node that actually receives automatic hover tinting.
    #[must_use]
    fn resolve_hover_tint_target(tree: &SceneTree, start: Option<NodeId>) -> Option<NodeId> {
        PaintPass::resolve_hover_tint_target(tree, start)
    }

    /// Synchronizes hovered state across old and new ancestor chains, marking `DIRTY_PAINT` only for nodes whose pixels genuinely change.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active scene tree.
    /// - `Option<NodeId>` - Newly hovered leaf node (`None` clears all hover states).
    /// - `bool` - Whether desktop overlay scrollbars are visible for the active platform and viewport.
    /// - `&mut Vec<(EventHandler, Event)>` - Output enter/leave callback queue.
    fn sync_hover_chain(
        tree: &mut SceneTree,
        next_hit: Option<NodeId>,
        show_desktop_scrollbar: bool,
        out: &mut Vec<(EventHandler, Event)>,
    ) {
        let prev: Option<NodeId> = tree.get_focus().hovered_node();
        if prev == next_hit {
            return;
        }
        let prev_tint_target: Option<NodeId> = Self::resolve_hover_tint_target(tree, prev);
        let next_tint_target: Option<NodeId> = Self::resolve_hover_tint_target(tree, next_hit);
        let old_chain: AncestorChain = AncestorChain::from_tree(tree, prev);
        let new_chain: AncestorChain = AncestorChain::from_tree(tree, next_hit);
        for old_id in old_chain.as_slice().iter().copied() {
            if new_chain.contains(old_id) {
                continue;
            }
            let mut visual_hover: bool = false;
            if let Some(node) = tree.get_node_mut(old_id) {
                node.get_mut_interaction().set_hovered(false);
                visual_hover = Self::node_has_visual_hover_change(node, show_desktop_scrollbar);
                if let Some(height_val) = node.get_handlers().handler_for(&EventKind::PointerLeave)
                {
                    out.push((height_val, Event::new(old_id, EventKind::PointerLeave)));
                }
            }
            if visual_hover {
                tree.mark_dirty_paint_only(old_id, DIRTY_PAINT);
            }
        }
        tree.get_mut_focus().set_hovered(next_hit);
        for new_id in new_chain.as_slice().iter().copied() {
            if old_chain.contains(new_id) {
                continue;
            }
            let mut visual_hover: bool = false;
            if let Some(node) = tree.get_node_mut(new_id) {
                node.get_mut_interaction().set_hovered(true);
                visual_hover = Self::node_has_visual_hover_change(node, show_desktop_scrollbar);
                if let Some(span_height) = node.get_handlers().handler_for(&EventKind::PointerEnter)
                {
                    out.push((span_height, Event::new(new_id, EventKind::PointerEnter)));
                }
            }
            if visual_hover {
                tree.mark_dirty_paint_only(new_id, DIRTY_PAINT);
            }
        }
        if prev_tint_target != next_tint_target {
            if let Some(old_tint_id) = prev_tint_target {
                tree.mark_dirty_paint_only(old_tint_id, DIRTY_PAINT);
            }
            if let Some(new_tint_id) = next_tint_target {
                tree.mark_dirty_paint_only(new_tint_id, DIRTY_PAINT);
            }
        }
    }

    /// Emits a recognized cross-platform `GestureEvent` into the reactive `Context::get_gesture()` signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `GestureEventKind` - Classified gesture variant.
    /// - `Point` - Starting gesture coordinates.
    /// - `Point` - Current/ending gesture coordinates.
    /// - `f32` - Relative pinch scale factor (`1.0` for non-pinch gestures).
    /// - `u8` - Number of active pointers involved.
    /// - `PointerDevice` - Originating input device class.
    fn emit_gesture(
        &mut self,
        kind: GestureEventKind,
        origin: Point,
        position: Point,
        scale: f32,
        pointer_count: u8,
        device: PointerDevice,
    ) {
        let next_seq: u64 = self.get_gesture_seq().wrapping_add(1);
        self.set_gesture_seq(next_seq);
        let ui_event: GestureEvent = GestureEvent {
            sequence: next_seq,
            kind,
            origin,
            position,
            delta: Point::new(
                position.get_x() - origin.get_x(),
                position.get_y() - origin.get_y(),
            ),
            scale,
            pointer_count,
            device,
        };
        let _: bool = self.get_context().set_gesture(Some(ui_event));
    }

    /// Advances double-tap aging, gesture arena timers, and stationary long-press detection on every frame tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `f32` - Elapsed frame delta in seconds.
    fn tick_gesture_timers(&mut self, dt_secs: f32) {
        self.get_mut_gesture_arena().tick_timers(dt_secs);
        let age: f32 = (self.get_last_tap_age_secs() + dt_secs).min(10.0);
        self.set_last_tap_age_secs(age);
        let click_age: f32 = (self.get_text_last_click_age_secs() + dt_secs).min(10.0);
        self.set_text_last_click_age_secs(click_age);
        let origin_opt: Option<Point> = {
            let Self { gesture_origin, .. } = self;
            *gesture_origin
        };
        if let Some(origin) = origin_opt
            && self.get_gesture_arena().get_active() == ActiveGesture::Pending
            && !self.get_gesture_arena().get_suppress_click()
            && !self.get_long_press_fired()
            && self.get_active_pointers().len() == 1
        {
            let cur: Point = self.get_input_state().get_pointer_position();
            let moved: f32 = (cur.get_x() - origin.get_x()).hypot(cur.get_y() - origin.get_y());
            if moved <= GESTURE_TOUCH_SLOP_DP {
                let held: f32 = self.get_gesture_hold_secs() + dt_secs;
                self.set_gesture_hold_secs(held);
                if held >= 0.45 {
                    self.set_long_press_fired(true);
                    let dev: PointerDevice = self.get_gesture_arena().get_primary_device();
                    self.emit_gesture(GestureEventKind::LongPress, origin, cur, 1.0, 1, dev);
                    if dev == PointerDevice::Touch || dev == PointerDevice::Stylus {
                        let _: bool = self.activate_touch_selection_at(origin);
                    }
                }
            }
        }
    }

    /// Activates mobile touch-selection handle mode after a touch or stylus long-press over selectable text or an editable input.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical press origin coordinates.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when non-empty touch selection was activated.
    fn activate_touch_selection_at(&mut self, origin: Point) -> bool {
        let origin_hit: Option<NodeId> = self.get_gesture_arena().origin_hit_node();
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        let scene: SceneHandle = self.get_scene().clone();
        let hit_layout: &LayoutEngine = self.get_layout_engine();
        let (owner_node, focus_callbacks, activated_input): (
            Option<NodeId>,
            Vec<(EventHandler, Event)>,
            bool,
        ) = scene.with_write(
            |tree: &mut SceneTree| {
                let hit: Option<NodeId> = origin_hit
                    .filter(|id: &NodeId| tree.is_node_visible(*id))
                    .or_else(|| hit_layout.hit_test(tree, origin));
                let Some(hit_id) = hit else {
                    return (None, Vec::new(), false);
                };
                let mut walk: Option<NodeId> = Some(hit_id);
                let mut input_hit: Option<NodeId> = None;
                while let Some(nid) = walk {
                    let Some(node) = tree.get_node(nid) else {
                        break;
                    };
                    if let NodeKind::Input(state) = node.get_kind() {
                        if !state.get_disabled() && !state.get_value().is_empty() {
                            input_hit = Some(nid);
                        }
                        break;
                    }
                    walk = node.parent_id();
                }
                if let Some(input_id) = input_hit {
                    let callbacks: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
                    let ch: usize =
                        Self::hit_test_input_node_char(tree, input_id, origin, native_metrics);
                    let applied: bool = tree
                        .get_node_mut(input_id)
                        .and_then(|node: &mut SceneNode| match node.get_mut_kind() {
                            NodeKind::Input(state) => {
                                state.select_word_at_char(ch);
                                Some(state.selection_byte_range().is_some())
                            }
                            _ => None,
                        })
                        .unwrap_or(false);
                    if applied {
                        tree.clear_text_selection();
                        tree.set_touch_selection_input_node(Some(input_id));
                        let _: &mut SceneTree = tree.set_touch_selection_active(true);
                        let _: &mut SceneTree = tree.set_touch_selection_dragging(false);
                        tree.mark_dirty(input_id, DIRTY_PAINT | DIRTY_TEXT);
                        let next_rev: u64 = tree.get_paint_only_revision().wrapping_add(1);
                        let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                        let _: &mut SceneTree = tree.set_full_damage_pending(true);
                        return (Some(input_id), callbacks, true);
                    }
                    return (None, callbacks, false);
                }
                if !tree.is_node_selectable(hit_id) {
                    return (None, Vec::new(), false);
                }
                let resolved_text: Option<(NodeId, String, usize)> =
                    tree.get_node(hit_id).and_then(|node: &SceneNode| {
                        if let NodeKind::Text(content) = node.get_kind() {
                            let ch: usize =
                                Self::hit_test_text_node_char(tree, hit_id, origin, native_metrics);
                            Some((hit_id, content.clone(), ch))
                        } else {
                            let (scoped_id, ch): (NodeId, usize) =
                                tree.hit_test_selectable_scope(hit_id, origin)?;
                            let scoped_node: &SceneNode = tree.get_node(scoped_id)?;
                            if let NodeKind::Text(content) = scoped_node.get_kind() {
                                Some((scoped_id, content.clone(), ch))
                            } else {
                                None
                            }
                        }
                    });
                let Some((target_text_id, content, char_idx)) = resolved_text else {
                    return (None, Vec::new(), false);
                };
                if content.is_empty() {
                    return (None, Vec::new(), false);
                }
                let effective_mode: TextSelectMode =
                    tree.effective_text_select_mode(target_text_id);
                let selected_ok: bool = if effective_mode == TextSelectMode::All {
                    tree.select_all_text(target_text_id)
                } else {
                    let (ws, we): (usize, usize) = word_bounds_at_char(content.as_str(), char_idx);
                    if we > ws {
                        tree.set_text_selection(Some(SelectionState::single(
                            target_text_id,
                            ws,
                            we,
                        )));
                        true
                    } else {
                        false
                    }
                };
                if !selected_ok {
                    return (None, Vec::new(), false);
                }
                tree.set_touch_selection_input_node(None);
                let _: &mut SceneTree = tree.set_touch_selection_active(true);
                let _: &mut SceneTree = tree.set_touch_selection_dragging(false);
                let next_rev: u64 = tree.get_paint_only_revision().wrapping_add(1);
                let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                let _: &mut SceneTree = tree.set_full_damage_pending(true);
                (Some(target_text_id), Vec::new(), false)
            },
            (None, Vec::new(), false),
        );
        self.invoke_callbacks(focus_callbacks);
        let Some(owner_id) = owner_node else {
            return false;
        };
        self.get_mut_gesture_arena()
            .claim(ActiveGesture::TextSelection(owner_id), true);
        self.get_mut_gesture_arena().cancel_pending_focus();
        self.cancel_pressed_node_with_event();
        self.clear_hover_chain();
        self.set_touch_drag_pointer_id(None);
        self.set_touch_drag_origin(None);
        self.set_touch_drag_last(None);
        self.set_touch_dragging(false);
        self.set_touch_drag_travel(0.0);
        self.set_touch_scroll_axis(0);
        self.set_touch_scroll_target(None);
        self.set_pending_damage(DamageRegion::full());
        if activated_input {
            self.sync_ime_focus();
        }
        true
    }

    /// Intercepts `PointerDown` while mobile touch selection is active for floating toolbar buttons, start/end handles, or outside dismissal.
    ///
    /// # Arguments
    ///
    /// - `u64` - Active pointer identifier.
    /// - `PointerDevice` - Originating pointer device.
    /// - `Point` - Logical press coordinates.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the press was consumed by the touch selection overlay.
    fn try_handle_touch_selection_down(
        &mut self,
        pid: u64,
        device: PointerDevice,
        pos: Point,
    ) -> bool {
        if !self.get_scene().is_touch_selection_active() {
            return false;
        }
        let viewport_size: Size = self.get_window_state().logical_size();
        let scene: SceneHandle = self.get_scene().clone();
        let outcome: Option<TouchSelectionDownOutcome> = scene.with_write(
            |tree: &mut SceneTree| {
                let root_id: NodeId = tree.get_root();
                let Some(overlay) = tree.compute_touch_selection_overlay(viewport_size) else {
                    tree.dismiss_touch_selection();
                    return None;
                };
                if let Some(action) =
                    overlay.hit_test_toolbar(pos, TOUCH_SELECTION_TOOLBAR_HIT_PADDING_DP)
                {
                    tree.set_touch_selection_pressed(Some(action));
                    return Some((Some(action), None, false, root_id));
                }
                if let Some(handle_kind) = overlay.hit_test_handle(pos) {
                    let line_mid_y: f32 = match handle_kind {
                        TouchSelectionHandleKind::Start => {
                            (overlay.get_start_top_y() + overlay.get_start_bottom_y()) * 0.5
                        }
                        TouchSelectionHandleKind::End => {
                            (overlay.get_end_top_y() + overlay.get_end_bottom_y()) * 0.5
                        }
                    };
                    let max_offset: f32 = TOUCH_SELECTION_HANDLE_DROP_OFFSET_DP
                        + TOUCH_SELECTION_HANDLE_HIT_RADIUS_DP;
                    let grab_offset_y: f32 = (pos.get_y() - line_mid_y).clamp(0.0, max_offset);
                    let fixed: Option<(NodeId, usize)> =
                        if let Some(input_id) = tree.touch_selection_input_node() {
                            tree.get_node(input_id).and_then(|node: &SceneNode| {
                                if let NodeKind::Input(state) = node.get_kind() {
                                    let (sel_s, sel_e): (usize, usize) =
                                        state.selection_char_range()?;
                                    let fixed_c: usize = match handle_kind {
                                        TouchSelectionHandleKind::Start => sel_e,
                                        TouchSelectionHandleKind::End => sel_s,
                                    };
                                    Some((input_id, fixed_c))
                                } else {
                                    None
                                }
                            })
                        } else if let Some((s_node, s_char, e_node, e_char)) =
                            tree.ordered_text_selection_endpoints()
                        {
                            match handle_kind {
                                TouchSelectionHandleKind::Start => Some((e_node, e_char)),
                                TouchSelectionHandleKind::End => Some((s_node, s_char)),
                            }
                        } else {
                            None
                        };
                    if let Some((fixed_node, fixed_char)) = fixed {
                        let _: &mut SceneTree = tree.set_touch_selection_dragging(true);
                        let next_rev: u64 = tree.get_paint_only_revision().wrapping_add(1);
                        let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                        let _: &mut SceneTree = tree.set_full_damage_pending(true);
                        return Some((
                            None,
                            Some((handle_kind, Some(fixed_node), fixed_char, grab_offset_y)),
                            false,
                            fixed_node,
                        ));
                    }
                }
                if tree.is_point_inside_active_selection(pos) && device != PointerDevice::Mouse {
                    return Some((None, None, true, root_id));
                }
                tree.dismiss_touch_selection();
                None
            },
            None,
        );
        let Some((toolbar_action, handle_drag, inside_sel, owner_id)) = outcome else {
            self.set_touch_sel_drag_handle(None);
            self.set_touch_sel_drag_pointer_id(None);
            self.set_touch_sel_fixed_node(None);
            self.set_touch_sel_fixed_char(0);
            self.set_touch_sel_grab_offset_y(0.0);
            self.set_touch_sel_toolbar_pressed(None);
            self.set_pending_damage(DamageRegion::full());
            return false;
        };
        let started_ms: u64 = self.get_context().elapsed_ms();
        self.get_mut_gesture_arena()
            .begin_primary(pid, device, pos, started_ms, false);
        self.get_mut_gesture_arena()
            .claim(ActiveGesture::TextSelection(owner_id), true);
        self.set_gesture_origin(None);
        self.set_gesture_hold_secs(0.0);
        self.set_long_press_fired(false);
        self.set_touch_drag_pointer_id(None);
        self.set_touch_dragging(false);
        self.set_touch_scroll_target(None);
        self.set_touch_sel_drag_pointer_id(Some(pid));
        if let Some(action) = toolbar_action {
            self.set_touch_sel_toolbar_pressed(Some(action));
            self.set_touch_sel_drag_handle(None);
            self.set_touch_sel_fixed_node(None);
            return true;
        }
        if let Some((handle_kind, fixed_node, fixed_char, grab_offset_y)) = handle_drag {
            self.set_touch_sel_toolbar_pressed(None);
            self.set_touch_sel_drag_handle(Some(handle_kind));
            self.set_touch_sel_fixed_node(fixed_node);
            self.set_touch_sel_fixed_char(fixed_char);
            self.set_touch_sel_grab_offset_y(grab_offset_y);
            self.set_pending_damage(DamageRegion::full());
            return true;
        }
        if inside_sel {
            self.set_touch_sel_toolbar_pressed(None);
            self.set_touch_sel_drag_handle(None);
            self.set_touch_sel_fixed_node(None);
            return true;
        }
        false
    }

    /// Updates active text or input selection boundaries smoothly while dragging a mobile start or end teardrop handle, swapping handle roles seamlessly on crossover.
    ///
    /// # Arguments
    ///
    /// - `Point` - Current logical pointer coordinates.
    /// - `TouchSelectionHandleKind` - Currently active dragged handle role.
    fn update_touch_selection_handle_drag(
        &mut self,
        pos: Point,
        active_handle: TouchSelectionHandleKind,
    ) {
        let fixed_node_opt: Option<NodeId> = {
            let Self {
                touch_sel_fixed_node,
                ..
            } = self;
            *touch_sel_fixed_node
        };
        let Some(fixed_node) = fixed_node_opt else {
            return;
        };
        let fixed_char: usize = self.get_touch_sel_fixed_char();
        let grab_offset_y: f32 = self.get_touch_sel_grab_offset_y();
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        let scene: SceneHandle = self.get_scene().clone();
        let next_handle: TouchSelectionHandleKind = scene.with_write(
            |tree: &mut SceneTree| {
                if let Some(input_id) = tree.touch_selection_input_node() {
                    let probe_pos: Point = if let Some((screen_content, _, _, _)) =
                        tree.input_node_text_layout_rect(input_id)
                        && pos.get_y() >= screen_content.get_y()
                        && pos.get_y() <= screen_content.bottom()
                    {
                        pos
                    } else {
                        Point::new(pos.get_x(), pos.get_y() - grab_offset_y)
                    };
                    let drag_char: usize =
                        Self::hit_test_input_node_char(tree, input_id, probe_pos, native_metrics);
                    if drag_char == fixed_char {
                        return active_handle;
                    }
                    let swapped: TouchSelectionHandleKind = if drag_char < fixed_char {
                        TouchSelectionHandleKind::Start
                    } else {
                        TouchSelectionHandleKind::End
                    };
                    if let Some(node) = tree.get_node_mut(input_id)
                        && let NodeKind::Input(state) = node.get_mut_kind()
                    {
                        state.set_caret_char_index(fixed_char, false);
                        state.set_caret_char_index(drag_char, true);
                    }
                    tree.mark_dirty(input_id, DIRTY_PAINT | DIRTY_TEXT);
                    let next_rev: u64 = tree.get_paint_only_revision().wrapping_add(1);
                    let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                    let _: &mut SceneTree = tree.set_full_damage_pending(true);
                    return swapped;
                }
                let direct_inside_text: bool = tree
                    .selectable_scope_text_nodes(fixed_node)
                    .iter()
                    .any(|&nid: &NodeId| {
                        tree.text_node_screen_content_rect(nid)
                            .is_some_and(|r: Rect| {
                                pos.get_y() >= r.get_y() && pos.get_y() <= r.bottom()
                            })
                    });
                let probe_pos: Point = if direct_inside_text {
                    pos
                } else {
                    Point::new(pos.get_x(), pos.get_y() - grab_offset_y)
                };
                let Some((drag_node, drag_char)) =
                    tree.hit_test_selectable_scope(fixed_node, probe_pos)
                else {
                    return active_handle;
                };
                let cmp: i8 = tree.compare_text_positions(
                    fixed_node,
                    (drag_node, drag_char),
                    (fixed_node, fixed_char),
                );
                if cmp == 0 {
                    return active_handle;
                }
                let (next_sel, next_role): (SelectionState, TouchSelectionHandleKind) = if cmp < 0 {
                    (
                        SelectionState::new(drag_node, drag_char, fixed_node, fixed_char),
                        TouchSelectionHandleKind::Start,
                    )
                } else {
                    (
                        SelectionState::new(fixed_node, fixed_char, drag_node, drag_char),
                        TouchSelectionHandleKind::End,
                    )
                };
                tree.set_text_selection(Some(next_sel));
                let next_rev: u64 = tree.get_paint_only_revision().wrapping_add(1);
                let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                let _: &mut SceneTree = tree.set_full_damage_pending(true);
                next_role
            },
            active_handle,
        );
        self.set_touch_sel_drag_handle(Some(next_handle));
        self.set_pending_damage(DamageRegion::full());
    }

    /// Completes a mobile selection handle drag or floating Copy / Select All toolbar tap on pointer release.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical pointer release coordinates.
    fn finish_touch_selection_pointer_up(&mut self, pos: Point) {
        let toolbar_action: Option<TouchSelectionToolbarAction> = {
            let Self {
                touch_sel_toolbar_pressed,
                ..
            } = self;
            *touch_sel_toolbar_pressed
        };
        let drag_handle: Option<TouchSelectionHandleKind> = {
            let Self {
                touch_sel_drag_handle,
                ..
            } = self;
            *touch_sel_drag_handle
        };
        self.set_touch_sel_toolbar_pressed(None);
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_touch_selection_pressed(None);
            },
            (),
        );
        self.set_touch_sel_drag_handle(None);
        self.set_touch_sel_drag_pointer_id(None);
        self.set_touch_sel_fixed_node(None);
        self.set_touch_sel_fixed_char(0);
        self.set_touch_sel_grab_offset_y(0.0);
        self.get_mut_gesture_arena().reset_sequence();
        self.set_gesture_origin(None);
        self.set_gesture_hold_secs(0.0);
        self.set_long_press_fired(false);
        self.set_touch_drag_pointer_id(None);
        self.set_touch_dragging(false);
        self.set_touch_scroll_target(None);
        let viewport_size: Size = self.get_window_state().logical_size();
        if let Some(pressed_action) = toolbar_action {
            let release_action: Option<TouchSelectionToolbarAction> = self
                .get_scene()
                .touch_selection_overlay(viewport_size)
                .and_then(|ov: TouchSelectionOverlayGeometry| {
                    ov.hit_test_toolbar(pos, TOUCH_SELECTION_TOOLBAR_HIT_PADDING_DP * 2.0)
                });
            if release_action == Some(pressed_action) {
                match pressed_action {
                    TouchSelectionToolbarAction::Copy => {
                        if let Some(selected) = self.get_scene().get_selected_text() {
                            let _: Result<(), PlatformError> =
                                self.write_clipboard(selected.as_str());
                        }
                        self.get_scene().dismiss_touch_selection();
                    }
                    TouchSelectionToolbarAction::SelectAll => {
                        self.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                if let Some(input_id) = tree.touch_selection_input_node() {
                                    let selected: bool = tree
                                        .get_node_mut(input_id)
                                        .and_then(|node: &mut SceneNode| {
                                            match node.get_mut_kind() {
                                                NodeKind::Input(state) => Some(state.select_all()),
                                                _ => None,
                                            }
                                        })
                                        .unwrap_or(false);
                                    if selected {
                                        let _: &mut SceneTree =
                                            tree.set_touch_selection_active(true);
                                        let _: &mut SceneTree =
                                            tree.set_touch_selection_dragging(false);
                                        tree.mark_dirty(input_id, DIRTY_PAINT | DIRTY_TEXT);
                                        let next_rev: u64 =
                                            tree.get_paint_only_revision().wrapping_add(1);
                                        let _: &mut SceneTree =
                                            tree.set_paint_only_revision(next_rev);
                                        let _: &mut SceneTree = tree.set_full_damage_pending(true);
                                    }
                                } else if let Some(sel) = tree.text_selection()
                                    && tree.select_all_text(sel.get_anchor_node())
                                {
                                    let _: &mut SceneTree = tree.set_touch_selection_active(true);
                                    let _: &mut SceneTree =
                                        tree.set_touch_selection_dragging(false);
                                    let next_rev: u64 =
                                        tree.get_paint_only_revision().wrapping_add(1);
                                    let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                                    let _: &mut SceneTree = tree.set_full_damage_pending(true);
                                }
                            },
                            (),
                        );
                    }
                }
            }
            self.set_pending_damage(DamageRegion::full());
            return;
        }
        if drag_handle.is_some() {
            self.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let _: &mut SceneTree = tree.set_touch_selection_dragging(false);
                    let next_rev: u64 = tree.get_paint_only_revision().wrapping_add(1);
                    let _: &mut SceneTree = tree.set_paint_only_revision(next_rev);
                    let _: &mut SceneTree = tree.set_full_damage_pending(true);
                },
                (),
            );
            self.set_pending_damage(DamageRegion::full());
        }
    }

    /// Publishes the live multi-touch contact map into `Context::active_touches()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    fn publish_active_touches(&mut self) {
        if self.get_active_pointers().is_empty() && !self.get_context().has_active_touches() {
            return;
        }
        let _: bool = self.get_context().update_active_touches_from_iter(
            self.get_active_pointers()
                .iter()
                .map(|(id, point_coords): (&u64, &Point)| (*id, *point_coords)),
        );
    }

    /// Computes deterministic distance between the first two active touch pointers for pinch-to-zoom gestures.
    ///
    /// # Arguments
    ///
    /// - `&Self` - App reference.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, Point)>` - Distance and midpoint when `>= 2` pointers are active.
    #[must_use]
    fn active_pinch_span(&self) -> Option<(f32, Point)> {
        let mut pts: Vec<(u64, Point)> = self
            .get_active_pointers()
            .iter()
            .filter(|(id, _): &(&u64, &Point)| {
                self.get_active_pointer_devices().get(id) == Some(&PointerDevice::Touch)
            })
            .map(|(id, point_coords): (&u64, &Point)| (*id, *point_coords))
            .collect();
        if pts.len() < 2 {
            pts = self
                .get_active_pointers()
                .iter()
                .map(|(id, cursor_point): (&u64, &Point)| (*id, *cursor_point))
                .collect();
        }
        if pts.len() < 2 {
            return None;
        }
        pts.sort_by_key(|item: &(u64, Point)| item.0);
        let sample_point: Point = pts[0].1;
        let blue_val: Point = pts[1].1;
        let dist: f32 = (blue_val.get_x() - sample_point.get_x())
            .hypot(blue_val.get_y() - sample_point.get_y());
        let mid: Point = Point::new(
            (sample_point.get_x() + blue_val.get_x()) * 0.5,
            (sample_point.get_y() + blue_val.get_y()) * 0.5,
        );
        Some((dist, mid))
    }

    /// Handles pointer motion via `GestureArena` with axis-locked scroll disambiguation, exclusive ownership, stale-mouse cleanup, pinch recognition, and wheel-burst hover isolation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `PointerEvent` - Incoming pointer move event.
    fn handle_pointer_move_event(&mut self, ptr: PointerEvent) {
        let pos: Point = ptr.get_position();
        let pid: u64 = ptr.get_pointer_id();
        if ptr.get_device() == PointerDevice::Touch {
            self.set_last_pointer_device(PointerDevice::Touch);
            self.set_last_touch_event_ns(self.get_monotonic_clock_ns().max(1));
        } else if ptr.get_device() == PointerDevice::Mouse
            && self.get_active_pointers().is_empty()
            && self.get_last_touch_event_ns() > 0
            && (self.get_last_pointer_device() == PointerDevice::Touch
                && (self.get_scroll_velocity().get_x().abs() > 0.5
                    || self.get_scroll_velocity().get_y().abs() > 0.5)
                || self
                    .get_monotonic_clock_ns()
                    .saturating_sub(self.get_last_touch_event_ns())
                    < 600_000_000)
        {
            return;
        } else {
            self.set_last_pointer_device(ptr.get_device());
        }
        if ptr.get_device() == PointerDevice::Mouse && ptr.get_pressure() <= 0.0 {
            if self.get_mut_active_pointers().remove(&pid).is_some() {
                let _: Option<PointerDevice> = self.get_mut_active_pointer_devices().remove(&pid);
                self.get_mut_gesture_arena().remove_pointer(pid);
                self.publish_active_touches();
                if self.get_active_pointers().is_empty() {
                    let _: bool = self.get_context().set_swipe_drag_offset(0.0);
                    self.get_mut_gesture_arena().reset_sequence();
                    self.set_scrollbar_dragging(false);
                    self.set_scrollbar_drag_axis(SCROLLBAR_AXIS_NONE);
                    self.set_scrollbar_grab_offset(0.0);
                    self.set_text_selecting_node(None);
                    self.cancel_pressed_node_with_event();
                }
            }
        } else if let Some(prev_pt) = self.get_active_pointers().get(&pid).copied() {
            let moved_enough: bool =
                (pos.get_x() - prev_pt.get_x()).hypot(pos.get_y() - prev_pt.get_y()) > 0.05;
            let _: Option<Point> = self.get_mut_active_pointers().insert(pid, pos);
            self.get_mut_gesture_arena().record_pointer_activity(pid);
            if moved_enough {
                self.publish_active_touches();
            }
            let touch_sel_pid: Option<u64> = {
                let Self {
                    touch_sel_drag_pointer_id,
                    ..
                } = self;
                *touch_sel_drag_pointer_id
            };
            if touch_sel_pid == Some(pid) {
                let active_handle: Option<TouchSelectionHandleKind> = {
                    let Self {
                        touch_sel_drag_handle,
                        ..
                    } = self;
                    *touch_sel_drag_handle
                };
                if let Some(handle_kind) = active_handle {
                    self.update_touch_selection_handle_drag(pos, handle_kind);
                }
                self.get_mut_gesture_arena().set_last_pos(pos);
                return;
            }
            if self.get_active_pointers().len() >= 2 {
                if let Some((cur_dist, mid)) = self.active_pinch_span() {
                    let base: f32 = self.get_pinch_base_dist();
                    if base > 8.0 && (cur_dist - base).abs() > 6.0 {
                        let scale: f32 = (cur_dist / base).clamp(0.4, 3.0);
                        self.set_pinch_base_dist(cur_dist);
                        self.emit_gesture(
                            GestureEventKind::Pinch,
                            mid,
                            mid,
                            scale,
                            self.get_active_pointers().len().min(8) as u8,
                            ptr.get_device(),
                        );
                    }
                }
                return;
            }
        }
        self.prune_dead_or_hidden_gesture_targets();
        let is_touch: bool = ptr.get_device() == PointerDevice::Touch;
        let is_stylus: bool = ptr.get_device() == PointerDevice::Stylus;
        let active_gesture: ActiveGesture = self.get_gesture_arena().get_active();
        let is_primary_pointer: bool = self.get_gesture_arena().primary_pointer() == Some(pid);
        if is_primary_pointer && self.get_active_pointers().len() == 1 {
            match active_gesture {
                ActiveGesture::VerticalScroll(scroll_node) => {
                    let prev: Point = self.get_gesture_arena().get_last_pos();
                    let raw_dx: f32 = prev.get_x() - pos.get_x();
                    let raw_dy: f32 = prev.get_y() - pos.get_y();
                    let overlay_barrier: Option<NodeId> =
                        self.get_gesture_arena().overlay_barrier_node();
                    let allow_free_2d: bool = !is_touch && !is_stylus
                        || self.get_scene().with_read(
                            |tree: &SceneTree| {
                                Self::scroll_target_supports_2d(tree, scroll_node, overlay_barrier)
                            },
                            false,
                        );
                    let dispatch_dx: f32 = if allow_free_2d { raw_dx } else { 0.0 };
                    let step_dist: f32 = dispatch_dx.hypot(raw_dy);
                    if step_dist >= 0.05 {
                        let preferred_target: NodeId = self.get_scene().with_read(
                            |tree: &SceneTree| {
                                let live_start: Option<NodeId> = self
                                    .get_gesture_arena()
                                    .resolve_live_scroll_start(tree, pos);
                                let vertical_target: NodeId = if raw_dy.abs() > SCROLL_DELTA_EPS {
                                    GestureArena::find_vertical_scroll_winner(
                                        tree, live_start, -raw_dy,
                                    )
                                    .unwrap_or(scroll_node)
                                } else {
                                    scroll_node
                                };
                                if allow_free_2d {
                                    Self::resolve_split_2d_vertical_start(
                                        tree,
                                        live_start,
                                        vertical_target,
                                        dispatch_dx,
                                    )
                                } else {
                                    vertical_target
                                }
                            },
                            scroll_node,
                        );
                        let outcome: ScrollDispatchOutcome = self.handle_scroll_on_target(
                            Point::new(dispatch_dx, raw_dy),
                            Some(preferred_target),
                            pos,
                            false,
                        );
                        if outcome.get_moved() {
                            if let Some(next_owner) = outcome.active_target()
                                && next_owner != scroll_node
                            {
                                self.get_mut_gesture_arena()
                                    .claim(ActiveGesture::VerticalScroll(next_owner), true);
                                self.set_touch_scroll_target(Some(next_owner));
                            }
                            self.set_touch_drag_travel(self.get_touch_drag_travel() + step_dist);
                            let cur_accum: Point = self.get_touch_vel_accum_delta();
                            self.set_touch_vel_accum_delta(Point::new(
                                cur_accum.get_x() + dispatch_dx,
                                cur_accum.get_y() + raw_dy,
                            ));
                            self.set_touch_vel_idle_secs(0.0);
                            self.set_scroll_fling_pos(pos);
                        }
                    }
                    self.get_mut_gesture_arena().set_last_pos(pos);
                    self.set_touch_drag_last(Some(pos));
                    return;
                }
                ActiveGesture::HorizontalScroll(scroll_node) => {
                    let prev: Point = self.get_gesture_arena().get_last_pos();
                    let raw_dx: f32 = prev.get_x() - pos.get_x();
                    let raw_dy: f32 = prev.get_y() - pos.get_y();
                    let overlay_barrier: Option<NodeId> =
                        self.get_gesture_arena().overlay_barrier_node();
                    let allow_free_2d: bool = !is_touch && !is_stylus
                        || self.get_scene().with_read(
                            |tree: &SceneTree| {
                                Self::scroll_target_supports_2d(tree, scroll_node, overlay_barrier)
                            },
                            false,
                        );
                    let dispatch_dy: f32 = if allow_free_2d { raw_dy } else { 0.0 };
                    let step_dist: f32 = raw_dx.hypot(dispatch_dy);
                    let _: bool = self.get_context().set_swipe_drag_offset(0.0);
                    if step_dist >= 0.05 {
                        let preferred_target: NodeId = if raw_dx.abs() > SCROLL_DELTA_EPS {
                            self.get_scene().with_read(
                                |tree: &SceneTree| {
                                    let live_start: Option<NodeId> = self
                                        .get_gesture_arena()
                                        .resolve_live_scroll_start(tree, pos);
                                    GestureArena::find_horizontal_scroll_winner(
                                        tree, live_start, -raw_dx,
                                    )
                                    .unwrap_or(scroll_node)
                                },
                                scroll_node,
                            )
                        } else {
                            scroll_node
                        };
                        let outcome: ScrollDispatchOutcome = self.handle_scroll_on_target(
                            Point::new(raw_dx, dispatch_dy),
                            Some(preferred_target),
                            pos,
                            false,
                        );
                        if outcome.get_moved() {
                            if let Some(next_owner) = outcome.active_target()
                                && next_owner != scroll_node
                            {
                                self.get_mut_gesture_arena()
                                    .claim(ActiveGesture::HorizontalScroll(next_owner), true);
                                self.set_touch_scroll_target(Some(next_owner));
                            }
                            self.set_touch_drag_travel(self.get_touch_drag_travel() + step_dist);
                            let cur_accum: Point = self.get_touch_vel_accum_delta();
                            self.set_touch_vel_accum_delta(Point::new(
                                cur_accum.get_x() + raw_dx,
                                cur_accum.get_y() + dispatch_dy,
                            ));
                            self.set_touch_vel_idle_secs(0.0);
                            self.set_scroll_fling_pos(pos);
                        }
                    }
                    self.get_mut_gesture_arena().set_last_pos(pos);
                    self.set_touch_drag_last(Some(pos));
                    return;
                }
                ActiveGesture::RouteSwipe => {
                    let origin: Point = self.get_gesture_arena().get_origin();
                    let total_dx: f32 = pos.get_x() - origin.get_x();
                    let _: bool = self.get_context().set_swipe_drag_offset(total_dx);
                    self.get_mut_gesture_arena().set_last_pos(pos);
                    self.set_touch_drag_last(Some(pos));
                    return;
                }
                ActiveGesture::Pending => {
                    if let Some(drag_id) = self.get_gesture_arena().direct_drag_node() {
                        let origin: Point = self.get_gesture_arena().get_origin();
                        let dist: f32 =
                            (pos.get_x() - origin.get_x()).hypot(pos.get_y() - origin.get_y());
                        if dist >= GESTURE_DIRECT_DRAG_PROMOTE_DP {
                            self.get_mut_gesture_arena()
                                .claim(ActiveGesture::DirectDrag(drag_id), false);
                        }
                        self.get_mut_gesture_arena().set_last_pos(pos);
                        self.set_touch_drag_last(Some(pos));
                    } else if is_touch || is_stylus {
                        let resolution: GestureResolution = self.get_scene().with_read(
                            |tree: &SceneTree| {
                                self.get_gesture_arena().resolve_touch_move(tree, pos)
                            },
                            GestureResolution::StillPending,
                        );
                        match resolution {
                            GestureResolution::Won(winner) => {
                                let origin: Point = self.get_gesture_arena().get_origin();
                                let total_dx: f32 = pos.get_x() - origin.get_x();
                                let total_dy: f32 = pos.get_y() - origin.get_y();
                                let total_dist: f32 = total_dx.hypot(total_dy).max(0.001);
                                let slop_scale: f32 = (GESTURE_TOUCH_SLOP_DP / total_dist).min(1.0);
                                let anchor_x: f32 = origin.get_x() + total_dx * slop_scale;
                                let anchor_y: f32 = origin.get_y() + total_dy * slop_scale;
                                let raw_dx: f32 = anchor_x - pos.get_x();
                                let raw_dy: f32 = anchor_y - pos.get_y();
                                self.get_mut_gesture_arena().claim(winner, true);
                                self.set_gesture_hold_secs(0.0);
                                self.set_long_press_fired(false);
                                self.set_text_selecting_node(None);
                                self.get_scene().clear_text_selection();
                                self.cancel_pressed_node_with_event();
                                self.clear_hover_chain();
                                self.set_touch_dragging(true);
                                self.set_touch_drag_travel(0.0);
                                self.set_touch_vel_accum_delta(Point::default());
                                self.clear_touch_vel_samples();
                                self.set_touch_vel_idle_secs(0.0);
                                self.set_scroll_fling_pos(pos);
                                match winner {
                                    ActiveGesture::VerticalScroll(scroll_node) => {
                                        self.set_touch_scroll_axis(1);
                                        self.set_touch_scroll_target(Some(scroll_node));
                                        let _: bool = self.get_context().set_swipe_drag_offset(0.0);
                                        let overlay_barrier: Option<NodeId> =
                                            self.get_gesture_arena().overlay_barrier_node();
                                        let free_2d: bool = self.get_scene().with_read(
                                            |tree: &SceneTree| {
                                                Self::scroll_target_supports_2d(
                                                    tree,
                                                    scroll_node,
                                                    overlay_barrier,
                                                )
                                            },
                                            false,
                                        );
                                        let init_dx: f32 = if free_2d { raw_dx } else { 0.0 };
                                        let excess: f32 = init_dx.hypot(raw_dy);
                                        if excess >= 0.05 {
                                            let init_target: NodeId = if free_2d {
                                                self.get_scene().with_read(
                                                    |tree: &SceneTree| {
                                                        let live_start: Option<NodeId> = self
                                                            .get_gesture_arena()
                                                            .resolve_live_scroll_start(tree, pos);
                                                        Self::resolve_split_2d_vertical_start(
                                                            tree,
                                                            live_start,
                                                            scroll_node,
                                                            init_dx,
                                                        )
                                                    },
                                                    scroll_node,
                                                )
                                            } else {
                                                scroll_node
                                            };
                                            let outcome: ScrollDispatchOutcome = self
                                                .handle_scroll_on_target(
                                                    Point::new(init_dx, raw_dy),
                                                    Some(init_target),
                                                    pos,
                                                    false,
                                                );
                                            if outcome.get_moved() {
                                                if let Some(next_owner) = outcome.active_target()
                                                    && next_owner != scroll_node
                                                {
                                                    self.get_mut_gesture_arena().claim(
                                                        ActiveGesture::VerticalScroll(next_owner),
                                                        true,
                                                    );
                                                    self.set_touch_scroll_target(Some(next_owner));
                                                }
                                                self.set_touch_drag_travel(excess);
                                                self.set_touch_vel_accum_delta(Point::new(
                                                    init_dx, raw_dy,
                                                ));
                                            }
                                        }
                                    }
                                    ActiveGesture::HorizontalScroll(scroll_node) => {
                                        self.set_touch_scroll_axis(2);
                                        self.set_touch_scroll_target(Some(scroll_node));
                                        let _: bool = self.get_context().set_swipe_drag_offset(0.0);
                                        let overlay_barrier: Option<NodeId> =
                                            self.get_gesture_arena().overlay_barrier_node();
                                        let free_2d: bool = self.get_scene().with_read(
                                            |tree: &SceneTree| {
                                                Self::scroll_target_supports_2d(
                                                    tree,
                                                    scroll_node,
                                                    overlay_barrier,
                                                )
                                            },
                                            false,
                                        );
                                        let init_dy: f32 = if free_2d { raw_dy } else { 0.0 };
                                        let excess: f32 = raw_dx.hypot(init_dy);
                                        if excess >= 0.05 {
                                            let outcome: ScrollDispatchOutcome = self
                                                .handle_scroll_on_target(
                                                    Point::new(raw_dx, init_dy),
                                                    Some(scroll_node),
                                                    pos,
                                                    false,
                                                );
                                            if outcome.get_moved() {
                                                if let Some(next_owner) = outcome.active_target()
                                                    && next_owner != scroll_node
                                                {
                                                    self.get_mut_gesture_arena().claim(
                                                        ActiveGesture::HorizontalScroll(next_owner),
                                                        true,
                                                    );
                                                    self.set_touch_scroll_target(Some(next_owner));
                                                }
                                                self.set_touch_drag_travel(excess);
                                                self.set_touch_vel_accum_delta(Point::new(
                                                    raw_dx, init_dy,
                                                ));
                                            }
                                        }
                                    }
                                    ActiveGesture::RouteSwipe => {
                                        self.set_touch_scroll_axis(2);
                                        self.set_touch_scroll_target(None);
                                        let _: bool =
                                            self.get_context().set_swipe_drag_offset(total_dx);
                                    }
                                    _ => {}
                                }
                                self.get_mut_gesture_arena().set_last_pos(pos);
                                self.set_touch_drag_last(Some(pos));
                                return;
                            }
                            GestureResolution::CancelPending => {
                                self.get_mut_gesture_arena().set_origin(pos);
                                self.get_mut_gesture_arena().set_suppress_click(true);
                                self.get_mut_gesture_arena().cancel_pending_focus();
                                self.set_gesture_hold_secs(0.0);
                                self.set_long_press_fired(false);
                                self.cancel_pressed_node_with_event();
                                self.clear_hover_chain();
                                self.get_mut_gesture_arena().set_last_pos(pos);
                                self.set_touch_drag_last(Some(pos));
                                return;
                            }
                            GestureResolution::StillPending => {
                                self.get_mut_gesture_arena().set_last_pos(pos);
                                self.set_touch_drag_last(Some(pos));
                                return;
                            }
                        }
                    } else if ptr.get_device() == PointerDevice::Mouse && ptr.get_pressure() > 0.0 {
                        let origin: Point = self.get_gesture_arena().get_origin();
                        let total_dx: f32 = pos.get_x() - origin.get_x();
                        let total_dy: f32 = pos.get_y() - origin.get_y();
                        let total_dist: f32 = total_dx.hypot(total_dy);
                        if total_dist >= GESTURE_DIRECT_DRAG_PROMOTE_DP * 2.0 {
                            let origin_hit: Option<NodeId> =
                                self.get_gesture_arena().origin_hit_node();
                            let pressed_opt: Option<NodeId> =
                                self.get_gesture_arena().pressed_node();
                            let in_overlay: bool =
                                self.get_gesture_arena().overlay_barrier_node().is_some();
                            let pan_target: Option<NodeId> = self.get_scene().with_read(
                                |tree: &SceneTree| {
                                    let hit_id: NodeId = origin_hit?;
                                    let node: &SceneNode = tree.get_node(hit_id)?;
                                    let is_passive_canvas: bool =
                                        matches!(node.get_kind(), NodeKind::Canvas(_))
                                            && !node
                                                .style_ref()
                                                .get_paint()
                                                .get_stop_scroll_propagation()
                                            && self
                                                .get_gesture_arena()
                                                .direct_drag_node()
                                                .is_none()
                                            && (pressed_opt.is_none()
                                                || pressed_opt == Some(hit_id));
                                    let is_overlay_bg: bool = in_overlay
                                        && pressed_opt.is_none()
                                        && !tree.is_node_selectable(hit_id);
                                    if !is_passive_canvas && !is_overlay_bg {
                                        return None;
                                    }
                                    find_scroll_chain_target(
                                        tree,
                                        Some(hit_id),
                                        Point::new(-total_dx, -total_dy),
                                    )
                                },
                                None,
                            );
                            if let Some(scroll_node) = pan_target {
                                let winner: ActiveGesture = if total_dx.abs() > total_dy.abs() {
                                    ActiveGesture::HorizontalScroll(scroll_node)
                                } else {
                                    ActiveGesture::VerticalScroll(scroll_node)
                                };
                                self.get_mut_gesture_arena().claim(winner, true);
                                self.set_gesture_hold_secs(0.0);
                                self.set_long_press_fired(false);
                                self.cancel_pressed_node_with_event();
                                self.clear_hover_chain();
                                let outcome: ScrollDispatchOutcome = self.handle_scroll_on_target(
                                    Point::new(-total_dx, -total_dy),
                                    Some(scroll_node),
                                    pos,
                                    false,
                                );
                                if let Some(next_owner) = outcome.active_target()
                                    && next_owner != scroll_node
                                {
                                    let next_winner: ActiveGesture =
                                        if total_dx.abs() > total_dy.abs() {
                                            ActiveGesture::HorizontalScroll(next_owner)
                                        } else {
                                            ActiveGesture::VerticalScroll(next_owner)
                                        };
                                    self.get_mut_gesture_arena().claim(next_winner, true);
                                }
                                self.get_mut_gesture_arena().set_last_pos(pos);
                                self.set_touch_drag_last(Some(pos));
                                return;
                            }
                        }
                    }
                }
                ActiveGesture::DirectDrag(_)
                | ActiveGesture::ScrollbarDrag(_)
                | ActiveGesture::TextSelection(_)
                | ActiveGesture::Idle
                | ActiveGesture::Pinch => {
                    self.get_mut_gesture_arena().set_last_pos(pos);
                }
            }
        }
        let show_desktop_scrollbar: bool = self.shows_desktop_scrollbars();
        if self.get_scrollbar_dragging() && !show_desktop_scrollbar {
            self.set_scrollbar_dragging(false);
            self.set_scrollbar_drag_axis(SCROLLBAR_AXIS_NONE);
            self.set_scrollbar_grab_offset(0.0);
            if matches!(
                self.get_gesture_arena().get_active(),
                ActiveGesture::ScrollbarDrag(_)
            ) {
                self.get_mut_gesture_arena().reset_sequence();
            }
        }
        let is_scrollbar_drag: bool = self.get_scrollbar_dragging();
        let is_scrollbar_gesture: bool = is_scrollbar_drag
            || matches!(
                self.get_gesture_arena().get_active(),
                ActiveGesture::ScrollbarDrag(_)
            );
        let drag_axis: u8 = self.get_scrollbar_drag_axis();
        let grab_offset: f32 = self.get_scrollbar_grab_offset();
        let text_sel_node: Option<NodeId> = {
            let Self {
                text_selecting_node,
                ..
            } = self;
            *text_selecting_node
        };
        let text_sel_anchor: usize = self.get_text_select_anchor_char();
        let viewport_size: Size = self.get_window_state().logical_size();
        let in_viewport: bool = Self::point_in_viewport(pos, viewport_size);
        self.set_pointer_inside_window(in_viewport);
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        let next_cursor: CursorIcon = {
            let Self {
                scene,
                frame_arena,
                layout_engine,
                ..
            } = self;
            frame_arena.callbacks.clear();
            let out: &mut Vec<(EventHandler, Event)> = &mut frame_arena.callbacks;
            scene.with_write(
                |tree: &mut SceneTree| {
                    let pressed_opt: Option<NodeId> = tree.get_focus().pressed_node();
                    if is_scrollbar_drag
                        && let Some(pressed_id) = pressed_opt
                        && let Some(node) = tree.get_node(pressed_id)
                        && node.layout_ref().get_overflow() == Overflow::Scroll
                    {
                        let layout_box: LayoutBox = node.get_layout_box();
                        let border_w: f32 = node.style_ref().get_paint().get_border().get_width();
                        let screen_outer: Rect = tree
                            .node_screen_bounds(pressed_id)
                            .unwrap_or_else(|| layout_box.get_bounds());
                        let view_w: f32 = layout_box.get_content_bounds().get_width().max(1.0);
                        let view_h: f32 = layout_box.get_content_bounds().get_height().max(1.0);
                        let inner_w: f32 = (screen_outer.get_width() - border_w * 2.0).max(1.0);
                        let inner_h: f32 = (screen_outer.get_height() - border_w * 2.0).max(1.0);
                        let total_w: f32 = layout_box.get_content_size().get_width();
                        let max_x: f32 = (total_w - view_w).max(0.0);
                        let total_h_ref: f32 = node
                            .virtual_scroll_metrics()
                            .map(|(_, vh): (f32, f32)| vh)
                            .unwrap_or_else(|| layout_box.get_content_size().get_height());
                        let max_y_ref: f32 = (total_h_ref - view_h).max(0.0);
                        let has_v_bar_drag: bool =
                            max_y_ref > 1.0 && screen_outer.get_height() > 24.0;
                        let has_h_bar_drag: bool = max_x > 1.0
                            && screen_outer.get_width() > 24.0
                            && screen_outer.get_height() >= 16.0;
                        let corner_inset: f32 = if drag_axis == SCROLLBAR_AXIS_HORIZONTAL {
                            PaintPass::horizontal_scrollbar_corner_inset(
                                tree,
                                node,
                                has_v_bar_drag,
                                has_h_bar_drag,
                                screen_outer.right() - border_w,
                            )
                        } else if has_v_bar_drag && has_h_bar_drag {
                            6.0
                        } else {
                            0.0
                        };
                        let h_only_drag: bool = !has_v_bar_drag;
                        let track_margin: f32 =
                            if drag_axis == SCROLLBAR_AXIS_HORIZONTAL && h_only_drag {
                                4.0
                            } else {
                                3.0
                            };
                        if drag_axis == SCROLLBAR_AXIS_HORIZONTAL {
                            let track_x: f32 = screen_outer.get_x() + border_w + track_margin;
                            let track_w: f32 =
                                (inner_w - track_margin * 2.0 - corner_inset).max(16.0);
                            if max_x > 1.0 && track_w > 16.0 {
                                let ratio: f32 = (view_w / total_w.max(view_w)).clamp(0.0, 1.0);
                                let min_thumb_w: f32 = PaintPass::horizontal_scrollbar_min_thumb_w(
                                    has_v_bar_drag,
                                    track_w,
                                );
                                let thumb_w: f32 =
                                    safe_clamp_f32(track_w * ratio, min_thumb_w, track_w);
                                let travel: f32 = (track_w - thumb_w).max(1.0);
                                let clamped_grab: f32 = grab_offset.clamp(0.0, thumb_w);
                                let frac: f32 = ((pos.get_x() - track_x - clamped_grab) / travel)
                                    .clamp(0.0, 1.0);
                                let prev_x: f32 = layout_box.get_scroll_offset().get_x();
                                let next_x: f32 = frac * max_x;
                                let delta_x: f32 = next_x - prev_x;
                                let scroll_handler: Option<EventHandler> = if delta_x.abs() > 0.05 {
                                    node.get_handlers()
                                        .handler_for(&EventKind::Scroll(Point::new(delta_x, 0.0)))
                                } else {
                                    None
                                };
                                tree.set_scroll_offset(
                                    pressed_id,
                                    Point::new(next_x, layout_box.get_scroll_offset().get_y()),
                                );
                                if let Some(handler_val) = scroll_handler {
                                    out.push((
                                        handler_val,
                                        Event::new(
                                            pressed_id,
                                            EventKind::Scroll(Point::new(delta_x, 0.0)),
                                        ),
                                    ));
                                }
                            }
                        } else {
                            let track_y: f32 = screen_outer.get_y() + border_w + track_margin;
                            let track_h: f32 =
                                (inner_h - track_margin * 2.0 - corner_inset).max(16.0);
                            if let Some((cur_vy, total_h)) = node.virtual_scroll_metrics() {
                                let max_y: f32 = (total_h - view_h).max(0.0);
                                if max_y > 1.0 && track_h > 16.0 {
                                    let ratio: f32 = (view_h / total_h.max(view_h)).clamp(0.0, 1.0);
                                    let thumb_h: f32 = safe_clamp_f32(
                                        track_h * ratio,
                                        20.0_f32.min(track_h),
                                        track_h,
                                    );
                                    let travel: f32 = (track_h - thumb_h).max(1.0);
                                    let clamped_grab: f32 = grab_offset.clamp(0.0, thumb_h);
                                    let frac: f32 = ((pos.get_y() - track_y - clamped_grab)
                                        / travel)
                                        .clamp(0.0, 1.0);
                                    let delta_y: f32 = frac * max_y - cur_vy;
                                    if delta_y.abs() > 0.05
                                        && let Some(height_val) = node.get_handlers().handler_for(
                                            &EventKind::Scroll(Point::new(0.0, delta_y)),
                                        )
                                    {
                                        out.push((
                                            height_val,
                                            Event::new(
                                                pressed_id,
                                                EventKind::Scroll(Point::new(0.0, delta_y)),
                                            ),
                                        ));
                                    }
                                }
                            } else {
                                let total_h: f32 = layout_box.get_content_size().get_height();
                                let max_y: f32 = (total_h - view_h).max(0.0);
                                if max_y > 1.0 && track_h > 16.0 {
                                    let ratio: f32 = (view_h / total_h.max(view_h)).clamp(0.0, 1.0);
                                    let thumb_h: f32 = safe_clamp_f32(
                                        track_h * ratio,
                                        20.0_f32.min(track_h),
                                        track_h,
                                    );
                                    let travel: f32 = (track_h - thumb_h).max(1.0);
                                    let clamped_grab: f32 = grab_offset.clamp(0.0, thumb_h);
                                    let frac: f32 = ((pos.get_y() - track_y - clamped_grab)
                                        / travel)
                                        .clamp(0.0, 1.0);
                                    let prev_y: f32 = layout_box.get_scroll_offset().get_y();
                                    let next_y: f32 = frac * max_y;
                                    let delta_y: f32 = next_y - prev_y;
                                    let scroll_handler: Option<EventHandler> =
                                        if delta_y.abs() > 0.05 {
                                            node.get_handlers().handler_for(&EventKind::Scroll(
                                                Point::new(0.0, delta_y),
                                            ))
                                        } else {
                                            None
                                        };
                                    tree.set_scroll_offset(
                                        pressed_id,
                                        Point::new(layout_box.get_scroll_offset().get_x(), next_y),
                                    );
                                    if let Some(handler_val) = scroll_handler {
                                        out.push((
                                            handler_val,
                                            Event::new(
                                                pressed_id,
                                                EventKind::Scroll(Point::new(0.0, delta_y)),
                                            ),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    if let Some(sel_id) = text_sel_node {
                        let sel_is_input: bool =
                            tree.get_node(sel_id).is_some_and(|sel_node: &SceneNode| {
                                matches!(sel_node.get_kind(), NodeKind::Input(_))
                            });
                        if sel_is_input {
                            let drag_char: usize =
                                Self::hit_test_input_node_char(tree, sel_id, pos, native_metrics);
                            if let Some(sel_node) = tree.get_node_mut(sel_id)
                                && let NodeKind::Input(state) = sel_node.get_mut_kind()
                            {
                                state.set_caret_char_index(drag_char, true);
                                tree.mark_dirty(sel_id, DIRTY_PAINT | DIRTY_TEXT);
                            }
                        } else {
                            let (focus_node, focus_char): (NodeId, usize) = tree
                                .hit_test_selectable_scope(sel_id, pos)
                                .unwrap_or_else(|| {
                                    (
                                        sel_id,
                                        Self::hit_test_text_node_char(
                                            tree,
                                            sel_id,
                                            pos,
                                            native_metrics,
                                        ),
                                    )
                                });
                            tree.set_text_selection(Some(SelectionState::new(
                                sel_id,
                                text_sel_anchor,
                                focus_node,
                                focus_char,
                            )));
                        }
                    }
                    let hit: Option<NodeId> = if in_viewport {
                        layout_engine.hit_test(tree, pos)
                    } else {
                        None
                    };
                    if is_scrollbar_gesture || (!is_touch && !in_viewport) {
                        Self::sync_hover_chain(tree, None, show_desktop_scrollbar, out);
                    } else if !is_touch && pressed_opt.is_none() {
                        Self::sync_hover_chain(tree, hit, show_desktop_scrollbar, out);
                    }
                    let cursor_start: Option<NodeId> = if is_scrollbar_gesture {
                        None
                    } else if !is_touch {
                        pressed_opt.or(hit)
                    } else {
                        hit
                    };
                    let resolved_cursor: CursorIcon =
                        Self::resolve_cursor_for_node(tree, cursor_start);
                    if let Some(pid) = pressed_opt
                        && let Some(node) = tree.get_node(pid)
                        && let Some(span_height) = node
                            .get_handlers()
                            .handler_for(&EventKind::PointerMove(pos))
                    {
                        out.push((span_height, Event::new(pid, EventKind::PointerMove(pos))));
                    }
                    if !is_touch {
                        let mut move_walk: Option<NodeId> = hit;
                        let move_event_kind: EventKind = EventKind::PointerMove(pos);
                        while let Some(curr_id) = move_walk {
                            let Some(node) = tree.get_node(curr_id) else {
                                break;
                            };
                            if pressed_opt != Some(curr_id)
                                && let Some(handler) =
                                    node.get_handlers().handler_for(&move_event_kind)
                            {
                                out.push((
                                    handler,
                                    Event::new(curr_id, EventKind::PointerMove(pos)),
                                ));
                            }
                            if node.style_ref().paint_ref().get_stop_event_propagation() {
                                break;
                            }
                            move_walk = node.parent_id();
                        }
                    }
                    resolved_cursor
                },
                CursorIcon::Default,
            )
        };
        self.sync_cursor(next_cursor);
        self.invoke_reused_callbacks();
    }

    /// Walks ancestors from `start` until a non-default cursor, text input, selectable text, or event barrier is reached.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Active retained scene tree.
    /// - `Option<NodeId>` - Starting hit or captured-drag node identifier.
    ///
    /// # Returns
    ///
    /// - `CursorIcon` - Effective cursor icon for `start`.
    #[must_use]
    fn resolve_cursor_for_node(tree: &SceneTree, start: Option<NodeId>) -> CursorIcon {
        let mut resolved_cursor: CursorIcon = CursorIcon::Default;
        let mut has_selectable_text: bool = false;
        let mut cursor_walk: Option<NodeId> = start;
        while let Some(aid) = cursor_walk {
            let Some(node) = tree.get_node(aid) else {
                break;
            };
            if node.a11y_props_ref().is_some_and(A11yProps::get_disabled) {
                return CursorIcon::NotAllowed;
            }
            if let NodeKind::Input(input_state) = node.get_kind() {
                return if input_state.get_disabled() {
                    CursorIcon::NotAllowed
                } else {
                    CursorIcon::Text
                };
            }
            let node_cursor: CursorIcon = node.style_ref().get_paint().get_cursor();
            if node_cursor != CursorIcon::Default {
                resolved_cursor = node_cursor;
                break;
            }
            if matches!(node.get_kind(), NodeKind::Text(_)) && tree.is_node_selectable(aid) {
                has_selectable_text = true;
            }
            let is_cursor_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                || node.style_ref().layout_ref().get_position() == Position::Fixed
                || node.style_ref().paint_ref().get_stop_event_propagation()
                || PaintPass::is_dialog_barrier(node);
            if is_cursor_barrier {
                break;
            }
            cursor_walk = node.parent_id();
        }
        if resolved_cursor == CursorIcon::Default && has_selectable_text {
            CursorIcon::Text
        } else {
            resolved_cursor
        }
    }

    /// Re-evaluates the OS mouse cursor for the currently hovered node so reactive `disabled` or cursor transitions update immediately without waiting for pointer motion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    fn sync_hovered_mouse_cursor(&mut self) {
        if self.get_last_pointer_device() != PointerDevice::Mouse
            || !self.get_active_pointers().is_empty()
            || self.get_scrollbar_dragging()
        {
            return;
        }
        let next_cursor: CursorIcon = self.get_scene().with_read(
            |tree: &SceneTree| Self::resolve_cursor_for_node(tree, tree.get_focus().hovered_node()),
            CursorIcon::Default,
        );
        self.sync_cursor(next_cursor);
    }

    /// Updates `last_cursor` and queues `WindowCommand::SetCursor` only when `next_cursor` differs.
    ///
    /// # Arguments
    ///
    /// - `CursorIcon` - Target cursor icon.
    fn sync_cursor(&mut self, next_cursor: CursorIcon) {
        if next_cursor != self.get_last_cursor() {
            self.set_last_cursor(next_cursor);
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::SetCursor(wid, next_cursor));
        }
    }

    /// Recovers from stale single-pointer or cross-device contacts abandoned by OS interruptions before registering a new `PointerDown`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `u64` - Incoming primary pointer identifier.
    /// - `PointerDevice` - Incoming pointer device class.
    fn recover_stale_pointers_before_down(&mut self, pid: u64, device: PointerDevice) {
        if self.get_active_pointers().is_empty() {
            return;
        }
        if device == PointerDevice::Mouse || self.get_active_pointers().contains_key(&pid) {
            self.cancel_all_active_pointers();
            return;
        }
        let stale_ids: Vec<u64> = self
            .get_active_pointers()
            .keys()
            .copied()
            .filter(|existing_id: &u64| {
                let wrong_dev: bool = self.get_active_pointer_devices().get(existing_id)
                    == Some(&PointerDevice::Mouse);
                wrong_dev || self.get_gesture_arena().is_pointer_stale(*existing_id)
            })
            .collect();
        if stale_ids.len() == self.get_active_pointers().len() {
            self.cancel_all_active_pointers();
            return;
        }
        if !stale_ids.is_empty() {
            for stale_id in stale_ids.into_iter() {
                let _: Option<Point> = self.get_mut_active_pointers().remove(&stale_id);
                let _: Option<PointerDevice> =
                    self.get_mut_active_pointer_devices().remove(&stale_id);
                self.get_mut_gesture_arena().remove_pointer(stale_id);
            }
            self.publish_active_touches();
        }
        let origin_anchor_opt: Option<NodeId> =
            self.get_gesture_arena().origin_scroll_anchor_node();
        let active_owner_opt: Option<NodeId> = self.get_gesture_arena().active_owner_node();
        let origin_invisible: bool = self
            .get_gesture_arena()
            .origin_hit_node()
            .map(|id: NodeId| {
                self.get_scene().with_read(
                    |tree: &SceneTree| {
                        let hit_vis: bool = tree.is_node_visible(id);
                        let anchor_vis: bool =
                            origin_anchor_opt.is_some_and(|aid: NodeId| tree.is_node_visible(aid));
                        let owner_vis: bool =
                            active_owner_opt.is_some_and(|oid: NodeId| tree.is_node_visible(oid));
                        !hit_vis && !anchor_vis && !owner_vis
                    },
                    true,
                )
            })
            .unwrap_or(false);
        if origin_invisible && self.get_active_pointers().len() == 1 {
            self.cancel_all_active_pointers();
        }
    }

    /// Handles pointer press via `GestureArena` with stale-contact recovery, fling-arrest click suppression, Tier 0 overlay barriers, and direct-drag detection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `PointerEvent` - Incoming pointer press event.
    fn handle_pointer_down_event(&mut self, ptr: PointerEvent) {
        let pos: Point = ptr.get_position();
        let pid: u64 = ptr.get_pointer_id();
        if ptr.get_button() == PointerButton::Secondary {
            let viewport_size: Size = self.get_window_state().logical_size();
            let in_viewport: bool = Self::point_in_viewport(pos, viewport_size);
            self.set_pointer_inside_window(in_viewport);
            let scene: SceneHandle = self.get_scene().clone();
            let hit_layout: &LayoutEngine = self.get_layout_engine();
            let (callbacks, focused_changed): (Vec<(EventHandler, Event)>, bool) = scene
                .with_write(
                    |tree: &mut SceneTree| {
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        let mut did_focus: bool = false;
                        let hit: Option<NodeId> = if in_viewport {
                            hit_layout.hit_test(tree, pos)
                        } else {
                            None
                        };
                        let mut focus_walk: Option<NodeId> = hit;
                        while let Some(fid) = focus_walk {
                            let Some(fnode) = tree.get_node(fid) else {
                                break;
                            };
                            if let NodeKind::Input(state) = fnode.get_kind() {
                                if !state.get_disabled()
                                    && tree.get_focus().focused_node() != Some(fid)
                                {
                                    out.extend(tree.update_focus(Some(fid)));
                                    did_focus = true;
                                }
                                break;
                            }
                            if matches!(fnode.get_kind(), NodeKind::Portal)
                                || fnode.style_ref().layout_ref().get_position() == Position::Fixed
                            {
                                break;
                            }
                            focus_walk = fnode.parent_id();
                        }
                        let mut bubble: Option<NodeId> = hit;
                        while let Some(id) = bubble {
                            if let Some(node) = tree.get_node(id) {
                                let is_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                                    || node.style_ref().layout_ref().get_position()
                                        == Position::Fixed;
                                if let Some(handler) = node
                                    .get_handlers()
                                    .handler_for(&EventKind::ContextMenu(pos))
                                {
                                    out.push((
                                        handler,
                                        Event::new(id, EventKind::ContextMenu(pos)),
                                    ));
                                    break;
                                }
                                if is_barrier
                                    || node.style_ref().get_paint().get_stop_event_propagation()
                                {
                                    break;
                                }
                                bubble = node.parent_id();
                            } else {
                                break;
                            }
                        }
                        (out, did_focus)
                    },
                    (Vec::new(), false),
                );
            if focused_changed {
                self.sync_ime_focus();
            }
            self.invoke_callbacks(callbacks);
            return;
        }
        if ptr.get_device() == PointerDevice::Touch {
            self.set_last_pointer_device(PointerDevice::Touch);
            self.set_last_touch_event_ns(self.get_monotonic_clock_ns().max(1));
        } else {
            self.set_last_pointer_device(ptr.get_device());
        }
        self.prune_dead_or_hidden_gesture_targets();
        self.recover_stale_pointers_before_down(pid, ptr.get_device());
        let fling_vel: Point = self.get_scroll_velocity();
        let fling_speed: f32 = fling_vel.get_x().hypot(fling_vel.get_y());
        let fling_active: bool = fling_speed > GESTURE_FLING_TAP_STOP_SPEED_DP_S;
        let fling_target: Option<NodeId> = {
            let Self {
                touch_scroll_target,
                ..
            } = self;
            *touch_scroll_target
        };
        let prev_smooth_pending: Point = self.get_smooth_scroll_pending();
        let prev_smooth_vel: Point = self.get_smooth_scroll_velocity();
        let prev_smooth_target: Option<NodeId> = {
            let Self {
                smooth_scroll_target,
                ..
            } = self;
            *smooth_scroll_target
        };
        self.set_caret_blink_secs(0.0);
        self.set_scroll_velocity(Point::default());
        self.set_smooth_scroll_pending(Point::default());
        self.set_smooth_scroll_velocity(Point::default());
        self.set_smooth_scroll_target(None);
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_caret_visible(true);
            },
            (),
        );
        let _: Option<Point> = self.get_mut_active_pointers().insert(pid, pos);
        let _: Option<PointerDevice> = self
            .get_mut_active_pointer_devices()
            .insert(pid, ptr.get_device());
        self.get_mut_gesture_arena().record_pointer_activity(pid);
        self.publish_active_touches();
        if self.get_active_pointers().len() >= 2 {
            self.cancel_pressed_node_with_event();
            self.clear_hover_chain();
            self.get_mut_gesture_arena()
                .claim(ActiveGesture::Pinch, true);
            self.set_gesture_origin(None);
            self.set_gesture_suppressed(true);
            let next_base: f32 = self
                .active_pinch_span()
                .map(|(dist, _): (f32, Point)| dist)
                .unwrap_or(0.0);
            self.set_pinch_base_dist(next_base);
            self.set_touch_drag_pointer_id(None);
            self.set_touch_drag_origin(None);
            self.set_touch_drag_last(None);
            self.set_touch_dragging(false);
            self.set_touch_drag_travel(0.0);
            self.set_touch_scroll_axis(0);
            self.set_touch_vel_accum_delta(Point::default());
            self.clear_touch_vel_samples();
            self.set_touch_vel_idle_secs(0.0);
            self.set_touch_scroll_target(None);
            let _: bool = self.get_context().set_swipe_drag_offset(0.0);
            return;
        }
        if self.try_handle_touch_selection_down(pid, ptr.get_device(), pos) {
            return;
        }
        let started_ms: u64 = self.get_context().elapsed_ms();
        self.get_mut_gesture_arena()
            .begin_primary(pid, ptr.get_device(), pos, started_ms, false);
        self.set_gesture_origin(Some(pos));
        self.set_gesture_hold_secs(0.0);
        self.set_long_press_fired(false);
        if ptr.get_device() == PointerDevice::Touch || ptr.get_device() == PointerDevice::Stylus {
            self.set_touch_drag_pointer_id(Some(pid));
            self.set_touch_drag_origin(Some(pos));
            self.set_touch_drag_last(Some(pos));
            self.set_touch_dragging(false);
            self.set_touch_drag_travel(0.0);
            self.set_touch_scroll_axis(0);
            self.set_touch_vel_accum_delta(Point::default());
            self.clear_touch_vel_samples();
            self.set_touch_vel_idle_secs(0.0);
            self.set_scroll_fling_pos(pos);
            let locked: Option<NodeId> = self.resolve_touch_scroll_target(pos);
            self.set_touch_scroll_target(locked);
        } else {
            self.set_touch_drag_pointer_id(None);
            self.set_touch_drag_origin(None);
            self.set_touch_drag_last(None);
            self.set_touch_dragging(false);
            self.set_touch_drag_travel(0.0);
            self.set_touch_scroll_axis(0);
            self.set_touch_vel_accum_delta(Point::default());
            self.clear_touch_vel_samples();
            self.set_touch_vel_idle_secs(0.0);
            self.set_touch_scroll_target(None);
        }
        let prev_click_node: Option<NodeId> = {
            let Self {
                text_last_click_node,
                ..
            } = self;
            *text_last_click_node
        };
        let prev_click_pos: Option<Point> = {
            let Self {
                text_last_click_pos,
                ..
            } = self;
            *text_last_click_pos
        };
        let prev_click_age: f32 = self.get_text_last_click_age_secs();
        let prev_click_count: u8 = self.get_text_click_count();
        let show_desktop_scrollbar: bool = self.shows_desktop_scrollbars();
        let defer_focus_for_scroll_priority: bool = ptr.get_device() != PointerDevice::Mouse;
        let scene: SceneHandle = self.get_scene().clone();
        let is_headless: bool = self.platform_kind() == PlatformKind::Headless;
        let native_metrics: (bool, f32) =
            (!is_headless, self.get_window_state().get_scale_factor());
        {
            let Self {
                input_caret_goal_x, ..
            } = self;
            *input_caret_goal_x = None;
        }
        let viewport_size: Size = self.get_window_state().logical_size();
        let in_viewport: bool = Self::point_in_viewport(pos, viewport_size);
        self.set_pointer_inside_window(in_viewport);
        let mut scrollbar_grab_offset: f32 = 0.0;
        let mut scrollbar_hit_thumb: bool = false;
        let mut scrollbar_track_scroll: Option<(NodeId, Point)> = None;
        let hit_layout: &LayoutEngine = self.get_layout_engine();
        let plan: PointerDownPlan = scene.with_write(
            |tree: &mut SceneTree| {
                let hit: Option<NodeId> = if in_viewport {
                    hit_layout.hit_test(tree, pos)
                } else {
                    None
                };
                let arrested_fling: bool = fling_active
                    && match fling_target {
                        Some(target_id) => Self::has_ancestor(tree, hit, target_id),
                        None => ptr.get_device() != PointerDevice::Mouse,
                    };
                let overlay_barrier: Option<NodeId> = GestureArena::find_overlay_barrier(tree, hit);
                let origin_scroll_anchor: Option<NodeId> =
                    GestureArena::find_scroll_anchor(tree, hit);
                let mut scrollbar_target: Option<(NodeId, u8)> = None;
                if ptr.get_device() != PointerDevice::Touch && show_desktop_scrollbar {
                    let hit_is_interactive: bool = hit.is_some_and(|hid: NodeId| {
                        let mut cur: Option<NodeId> = Some(hid);
                        while let Some(nid) = cur {
                            let Some(item_count) = tree.get_node(nid) else {
                                break;
                            };
                            if item_count.layout_ref().get_overflow() == Overflow::Scroll {
                                break;
                            }
                            if item_count
                                .get_handlers()
                                .has_handler_for(&EventKind::Click(pos))
                                || item_count.get_interaction().get_focusable()
                                || matches!(item_count.get_kind(), NodeKind::Input(_))
                            {
                                return true;
                            }
                            cur = item_count.parent_id();
                        }
                        false
                    });
                    let sb_hit_zone: f32 = if hit_is_interactive { 6.0 } else { 8.0 };
                    let mut sb_walk: Option<NodeId> = hit;
                    while let Some(aid) = sb_walk {
                        let next_parent: Option<NodeId> =
                            tree.get_node(aid).and_then(SceneNode::parent_id);
                        let is_barrier: bool = tree
                            .get_node(aid)
                            .map(|scene_node: &SceneNode| {
                                matches!(scene_node.get_kind(), NodeKind::Portal)
                                    || scene_node.style_ref().layout_ref().get_position() == Position::Fixed
                            })
                            .unwrap_or(false);
                        if let Some(node) = tree.get_node(aid)
                            && node.layout_ref().get_overflow() == Overflow::Scroll
                        {
                            let layout_box: LayoutBox = node.get_layout_box();
                            let border_w: f32 =
                                node.style_ref().get_paint().get_border().get_width();
                            let screen_outer: Rect = tree
                                .node_screen_bounds(aid)
                                .unwrap_or_else(|| layout_box.get_bounds());
                            let inner_right: f32 = screen_outer.right() - border_w;
                            let inner_bottom: f32 = screen_outer.bottom() - border_w;
                            let inner_w: f32 = (screen_outer.get_width() - border_w * 2.0).max(1.0);
                            let inner_h: f32 =
                                (screen_outer.get_height() - border_w * 2.0).max(1.0);
                            let view_w: f32 = layout_box.get_content_bounds().get_width().max(1.0);
                            let view_h: f32 = layout_box.get_content_bounds().get_height().max(1.0);
                            let (cur_vy, total_h): (f32, f32) =
                                match node.virtual_scroll_metrics() {
                                    Some((vy, vh)) => (vy, vh),
                                    None => (
                                        layout_box.get_scroll_offset().get_y(),
                                        layout_box.get_content_size().get_height(),
                                    ),
                                };
                            let total_w: f32 = layout_box.get_content_size().get_width();
                            let max_x: f32 = (total_w - view_w).max(0.0);
                            let max_y: f32 = (total_h - view_h).max(0.0);
                            let has_v_bar: bool = max_y > 1.0 && screen_outer.get_height() > 24.0;
                            let has_h_bar: bool = max_x > 1.0
                                && screen_outer.get_width() > 24.0
                                && screen_outer.get_height() >= 16.0;
                            let h_sb_hit_zone: f32 = if !has_v_bar { 12.0 } else { sb_hit_zone };
                            let corner_inset: f32 = if has_v_bar && has_h_bar { 6.0 } else { 0.0 };
                            if has_v_bar
                                && pos.get_x() >= inner_right - sb_hit_zone
                                && pos.get_x() <= screen_outer.right()
                                && (!has_h_bar || pos.get_y() < inner_bottom - h_sb_hit_zone)
                            {
                                let track_margin: f32 = 3.0;
                                let track_y: f32 = screen_outer.get_y() + border_w + track_margin;
                                let track_h: f32 =
                                    (inner_h - track_margin * 2.0 - corner_inset).max(16.0);
                                let ratio: f32 = (view_h / total_h.max(view_h)).clamp(0.0, 1.0);
                                let thumb_h: f32 = safe_clamp_f32(
                                    track_h * ratio,
                                    20.0_f32.min(track_h),
                                    track_h,
                                );
                                let travel: f32 = (track_h - thumb_h).max(1.0);
                                let cur_frac: f32 = (cur_vy / max_y).clamp(0.0, 1.0);
                                let thumb_start: f32 = track_y + (track_h - thumb_h) * cur_frac;
                                let thumb_end: f32 = thumb_start + thumb_h;
                                if pos.get_y() >= thumb_start && pos.get_y() <= thumb_end {
                                    scrollbar_grab_offset = pos.get_y() - thumb_start;
                                    scrollbar_hit_thumb = true;
                                } else {
                                    let target_frac: f32 = ((pos.get_y() - track_y - thumb_h * 0.5)
                                        / travel)
                                        .clamp(0.0, 1.0);
                                    let delta_to_click: f32 = target_frac * max_y - cur_vy;
                                    let step_y: f32 = if is_headless {
                                        delta_to_click
                                    } else {
                                        let page_limit: f32 =
                                            (view_h * SCROLLBAR_TRACK_PAGE_RATIO).max(48.0);
                                        delta_to_click.clamp(-page_limit, page_limit)
                                    };
                                    scrollbar_track_scroll = Some((aid, Point::new(0.0, step_y)));
                                }
                                scrollbar_target = Some((aid, SCROLLBAR_AXIS_VERTICAL));
                                break;
                            }
                            let mut visible_h_bottom: f32 = inner_bottom;
                            let mut clip_anc: Option<NodeId> = node.parent_id();
                            while let Some(cid) = clip_anc {
                                if let Some(anc_node) = tree.get_node(cid) {
                                    if matches!(
                                        anc_node.layout_ref().get_overflow(),
                                        Overflow::Hidden | Overflow::Scroll
                                    ) && let Some(anc_rect) = tree.node_screen_bounds(cid)
                                    {
                                        let anc_bw: f32 = anc_node
                                            .style_ref()
                                            .get_paint()
                                            .get_border()
                                            .get_width();
                                        visible_h_bottom =
                                            visible_h_bottom.min(anc_rect.bottom() - anc_bw);
                                    }
                                    clip_anc = anc_node.parent_id();
                                } else {
                                    break;
                                }
                            }
                            let h_corner_inset: f32 = PaintPass::horizontal_scrollbar_corner_inset(
                                tree,
                                node,
                                has_v_bar,
                                has_h_bar,
                                inner_right,
                            );
                            if has_h_bar
                                && visible_h_bottom > screen_outer.get_y() + 12.0
                                && pos.get_y() >= visible_h_bottom - h_sb_hit_zone
                                && pos.get_y() <= visible_h_bottom + border_w
                                && (h_corner_inset <= 0.0
                                    || pos.get_x() < inner_right - h_corner_inset)
                            {
                                let track_margin: f32 = if !has_v_bar { 4.0 } else { 3.0 };
                                let track_x: f32 = screen_outer.get_x() + border_w + track_margin;
                                let track_w: f32 =
                                    (inner_w - track_margin * 2.0 - h_corner_inset).max(16.0);
                                let ratio: f32 = (view_w / total_w.max(view_w)).clamp(0.0, 1.0);
                                let min_thumb_w: f32 =
                                    PaintPass::horizontal_scrollbar_min_thumb_w(has_v_bar, track_w);
                                let thumb_w: f32 = safe_clamp_f32(track_w * ratio, min_thumb_w, track_w);
                                let travel: f32 = (track_w - thumb_w).max(1.0);
                                let cur_hx: f32 = layout_box.get_scroll_offset().get_x();
                                let cur_frac: f32 = (cur_hx / max_x).clamp(0.0, 1.0);
                                let thumb_start: f32 = track_x + (track_w - thumb_w) * cur_frac;
                                let thumb_end: f32 = thumb_start + thumb_w;
                                if pos.get_x() >= thumb_start && pos.get_x() <= thumb_end {
                                    scrollbar_grab_offset = pos.get_x() - thumb_start;
                                    scrollbar_hit_thumb = true;
                                } else {
                                    let target_frac: f32 = ((pos.get_x() - track_x - thumb_w * 0.5)
                                        / travel)
                                        .clamp(0.0, 1.0);
                                    let delta_to_click: f32 = target_frac * max_x - cur_hx;
                                    let step_x: f32 = if is_headless {
                                        delta_to_click
                                    } else {
                                        let page_limit: f32 =
                                            (view_w * SCROLLBAR_TRACK_PAGE_RATIO).max(48.0);
                                        delta_to_click.clamp(-page_limit, page_limit)
                                    };
                                    scrollbar_track_scroll = Some((aid, Point::new(step_x, 0.0)));
                                }
                                scrollbar_target = Some((aid, SCROLLBAR_AXIS_HORIZONTAL));
                                break;
                            }
                        }
                        if is_barrier {
                            break;
                        }
                        sb_walk = next_parent;
                    }
                }
                let mut hover_out: Vec<(EventHandler, Event)> = Vec::new();
                let next_down_hover: Option<NodeId> = if scrollbar_target.is_some()
                    || ptr.get_device() == PointerDevice::Touch
                    || ptr.get_device() == PointerDevice::Stylus
                {
                    None
                } else {
                    hit
                };
                Self::sync_hover_chain(tree, next_down_hover, show_desktop_scrollbar, &mut hover_out);
                let sb_callbacks: Vec<(EventHandler, Event)> = hover_out;
                if let Some((sb_id, sb_axis)) = scrollbar_target {
                    tree.get_mut_focus().set_pressed(Some(sb_id));
                    if let Some(sb_node) = tree.get_node_mut(sb_id) {
                        sb_node.get_mut_interaction().set_pressed(true);
                    }
                    tree.mark_dirty_paint_only(sb_id, DIRTY_PAINT);
                    return PointerDownPlan {
                        callbacks: sb_callbacks,
                        scrollbar_axis: sb_axis,
                        scrollbar_node: Some(sb_id),
                        tapped_enabled_input: false,
                        text_sel_started: None,
                        origin_hit: hit,
                        origin_scroll_anchor,
                        press_target: Some(sb_id),
                        direct_drag_target: None,
                        overlay_barrier,
                        route_swipe_allowed: false,
                        suppress_global_gestures: true,
                        arrested_fling: false,
                        deferred_focus_active: false,
                        deferred_focus_target: None,
                    };
                }
                let mut focus_target: Option<NodeId> = None;
                let mut press_target: Option<NodeId> = None;
                let mut direct_drag_target: Option<NodeId> = None;
                let mut saw_scroll_box: bool = false;
                let mut has_canvas: bool = false;
                let mut stops_event_prop: bool = false;
                let mut target_walk: Option<NodeId> = hit;
                while let Some(aid) = target_walk {
                    if let Some(node) = tree.get_node(aid) {
                        let is_scrim: bool = matches!(node.get_kind(), NodeKind::Portal)
                            || node.layout_ref().get_position() == Position::Fixed;
                        let is_backdrop: bool =
                            is_scrim || PaintPass::is_portal_child_backdrop(tree, node);
                        let is_dialog: bool = PaintPass::is_dialog_barrier(node);
                        let is_canvas: bool = matches!(node.get_kind(), NodeKind::Canvas(_));
                        let has_ptr_down: bool = node
                            .get_handlers()
                            .has_handler_for(&EventKind::PointerDown(pos));
                        let has_ptr_move: bool = node
                            .get_handlers()
                            .has_handler_for(&EventKind::PointerMove(pos));
                        let stops_scroll: bool =
                            node.style_ref().get_paint().get_stop_scroll_propagation();
                        let is_interactive_canvas: bool =
                            is_canvas && (stops_scroll || (has_ptr_down && has_ptr_move));
                        if is_interactive_canvas {
                            has_canvas = true;
                        }
                        let has_click: bool = node
                            .get_handlers()
                            .has_handler_for(&EventKind::Click(pos));
                        let is_slider_role: bool = node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Slider);
                        let permits_direct_drag: bool =
                            stops_scroll || (is_slider_role || !has_click);
                        let is_direct_drag_handler: bool =
                            has_ptr_down && has_ptr_move && permits_direct_drag;
                        if direct_drag_target.is_none()
                            && (is_interactive_canvas
                                || (is_direct_drag_handler
                                    && (!saw_scroll_box || hit == Some(aid))))
                        {
                            direct_drag_target = Some(aid);
                        }
                        if node_scroll_metrics(node).get_is_scroll_box() {
                            saw_scroll_box = true;
                        }
                        if node.style_ref().get_paint().get_stop_event_propagation() {
                            stops_event_prop = true;
                        }
                        if !arrested_fling
                            && focus_target.is_none()
                            && node.get_interaction().get_focusable()
                            && (!is_backdrop || hit == Some(aid))
                        {
                            focus_target = Some(aid);
                        }
                        if (!arrested_fling || is_interactive_canvas)
                            && press_target.is_none()
                            && (!is_backdrop || hit == Some(aid))
                            && (has_ptr_down
                                || has_click
                                || node.style_ref().get_paint().get_cursor() == CursorIcon::Pointer)
                        {
                            press_target = Some(aid);
                        }
                        let hit_barrier: bool = is_scrim || is_dialog;
                        if hit_barrier || stops_event_prop {
                            break;
                        }
                        target_walk = node.parent_id();
                    } else {
                        break;
                    }
                }
                let hit_enabled_input: bool = focus_target
                    .and_then(|fid: NodeId| tree.get_node(fid))
                    .map(|target_node: &SceneNode| {
                        matches!(target_node.get_kind(), NodeKind::Input(input_val) if !input_val.get_disabled())
                    })
                    .unwrap_or(false);
                let mut started_sel: Option<(NodeId, usize, u8, bool)> = None;
                if !arrested_fling
                    && ptr.get_button() == PointerButton::Primary
                    && ptr.get_device() == PointerDevice::Mouse
                    && let Some(hit_id) = hit
                    && tree.is_node_selectable(hit_id)
                {
                    let press_outside_sel_scope: bool =
                        match (press_target, tree.selectable_scope_root(hit_id)) {
                            (None, _) => true,
                            (Some(pt), Some((scope_root, _))) => {
                                let mut anc: Option<NodeId> =
                                    tree.get_node(scope_root).and_then(SceneNode::parent_id);
                                let mut found: bool = false;
                                while let Some(cur) = anc {
                                    if cur == pt {
                                        found = true;
                                        break;
                                    }
                                    anc = tree.get_node(cur).and_then(SceneNode::parent_id);
                                }
                                found
                            }
                            (Some(_), None) => false,
                        };
                    let resolved_hit: Option<(NodeId, String, bool, usize)> =
                        tree.get_node(hit_id).and_then(|node_entry: &SceneNode| {
                            if let NodeKind::Text(content) = node_entry.get_kind() {
                                let ch: usize = Self::hit_test_text_node_char(
                                    tree,
                                    hit_id,
                                    pos,
                                    native_metrics,
                                );
                                Some((
                                    hit_id,
                                    content.clone(),
                                    node_entry.style_ref().get_text().get_selectable(),
                                    ch,
                                ))
                            } else if press_outside_sel_scope {
                                let (scoped_id, ch): (NodeId, usize) =
                                    tree.hit_test_selectable_scope(hit_id, pos)?;
                                let scoped_node: &SceneNode = tree.get_node(scoped_id)?;
                                if let NodeKind::Text(content) = scoped_node.get_kind() {
                                    Some((scoped_id, content.clone(), false, ch))
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        });
                    if let Some((target_text_id, content, explicit_self, char_idx)) = resolved_hit
                        && (explicit_self || press_outside_sel_scope)
                    {
                        let effective_mode: TextSelectMode =
                            tree.effective_text_select_mode(target_text_id);
                        if effective_mode == TextSelectMode::All {
                            if tree.select_all_text(target_text_id) {
                                started_sel = Some((target_text_id, 0, 1, false));
                            }
                        } else {
                            let same_spot: bool = prev_click_node == Some(target_text_id)
                                && prev_click_age <= TEXT_MULTI_CLICK_MAX_SECS
                                && prev_click_pos
                                    .map(|point_coords: Point| {
                                        (point_coords.get_x() - pos.get_x()).hypot(point_coords.get_y() - pos.get_y())
                                            <= TEXT_MULTI_CLICK_MAX_DIST_DP
                                    })
                                    .unwrap_or(false);
                            let click_count: u8 = if same_spot {
                                if prev_click_count >= 3 {
                                    1
                                } else {
                                    prev_click_count + 1
                                }
                            } else {
                                1
                            };
                            if click_count == 1 {
                                tree.set_text_selection(Some(SelectionState::single(
                                    target_text_id,
                                    char_idx,
                                    char_idx,
                                )));
                                started_sel = Some((target_text_id, char_idx, 1, true));
                            } else if click_count == 2 {
                                let (ws, we): (usize, usize) =
                                    word_bounds_at_char(content.as_str(), char_idx);
                                tree.set_text_selection(Some(SelectionState::single(
                                    target_text_id,
                                    ws,
                                    we,
                                )));
                                started_sel = Some((target_text_id, ws, 2, false));
                            } else {
                                let _: bool = tree.select_line_text(target_text_id);
                                started_sel = Some((target_text_id, 0, 3, false));
                            }
                        }
                    } else if press_target.is_none() || hit_enabled_input {
                        tree.clear_text_selection();
                    }
                } else if press_target.is_none() || hit_enabled_input {
                    tree.clear_text_selection();
                }
                let mut out: Vec<(EventHandler, Event)> = sb_callbacks;
                let deferred_focus_active: bool = !arrested_fling
                    && defer_focus_for_scroll_priority
                    && direct_drag_target.is_none();
                if !arrested_fling && !deferred_focus_active {
                    out.extend(tree.update_focus(focus_target));
                    if hit_enabled_input && let Some(fid) = focus_target {
                        let clicked_char: usize =
                            Self::hit_test_input_node_char(tree, fid, pos, native_metrics);
                        let same_spot: bool = prev_click_node == Some(fid)
                            && prev_click_age <= TEXT_MULTI_CLICK_MAX_SECS
                            && prev_click_pos
                                .map(|point_coords: Point| {
                                    (point_coords.get_x() - pos.get_x())
                                        .hypot(point_coords.get_y() - pos.get_y())
                                        <= TEXT_MULTI_CLICK_MAX_DIST_DP
                                })
                                .unwrap_or(false);
                        let click_count: u8 = if same_spot {
                            if prev_click_count >= 3 {
                                1
                            } else {
                                prev_click_count + 1
                            }
                        } else {
                            1
                        };
                        let is_mouse: bool = ptr.get_device() == PointerDevice::Mouse;
                        if let Some(node) = tree.get_node_mut(fid)
                            && let NodeKind::Input(state) = node.get_mut_kind()
                        {
                            if click_count == 1 {
                                state.set_caret_char_index(
                                    clicked_char,
                                    ptr.get_modifiers().get_shift(),
                                );
                                started_sel = Some((fid, clicked_char, 1, is_mouse));
                            } else if click_count == 2 {
                                state.select_word_at_char(clicked_char);
                                started_sel = Some((fid, clicked_char, 2, false));
                            } else {
                                state.select_line_at_char(clicked_char);
                                started_sel = Some((fid, 0, 3, false));
                            }
                            tree.mark_dirty(fid, DIRTY_PAINT | DIRTY_TEXT);
                        }
                    }
                }
                tree.get_mut_focus().set_pressed(press_target);
                if let Some(id) = press_target {
                    if let Some(node) = tree.get_node_mut(id) {
                        node.get_mut_interaction().set_pressed(true);
                        if let Some(span_height) = node
                            .get_handlers()
                            .handler_for(&EventKind::PointerDown(pos))
                        {
                            out.push((span_height, Event::new(id, EventKind::PointerDown(pos))));
                        }
                    }
                    tree.mark_dirty_paint_only(id, DIRTY_PAINT);
                }
                let suppress_global: bool =
                    has_canvas || direct_drag_target.is_some() || stops_event_prop;
                let route_swipe_allowed: bool = !suppress_global && overlay_barrier.is_none();
                PointerDownPlan {
                    callbacks: out,
                    scrollbar_axis: SCROLLBAR_AXIS_NONE,
                    scrollbar_node: None,
                    tapped_enabled_input: hit_enabled_input,
                    text_sel_started: started_sel,
                    origin_hit: hit,
                    origin_scroll_anchor,
                    press_target,
                    direct_drag_target,
                    overlay_barrier,
                    route_swipe_allowed,
                    suppress_global_gestures: suppress_global,
                    arrested_fling,
                    deferred_focus_active,
                    deferred_focus_target: focus_target,
                }
            },
            PointerDownPlan::default(),
        );
        self.set_gesture_suppressed(plan.suppress_global_gestures);
        let active_thumb_drag: bool =
            plan.scrollbar_axis != SCROLLBAR_AXIS_NONE && scrollbar_hit_thumb;
        self.set_scrollbar_dragging(active_thumb_drag);
        self.set_scrollbar_drag_axis(if active_thumb_drag {
            plan.scrollbar_axis
        } else {
            SCROLLBAR_AXIS_NONE
        });
        self.set_scrollbar_grab_offset(if active_thumb_drag {
            scrollbar_grab_offset
        } else {
            0.0
        });
        if ptr.get_device() == PointerDevice::Mouse && !active_thumb_drag {
            let down_start: Option<NodeId> = plan.press_target.or(plan.origin_hit);
            let down_cursor: CursorIcon = self.get_scene().with_read(
                |tree: &SceneTree| Self::resolve_cursor_for_node(tree, down_start),
                CursorIcon::Default,
            );
            self.sync_cursor(down_cursor);
        }
        if let Some((sb_id, track_delta)) = scrollbar_track_scroll {
            if self.platform_kind() == PlatformKind::Headless {
                let _: ScrollDispatchOutcome =
                    self.handle_scroll_on_target(track_delta, Some(sb_id), pos, false);
            } else {
                if prev_smooth_target == Some(sb_id) {
                    self.set_smooth_scroll_pending(prev_smooth_pending);
                    self.set_smooth_scroll_velocity(prev_smooth_vel);
                }
                self.enqueue_smooth_scroll(
                    track_delta,
                    pos,
                    Some(sb_id),
                    SMOOTH_SCROLL_MAX_PENDING_DP,
                );
            }
        }
        if plan.arrested_fling {
            self.get_mut_gesture_arena().set_arrested_fling(true);
            self.get_mut_gesture_arena().set_suppress_click(true);
        }
        self.get_mut_gesture_arena().bind_targets(
            plan.origin_hit,
            plan.origin_scroll_anchor,
            plan.press_target,
            plan.direct_drag_target,
            plan.overlay_barrier,
            plan.route_swipe_allowed,
        );
        if plan.deferred_focus_active && plan.scrollbar_node.is_none() {
            self.get_mut_gesture_arena().set_pending_focus(
                plan.deferred_focus_target,
                pos,
                plan.tapped_enabled_input,
            );
        }
        if let Some(sb_id) = plan.scrollbar_node {
            self.get_mut_gesture_arena()
                .claim(ActiveGesture::ScrollbarDrag(sb_id), true);
        } else if let Some((sel_id, anchor_char, clicks, drag_active)) = plan.text_sel_started {
            self.set_text_selecting_node(if drag_active { Some(sel_id) } else { None });
            self.set_text_select_anchor_char(anchor_char);
            self.set_text_click_count(clicks);
            self.set_text_last_click_node(Some(sel_id));
            self.set_text_last_click_pos(Some(pos));
            self.set_text_last_click_age_secs(0.0);
            self.set_gesture_suppressed(true);
            if drag_active {
                self.get_mut_gesture_arena()
                    .claim(ActiveGesture::TextSelection(sel_id), false);
            }
        } else {
            self.set_text_selecting_node(None);
            self.set_text_click_count(0);
            self.set_text_last_click_node(None);
            self.set_text_last_click_pos(None);
            if let Some(drag_id) = plan.direct_drag_target {
                let is_canvas: bool = self.get_scene().with_read(
                    |tree: &SceneTree| {
                        tree.get_node(drag_id)
                            .map(|normal_vec: &SceneNode| {
                                matches!(normal_vec.get_kind(), NodeKind::Canvas(_))
                            })
                            .unwrap_or(false)
                    },
                    false,
                );
                if is_canvas {
                    self.get_mut_gesture_arena()
                        .claim(ActiveGesture::DirectDrag(drag_id), false);
                }
            }
        }
        if !plan.deferred_focus_active && !plan.arrested_fling {
            self.sync_ime_focus_forced(plan.tapped_enabled_input);
        }
        self.invoke_callbacks(plan.callbacks);
    }

    /// Handles pointer release via `GestureArena`, launching inertial fling, suppressing clicks after scroll/swipe/fling-arrest, and enforcing Tier 0 overlay barriers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `PointerEvent` - Incoming pointer release event.
    fn handle_pointer_up_event(&mut self, ptr: PointerEvent) {
        let pos: Point = ptr.get_position();
        let pid: u64 = ptr.get_pointer_id();
        if ptr.get_button() == PointerButton::Secondary {
            return;
        }
        if ptr.get_device() == PointerDevice::Touch {
            self.set_last_pointer_device(PointerDevice::Touch);
            self.set_last_touch_event_ns(self.get_monotonic_clock_ns().max(1));
        } else {
            self.set_last_pointer_device(ptr.get_device());
        }
        let had_active_pointer: bool = self.get_mut_active_pointers().remove(&pid).is_some();
        let _: Option<PointerDevice> = self.get_mut_active_pointer_devices().remove(&pid);
        self.get_mut_gesture_arena().remove_pointer(pid);
        self.publish_active_touches();
        if !self.get_active_pointers().is_empty() {
            self.sync_remaining_pointer_state();
            return;
        }
        let touch_sel_pid: Option<u64> = {
            let Self {
                touch_sel_drag_pointer_id,
                ..
            } = self;
            *touch_sel_drag_pointer_id
        };
        if touch_sel_pid == Some(pid) {
            self.finish_touch_selection_pointer_up(pos);
            return;
        }
        let active_before: ActiveGesture = self.get_gesture_arena().get_active();
        let arena_suppress_click: bool = self.get_gesture_arena().get_suppress_click();
        let arrested_fling: bool = self.get_gesture_arena().get_arrested_fling();
        let arena_origin: Point = self.get_gesture_arena().get_origin();
        let origin_hit: Option<NodeId> = self.get_gesture_arena().origin_hit_node();
        let origin_scroll_anchor: Option<NodeId> =
            self.get_gesture_arena().origin_scroll_anchor_node();
        let pending_focus: Option<(Option<NodeId>, Point, bool)> =
            self.get_mut_gesture_arena().take_pending_focus();
        let origin_opt: Option<Point> = {
            let Self { gesture_origin, .. } = self;
            *gesture_origin
        };
        let suppressed: bool = self.get_gesture_suppressed();
        self.get_mut_gesture_arena().reset_sequence();
        self.set_gesture_origin(None);
        self.set_gesture_suppressed(false);
        self.set_pinch_base_dist(0.0);
        self.set_gesture_hold_secs(0.0);
        let long_fired: bool = self.get_long_press_fired();
        self.set_long_press_fired(false);
        let _: bool = self.get_context().set_swipe_drag_offset(0.0);
        let dx: f32 = pos.get_x() - arena_origin.get_x();
        let dy: f32 = pos.get_y() - arena_origin.get_y();
        let dist: f32 = dx.hypot(dy);
        let is_scroll_winner: bool = matches!(
            active_before,
            ActiveGesture::VerticalScroll(_) | ActiveGesture::HorizontalScroll(_)
        );
        let is_non_click_winner: bool = is_scroll_winner
            || matches!(
                active_before,
                ActiveGesture::RouteSwipe | ActiveGesture::ScrollbarDrag(_) | ActiveGesture::Pinch
            );
        if active_before == ActiveGesture::RouteSwipe {
            let is_horiz_swipe: bool = dx.abs() >= SWIPE_MIN_DISTANCE_DP
                && dx.abs() >= dy.abs() * SWIPE_DIRECTION_RATIO
                && dy.abs() <= SWIPE_MAX_CROSS_AXIS_DP;
            if is_horiz_swipe {
                let swipe_kind: GestureEventKind = if dx > 0.0 {
                    GestureEventKind::SwipeRight
                } else {
                    GestureEventKind::SwipeLeft
                };
                self.emit_gesture(swipe_kind, arena_origin, pos, 1.0, 1, ptr.get_device());
            } else {
                self.emit_gesture(
                    GestureEventKind::Pan,
                    arena_origin,
                    pos,
                    1.0,
                    1,
                    ptr.get_device(),
                );
            }
        } else if active_before == ActiveGesture::Pending
            && let Some(origin) = origin_opt
            && !long_fired
            && !suppressed
            && !arrested_fling
            && !arena_suppress_click
        {
            if dist <= GESTURE_TOUCH_SLOP_DP {
                let prev_tap: Option<Point> = {
                    let Self { last_tap_pos, .. } = self;
                    *last_tap_pos
                };
                let is_double: bool = self.get_last_tap_age_secs() <= 0.35
                    && prev_tap
                        .map(|point_coords: Point| {
                            (point_coords.get_x() - pos.get_x())
                                .hypot(point_coords.get_y() - pos.get_y())
                                <= 28.0
                        })
                        .unwrap_or(false);
                if is_double {
                    self.set_last_tap_pos(None);
                    self.set_last_tap_age_secs(10.0);
                    self.emit_gesture(
                        GestureEventKind::DoubleTap,
                        origin,
                        pos,
                        1.0,
                        1,
                        ptr.get_device(),
                    );
                } else {
                    self.set_last_tap_pos(Some(pos));
                    self.set_last_tap_age_secs(0.0);
                    self.emit_gesture(GestureEventKind::Tap, origin, pos, 1.0, 1, ptr.get_device());
                }
            } else {
                let h_scroll_claims: bool = self.get_scene().with_read(
                    |tree: &SceneTree| {
                        let start_node: Option<NodeId> = origin_hit
                            .filter(|id: &NodeId| tree.is_node_visible(*id))
                            .or_else(|| {
                                origin_scroll_anchor.filter(|id: &NodeId| tree.is_node_visible(*id))
                            });
                        GestureArena::find_horizontal_scroll_winner(tree, start_node, dx).is_some()
                    },
                    false,
                );
                let is_horiz_swipe: bool = !h_scroll_claims
                    && dx.abs() >= SWIPE_MIN_DISTANCE_DP
                    && dx.abs() >= dy.abs() * SWIPE_DIRECTION_RATIO
                    && dy.abs() <= SWIPE_MAX_CROSS_AXIS_DP;
                if is_horiz_swipe {
                    let swipe_kind: GestureEventKind = if dx > 0.0 {
                        GestureEventKind::SwipeRight
                    } else {
                        GestureEventKind::SwipeLeft
                    };
                    self.emit_gesture(swipe_kind, origin, pos, 1.0, 1, ptr.get_device());
                }
            }
        }
        let drag_travel: f32 = self.get_touch_drag_travel();
        if is_scroll_winner
            && ptr.get_device() != PointerDevice::Mouse
            && drag_travel >= TOUCH_MIN_FLING_DRAG_DP
        {
            let pending_accum: Point = self.get_touch_vel_accum_delta();
            let release_vel: Point = self.compute_touch_release_velocity(pending_accum);
            self.set_scroll_velocity(release_vel);
            if release_vel.get_x().hypot(release_vel.get_y()) <= 0.0 {
                self.set_touch_scroll_target(None);
            }
        } else {
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
        }
        let was_text_selecting: bool = {
            let Self {
                text_selecting_node,
                ..
            } = self;
            text_selecting_node.is_some()
        };
        let selected_non_empty: bool = self.get_scene().get_selected_text().is_some();
        let text_sel_active: bool = was_text_selecting || self.get_text_click_count() >= 2;
        let touch_moved_past_slop: bool =
            ptr.get_device() != PointerDevice::Mouse && dist > GESTURE_TOUCH_SLOP_DP;
        let suppress_click: bool = is_non_click_winner
            || arena_suppress_click
            || arrested_fling
            || long_fired
            || touch_moved_past_slop
            || self.get_touch_dragging()
            || self.get_scrollbar_dragging()
            || (text_sel_active && selected_non_empty);
        self.set_touch_drag_pointer_id(None);
        self.set_touch_drag_origin(None);
        self.set_touch_drag_last(None);
        self.set_touch_dragging(false);
        self.set_touch_drag_travel(0.0);
        self.set_touch_scroll_axis(0);
        self.set_touch_vel_accum_delta(Point::default());
        self.clear_touch_vel_samples();
        self.clear_input_resample_ring();
        self.set_touch_vel_idle_secs(0.0);
        self.set_scrollbar_dragging(false);
        self.set_scrollbar_drag_axis(SCROLLBAR_AXIS_NONE);
        self.set_scrollbar_grab_offset(0.0);
        self.set_text_selecting_node(None);
        if was_text_selecting && selected_non_empty {
            self.set_text_click_count(0);
            self.set_text_last_click_node(None);
            self.set_text_last_click_pos(None);
        }
        let viewport_size: Size = self.get_window_state().logical_size();
        let in_viewport: bool = Self::point_in_viewport(pos, viewport_size);
        let show_desktop_scrollbar: bool = self.shows_desktop_scrollbars();
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        let scene: SceneHandle = self.get_scene().clone();
        let hit_layout: &LayoutEngine = self.get_layout_engine();
        let (callbacks, tapped_focused_input, up_cursor): (
            Vec<(EventHandler, Event)>,
            bool,
            CursorIcon,
        ) = scene.with_write(
            |tree: &mut SceneTree| {
                let hit: Option<NodeId> = if in_viewport {
                    hit_layout.hit_test(tree, pos)
                } else {
                    None
                };
                    let pressed: Option<NodeId> = tree.get_focus().pressed_node();
                    tree.get_mut_focus().set_pressed(None);
                    let mut out: Vec<(EventHandler, Event)> = Vec::new();
                    if let Some(prev_id) = pressed {
                        if let Some(node) = tree.get_node_mut(prev_id) {
                            node.get_mut_interaction().set_pressed(false);
                            if !is_non_click_winner
                                && let Some(height_val) = node
                                    .get_handlers()
                                    .handler_for(&EventKind::PointerUp(pos))
                            {
                                out.push((height_val, Event::new(prev_id, EventKind::PointerUp(pos))));
                            }
                        }
                        tree.mark_dirty_paint_only(prev_id, DIRTY_PAINT);
                    }
                    let mut retapped_input: bool = false;
                    if !suppress_click
                        && (had_active_pointer || pressed.is_some())
                        && let Some((deferred_target, _, _)) = pending_focus
                    {
                        let resolved_target: Option<NodeId> = deferred_target.filter(|fid: &NodeId| {
                            tree.is_node_visible(*fid)
                                && hit
                                    .map(|hid: NodeId| Self::has_ancestor(tree, Some(hid), *fid))
                                    .unwrap_or(false)
                        });
                        out.extend(tree.update_focus(resolved_target));
                        if let Some(fid) = resolved_target
                            && let Some(fnode) = tree.get_node(fid)
                            && matches!(fnode.get_kind(), NodeKind::Input(input_val) if !input_val.get_disabled())
                        {
                            let clicked_char: usize =
                            Self::hit_test_input_node_char(tree, fid, pos, native_metrics);
                            if let Some(fnode_mut) = tree.get_node_mut(fid)
                                && let NodeKind::Input(state) = fnode_mut.get_mut_kind()
                            {
                                state.set_caret_char_index(clicked_char, false);
                                tree.mark_dirty(fid, DIRTY_PAINT | DIRTY_TEXT);
                            }
                            retapped_input = true;
                        }
                    }
                    if ptr.get_device() == PointerDevice::Touch {
                        for leave_id in [origin_hit, hit].into_iter().flatten() {
                            let duplicate: bool = origin_hit == hit
                                && out.iter().any(|(_, ui_event): &(EventHandler, Event)| {
                                    ui_event.get_target() == leave_id
                                        && matches!(ui_event.get_kind(), EventKind::PointerLeave)
                                });
                            if !duplicate
                                && let Some(node) = tree.get_node(leave_id)
                                && let Some(span_height) = node
                                    .get_handlers()
                                    .handler_for(&EventKind::PointerLeave)
                            {
                                out.push((span_height, Event::new(leave_id, EventKind::PointerLeave)));
                            }
                        }
                    }
                    if let Some(target_id) = hit {
                        if !is_non_click_winner
                            && pressed != Some(target_id)
                            && let Some(node) = tree.get_node(target_id)
                            && let Some(half_extent) = node
                                .get_handlers()
                                .handler_for(&EventKind::PointerUp(pos))
                        {
                            out.push((half_extent, Event::new(target_id, EventKind::PointerUp(pos))));
                        }
                        if !suppress_click && (had_active_pointer || pressed.is_some()) {
                            let focused_now: Option<NodeId> = tree.get_focus().focused_node();
                            if let Some(fid) = focused_now
                                && Self::has_ancestor(tree, Some(target_id), fid)
                                && let Some(fnode) = tree.get_node(fid)
                                && matches!(fnode.get_kind(), NodeKind::Input(input_state_primary) if !input_state_primary.get_disabled())
                            {
                                retapped_input = true;
                            }
                            let mut bubble: Option<NodeId> = Some(target_id);
                            while let Some(id) = bubble {
                                if let Some(node) = tree.get_node(id) {
                                    let is_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                                        || node.style_ref().layout_ref().get_position()
                                            == Position::Fixed
                                        || PaintPass::is_dialog_barrier(node);
                                    if let Some(height_val_primary) =
                                        node.get_handlers().handler_for(&EventKind::Click(pos))
                                    {
                                        let origin_rebuilt_in_place: bool = dist
                                            <= GESTURE_TOUCH_SLOP_DP
                                            && origin_hit
                                                .is_some_and(|oh: NodeId| tree.get_node(oh).is_none());
                                        let matches_origin: bool = origin_hit.is_none()
                                            || origin_rebuilt_in_place
                                            || Self::has_ancestor(tree, origin_hit, id)
                                            || Self::has_ancestor(tree, pressed, id);
                                        if matches_origin {
                                            out.push((
                                                height_val_primary,
                                                Event::new(target_id, EventKind::Click(pos)),
                                            ));
                                        }
                                        break;
                                    }
                                    if is_barrier
                                        || node.style_ref().get_paint().get_stop_event_propagation()
                                    {
                                        break;
                                    }
                                    bubble = node.parent_id();
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                    let next_up_hover: Option<NodeId> = if ptr.get_device() == PointerDevice::Touch
                        || ptr.get_device() == PointerDevice::Stylus
                        || is_non_click_winner
                    {
                        None
                    } else if in_viewport {
                        hit
                    } else {
                        None
                    };
                    Self::sync_hover_chain(tree, next_up_hover, show_desktop_scrollbar, &mut out);
                    let up_cursor: CursorIcon = if ptr.get_device() == PointerDevice::Mouse
                        && in_viewport
                    {
                        Self::resolve_cursor_for_node(tree, hit)
                    } else {
                        CursorIcon::Default
                    };
                    (out, retapped_input, up_cursor)
                },
                (Vec::new(), false, CursorIcon::Default),
            );
        if self.get_active_pointers().is_empty() && !self.get_scrollbar_dragging() {
            self.sync_cursor(up_cursor);
        }
        if tapped_focused_input {
            self.sync_ime_focus_forced(true);
        } else if !suppress_click {
            self.sync_ime_focus();
        }
        self.invoke_callbacks(callbacks);
    }

    /// Handles wheel/pan scroll deltas with strict scroll isolation (cancelling pending clicks/swipes and suppressing hover churn).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Point` - Logical scroll delta `(dx, dy)`.
    fn handle_scroll(&mut self, raw_delta: Point) {
        let shifted: Point = if self.get_input_state().get_modifiers().get_shift()
            && raw_delta.get_x().abs() <= 0.01
            && raw_delta.get_y().abs() > 0.01
        {
            Point::new(raw_delta.get_y(), 0.0)
        } else {
            raw_delta
        };
        let sx: f32 = shifted.get_x();
        let sy: f32 = shifted.get_y();
        let delta: Point = if sx.abs() > 0.01 && sy.abs() > 0.01 {
            if sx.abs() >= sy.abs() * GESTURE_AXIS_HYSTERESIS_RATIO {
                Point::new(sx, 0.0)
            } else {
                let pos: Point = self.get_input_state().get_pointer_position();
                let (target_is_2d, target_is_h_only): (bool, bool) = self.get_scene().with_read(
                    |tree: &SceneTree| {
                        let hit: Option<NodeId> = self.get_layout_engine().hit_test(tree, pos);
                        let can_scroll_v: bool =
                            find_scroll_chain_target(tree, hit, Point::new(0.0, sy)).is_some();
                        let is_h_only: bool = if sx.abs() >= sy.abs()
                            || (!can_scroll_v && sx.abs() >= sy.abs() * 0.45)
                        {
                            find_scroll_chain_target(tree, hit, Point::new(sx, 0.0))
                                .and_then(|id: NodeId| {
                                    let scene_node: &SceneNode = tree.get_node(id)?;
                                    let metrics: ScrollAxisMetrics =
                                        node_scroll_metrics(scene_node);
                                    let split_v_can_scroll: bool =
                                        Self::find_split_axis_vertical_partner(tree, id)
                                            .and_then(|vid: NodeId| tree.get_node(vid))
                                            .is_some_and(|vnode: &SceneNode| {
                                                let vmetrics: ScrollAxisMetrics =
                                                    node_scroll_metrics(vnode);
                                                axis_can_scroll(
                                                    vmetrics.get_cur_y(),
                                                    vmetrics.get_max_y(),
                                                    sy,
                                                )
                                            });
                                    Some(
                                        !split_v_can_scroll
                                            && metrics.get_max_x() > SCROLL_OVERFLOW_EPS
                                            && metrics.get_max_y() <= SCROLL_OVERFLOW_EPS
                                            && axis_can_scroll(
                                                metrics.get_cur_x(),
                                                metrics.get_max_x(),
                                                sx,
                                            ),
                                    )
                                })
                                .unwrap_or(false)
                        } else {
                            false
                        };
                        let is_2d: bool = find_scroll_chain_target(tree, hit, shifted)
                            .and_then(|id: NodeId| {
                                let scene_node: &SceneNode = tree.get_node(id)?;
                                let matrix_elems: ScrollAxisMetrics =
                                    node_scroll_metrics(scene_node);
                                let direct_2d: bool = matrix_elems.get_max_x()
                                    > SCROLL_OVERFLOW_EPS
                                    && matrix_elems.get_max_y() > SCROLL_OVERFLOW_EPS;
                                let split_2d: bool =
                                    Self::find_split_axis_vertical_partner(tree, id).is_some()
                                        || Self::find_split_axis_horizontal_partner(tree, id)
                                            .is_some();
                                Some(direct_2d || split_2d)
                            })
                            .unwrap_or(false);
                        (is_2d, is_h_only)
                    },
                    (false, false),
                );
                if target_is_h_only {
                    Point::new(sx, 0.0)
                } else if sy.abs() >= sx.abs() * GESTURE_AXIS_HYSTERESIS_RATIO {
                    Point::new(0.0, sy)
                } else if target_is_2d {
                    shifted
                } else if sx.abs() > sy.abs() {
                    Point::new(sx, 0.0)
                } else {
                    Point::new(0.0, sy)
                }
            }
        } else {
            shifted
        };
        let mag: f32 = delta.get_x().hypot(delta.get_y());
        if mag <= 0.0001 {
            return;
        }
        self.get_mut_gesture_arena().mark_wheel_scroll_burst();
        self.clear_hover_for_scroll();
        let has_active_touch: bool = self
            .get_active_pointer_devices()
            .values()
            .any(|dev: &PointerDevice| *dev != PointerDevice::Mouse);
        if has_active_touch && self.get_gesture_arena().get_active() == ActiveGesture::Pending {
            self.get_mut_gesture_arena().set_suppress_click(true);
            self.set_gesture_hold_secs(0.0);
            self.set_long_press_fired(false);
        }
        let has_pressed: bool = self.get_scene().with_read(
            |tree: &SceneTree| tree.get_focus().pressed_node().is_some(),
            false,
        );
        if has_active_touch && has_pressed && !self.get_scrollbar_dragging() {
            self.cancel_pressed_node_with_event();
        }
        let _: bool = self.get_context().set_swipe_drag_offset(0.0);
        if self.platform_kind() == PlatformKind::Headless {
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            let cur_pos: Point = self.get_input_state().get_pointer_position();
            let _: ScrollDispatchOutcome =
                self.handle_scroll_on_target(delta, None, cur_pos, false);
            return;
        }
        let now_ns: u64 = self.get_monotonic_clock_ns();
        let prev_scroll_ns: u64 = self.get_last_scroll_ts_ns();
        self.set_last_scroll_ts_ns(now_ns);
        let gap_ns: u64 = now_ns.saturating_sub(prev_scroll_ns);
        let cur_pending: Point = self.get_smooth_scroll_pending();
        let cur_mag: f32 = cur_pending.get_x().hypot(cur_pending.get_y());
        let is_small_delta: bool = mag < DISCRETE_WHEEL_DETENT_MIN_DP;
        let has_fractional_delta: bool =
            delta.get_x().fract().abs() > 0.01 || delta.get_y().fract().abs() > 0.01;
        let is_continuous_stream: bool = is_small_delta
            && prev_scroll_ns > 0
            && gap_ns > 0
            && gap_ns <= PRECISION_SCROLL_STREAM_MAX_GAP_NS
            && cur_mag <= SMOOTH_SCROLL_SETTLE_EPS;
        let is_precision_trackpad: bool = has_fractional_delta || is_continuous_stream;
        if is_precision_trackpad {
            let hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
            let period_ns: u64 = ((1_000_000_000.0 / (hz as f64)).round() as u64).max(1);
            self.record_input_sample(now_ns, delta.get_x(), delta.get_y());
            let apply_delta: Point = self
                .resample_input_toward(now_ns.saturating_add(period_ns / 2), period_ns)
                .unwrap_or(delta);
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            let cur_pos: Point = self.get_input_state().get_pointer_position();
            let _: ScrollDispatchOutcome =
                self.handle_scroll_on_target(apply_delta, None, cur_pos, false);
            return;
        }
        self.clear_input_resample_ring();
        self.set_scroll_velocity(Point::default());
        self.set_touch_scroll_target(None);
        let pos: Point = self.get_input_state().get_pointer_position();
        let prev_smooth_target: Option<NodeId> = {
            let Self {
                smooth_scroll_target,
                ..
            } = self;
            *smooth_scroll_target
        };
        let (locked, direct_non_scroll_handler): (Option<NodeId>, bool) =
            self.get_scene().with_read(
                |tree: &SceneTree| {
                    let hit: Option<NodeId> = self.get_layout_engine().hit_test(tree, pos);
                    let chain_target: Option<NodeId> = find_scroll_chain_target(tree, hit, delta);
                    if chain_target.is_some() {
                        return (chain_target, false);
                    }
                    let mut cur: Option<NodeId> = hit;
                    let mut has_custom_handler: bool = false;
                    while let Some(cid) = cur {
                        let Some(node) = tree.get_node(cid) else {
                            break;
                        };
                        let metrics: ScrollAxisMetrics = node_scroll_metrics_in_tree(tree, cid);
                        if !metrics.get_is_scroll_box()
                            && node
                                .get_handlers()
                                .has_handler_for(&EventKind::Scroll(delta))
                        {
                            has_custom_handler = true;
                            break;
                        }
                        if is_overlay_scroll_barrier(node) {
                            break;
                        }
                        cur = node.parent_id();
                    }
                    if has_custom_handler {
                        return (None, true);
                    }
                    let hit_barrier: Option<NodeId> = GestureArena::find_overlay_barrier(tree, hit);
                    let fallback: Option<NodeId> = prev_smooth_target.filter(|id: &NodeId| {
                        tree.is_node_interactive(*id)
                            && Self::has_ancestor(tree, hit, *id)
                            && hit_barrier.is_none_or(|barrier_id: NodeId| {
                                Self::has_ancestor(tree, Some(*id), barrier_id)
                            })
                    });
                    (fallback, false)
                },
                (None, false),
            );
        if direct_non_scroll_handler {
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            let _: ScrollDispatchOutcome = self.handle_scroll_on_target(delta, None, pos, false);
            return;
        }
        if locked.is_none() {
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            return;
        }
        self.enqueue_smooth_scroll(delta, pos, locked, SMOOTH_SCROLL_MAX_PENDING_DP);
    }

    /// Computes the exact remaining vertical scroll delta to the top (`Home`) or bottom (`End`) of the active scroll container.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    /// - `bool` - `true` for `Home` (scroll to top), `false` for `End` (scroll to bottom).
    ///
    /// # Returns
    ///
    /// - `f32` - Exact remaining logical scroll delta in pixels.
    #[must_use]
    fn resolve_keyboard_scroll_extent_delta(&self, to_home: bool) -> f32 {
        let probe: Point = Point::new(0.0, if to_home { -1.0 } else { 1.0 });
        let pointer_pos: Point = self.get_input_state().get_pointer_position();
        let fallback: f32 = if to_home { -100_000.0 } else { 100_000.0 };
        self.get_scene().with_read(
            |tree: &SceneTree| {
                let mut target: Option<NodeId> = find_scroll_chain_target(
                    tree,
                    self.get_layout_engine().hit_test(tree, pointer_pos),
                    probe,
                )
                .or_else(|| {
                    let hovered: Option<NodeId> =
                        tree.get_focus().hovered_node().filter(|id: &NodeId| {
                            tree.get_node(*id).is_some() && tree.is_node_visible(*id)
                        });
                    find_scroll_chain_target(tree, hovered, probe)
                });
                if target.is_none() {
                    target = Self::find_fallback_vertical_scroll_node(tree, probe.get_y());
                }
                match target {
                    Some(tid) => {
                        let metrics: ScrollAxisMetrics = node_scroll_metrics_in_tree(tree, tid);
                        if to_home {
                            -metrics.get_cur_y()
                        } else {
                            (metrics.get_max_y() - metrics.get_cur_y()).max(0.0)
                        }
                    }
                    None => fallback,
                }
            },
            fallback,
        )
    }

    /// Finds the first visible registered scroll container that can scroll along `dy` in O(scroll_containers) instead of scanning the full scene arena.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Active scene tree.
    /// - `f32` - Desired vertical scroll delta.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - First scrollable visible container handle, if any.
    fn find_fallback_vertical_scroll_node(tree: &SceneTree, dy: f32) -> Option<NodeId> {
        for &cand_id in tree.scroll_nodes().iter() {
            if !tree.is_node_visible(cand_id) {
                continue;
            }
            let metrics: ScrollAxisMetrics = node_scroll_metrics_in_tree(tree, cand_id);
            if metrics.get_is_scroll_box()
                && axis_can_scroll(metrics.get_cur_y(), metrics.get_max_y(), dy)
            {
                return Some(cand_id);
            }
        }
        None
    }

    /// Dispatches keyboard-initiated scrolling (`ArrowUp`/`ArrowDown`/`PageUp`/`PageDown`/`Home`/`End`) through the smooth scroll engine on interactive platforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Point` - Logical scroll delta `(dx, dy)`.
    /// - `bool` - Whether this command targets a full-document extent (`Home`/`End`) that replaces pending backlog without truncation.
    fn dispatch_keyboard_scroll(&mut self, delta: Point, allow_large_extent: bool) {
        let mag: f32 = delta.get_x().hypot(delta.get_y());
        if mag <= 0.0001 {
            return;
        }
        let pos: Point = self.get_input_state().get_pointer_position();
        if self.platform_kind() == PlatformKind::Headless {
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            let _: ScrollDispatchOutcome = self.handle_scroll_on_target(delta, None, pos, true);
            return;
        }
        self.clear_hover_for_scroll();
        self.clear_input_resample_ring();
        self.set_scroll_velocity(Point::default());
        self.set_touch_scroll_target(None);
        let prev_smooth_target: Option<NodeId> = {
            let Self {
                smooth_scroll_target,
                ..
            } = self;
            *smooth_scroll_target
        };
        let locked: Option<NodeId> = self.get_scene().with_read(
            |tree: &SceneTree| {
                let hit: Option<NodeId> = self.get_layout_engine().hit_test(tree, pos);
                let hit_barrier: Option<NodeId> = GestureArena::find_overlay_barrier(tree, hit);
                find_scroll_chain_target(tree, hit, delta)
                    .or_else(|| {
                        prev_smooth_target.filter(|id: &NodeId| {
                            tree.is_node_interactive(*id)
                                && hit_barrier.is_none_or(|barrier_id: NodeId| {
                                    Self::has_ancestor(tree, Some(*id), barrier_id)
                                })
                        })
                    })
                    .or_else(|| {
                        if hit_barrier.is_none() && delta.get_y().abs() > SCROLL_DELTA_EPS {
                            Self::find_fallback_vertical_scroll_node(tree, delta.get_y())
                        } else {
                            None
                        }
                    })
            },
            None,
        );
        if locked.is_none() {
            self.set_smooth_scroll_pending(Point::default());
            self.set_smooth_scroll_velocity(Point::default());
            self.set_smooth_scroll_target(None);
            return;
        }
        if allow_large_extent {
            let cur_vel: Point = self.get_smooth_scroll_velocity();
            let keep_vy: f32 = if cur_vel.get_y() * delta.get_y() > 0.0 {
                cur_vel.get_y()
            } else {
                0.0
            };
            self.set_smooth_scroll_pending(delta);
            self.set_smooth_scroll_velocity(Point::new(0.0, keep_vy));
            self.set_smooth_scroll_pos(pos);
            self.set_smooth_scroll_target(locked);
        } else {
            self.enqueue_smooth_scroll(delta, pos, locked, SMOOTH_SCROLL_MAX_PENDING_DP);
        }
    }

    /// Routes scroll delta through the ancestor scroll chain with universal boundary pass-through, partial-delta handoff, and Tier 0 overlay isolation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `Point` - Logical scroll delta `(dx, dy)`.
    /// - `Option<NodeId>` - Optional starting scroll target captured by gesture arbitration or smooth scroll.
    /// - `Point` - Logical coordinates used to resolve the target scroll container when `locked_target` is absent.
    /// - `bool` - Whether keyboard-initiated scrolling may fall back to the first visible vertical scroll container when the pointer is not over a scroll chain.
    ///
    /// # Returns
    ///
    /// - `ScrollDispatchOutcome` - Whether any container advanced and the outermost container that moved.
    fn handle_scroll_on_target(
        &mut self,
        delta: Point,
        locked_target: Option<NodeId>,
        lookup_pos: Point,
        allow_scene_fallback: bool,
    ) -> ScrollDispatchOutcome {
        let outcome: ScrollDispatchOutcome = {
            let Self {
                scene,
                frame_arena,
                layout_engine,
                ..
            } = self;
            frame_arena.callbacks.clear();
            let out: &mut Vec<(EventHandler, Event)> = &mut frame_arena.callbacks;
            scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(tid) = locked_target
                        && tree.get_node(tid).is_some()
                        && !tree.is_node_interactive(tid)
                    {
                        return ScrollDispatchOutcome::default();
                    }
                    let live_locked: Option<NodeId> =
                        locked_target.filter(|id: &NodeId| tree.is_node_interactive(*id));
                    let mut cursor: Option<NodeId> = live_locked.or_else(|| {
                        let hit: Option<NodeId> = layout_engine.hit_test(tree, lookup_pos);
                        let target: Option<NodeId> =
                            find_scroll_chain_target(tree, hit, delta).or(hit);
                        if delta.get_x().abs() > SCROLL_DELTA_EPS
                            && let Some(tid) = target
                            && let Some(h_partner) =
                                Self::find_split_axis_horizontal_partner(tree, tid)
                        {
                            Some(h_partner)
                        } else {
                            target
                        }
                    });
                    if cursor.is_none() && allow_scene_fallback {
                        cursor = tree.get_focus().hovered_node().filter(|id: &NodeId| {
                            tree.get_node(*id).is_some() && tree.is_node_visible(*id)
                        });
                    }
                    let hit_overlay_barrier: bool =
                        GestureArena::find_overlay_barrier(tree, cursor).is_some();
                    let is_pure_horizontal: bool = delta.get_x().abs() > SCROLL_DELTA_EPS
                        && delta.get_y().abs() <= SCROLL_DELTA_EPS;
                    if allow_scene_fallback
                        && cursor.is_none()
                        && live_locked.is_none()
                        && !is_pure_horizontal
                    {
                        cursor = Self::find_fallback_vertical_scroll_node(tree, delta.get_y());
                    }
                    let mut rem_dx: f32 = delta.get_x();
                    let mut rem_dy: f32 = delta.get_y();
                    let mut any_moved: bool = false;
                    let mut last_moved: Option<NodeId> = None;
                    let mut saw_scroll_box: bool = false;
                    while let Some(id) = cursor {
                        let ScrollStepOutcome {
                            std_update,
                            virtual_update,
                            has_next_parent,
                            next_parent_id,
                            blocks_scroll,
                        } = match tree.get_node(id) {
                            Some(node) => {
                                let parent_id: Option<NodeId> = node.parent_id();
                                let has_parent: bool = parent_id.is_some();
                                let next_pid: NodeId = parent_id.unwrap_or_default();
                                let metrics: ScrollAxisMetrics =
                                    node_scroll_metrics_in_tree(tree, id);
                                let is_overlay_barrier: bool = is_overlay_scroll_barrier(node);
                                let stop_prop: bool =
                                    node.style_ref().paint_ref().get_stop_scroll_propagation();
                                if metrics.get_is_scroll_box() {
                                    saw_scroll_box = true;
                                    let can_x_before: bool = axis_can_scroll(
                                        metrics.get_cur_x(),
                                        metrics.get_max_x(),
                                        rem_dx,
                                    );
                                    let can_y_before: bool = axis_can_scroll(
                                        metrics.get_cur_y(),
                                        metrics.get_max_y(),
                                        rem_dy,
                                    );
                                    let allow_x: bool = metrics.get_max_x() > SCROLL_OVERFLOW_EPS
                                        && rem_dx.abs() > SCROLL_DELTA_EPS
                                        && (metrics.get_max_y() <= SCROLL_OVERFLOW_EPS
                                            || rem_dx.abs() >= rem_dy.abs() * 0.25);
                                    let (next_x, consumed_x, _): (f32, f32, f32) = if allow_x {
                                        consume_scroll_axis(
                                            metrics.get_cur_x(),
                                            metrics.get_max_x(),
                                            rem_dx,
                                        )
                                    } else {
                                        (metrics.get_cur_x(), 0.0, rem_dx)
                                    };
                                    let (next_y, consumed_y, _): (f32, f32, f32) =
                                        consume_scroll_axis(
                                            metrics.get_cur_y(),
                                            metrics.get_max_y(),
                                            rem_dy,
                                        );
                                    let absorb_x: f32 = if stop_prop
                                        && can_x_before
                                        && consumed_x.abs() > SCROLL_DELTA_EPS
                                    {
                                        rem_dx
                                    } else {
                                        consumed_x
                                    };
                                    let absorb_y: f32 = if stop_prop
                                        && can_y_before
                                        && consumed_y.abs() > SCROLL_DELTA_EPS
                                    {
                                        rem_dy
                                    } else {
                                        consumed_y
                                    };
                                    let step_moved: bool = consumed_x.abs() > SCROLL_DELTA_EPS
                                        || consumed_y.abs() > SCROLL_DELTA_EPS;
                                    if step_moved
                                        && let Some(height_val) = node.get_handlers().handler_for(
                                            &EventKind::Scroll(Point::new(consumed_x, consumed_y)),
                                        )
                                    {
                                        out.push((
                                            height_val,
                                            Event::new(
                                                id,
                                                EventKind::Scroll(Point::new(
                                                    consumed_x, consumed_y,
                                                )),
                                            ),
                                        ));
                                    }
                                    if metrics.get_is_virtual() {
                                        let std_x: Option<(Point, f32, f32)> =
                                            if consumed_x.abs() > SCROLL_DELTA_EPS {
                                                Some((
                                                    Point::new(
                                                        next_x,
                                                        node.get_layout_box()
                                                            .get_scroll_offset()
                                                            .get_y(),
                                                    ),
                                                    absorb_x,
                                                    0.0,
                                                ))
                                            } else {
                                                None
                                            };
                                        let virt_y: Option<(f32, f32, f32)> = if consumed_y.abs()
                                            > SCROLL_DELTA_EPS
                                        {
                                            Some((next_y, metrics.get_total_virtual_h(), absorb_y))
                                        } else {
                                            None
                                        };
                                        ScrollStepOutcome {
                                            std_update: std_x,
                                            virtual_update: virt_y,
                                            has_next_parent: has_parent,
                                            next_parent_id: next_pid,
                                            blocks_scroll: is_overlay_barrier,
                                        }
                                    } else {
                                        let upd: Option<(Point, f32, f32)> = if step_moved {
                                            Some((Point::new(next_x, next_y), absorb_x, absorb_y))
                                        } else {
                                            None
                                        };
                                        ScrollStepOutcome {
                                            std_update: upd,
                                            virtual_update: None,
                                            has_next_parent: has_parent,
                                            next_parent_id: next_pid,
                                            blocks_scroll: is_overlay_barrier,
                                        }
                                    }
                                } else {
                                    let blocks: bool =
                                        node_blocks_scroll_chaining(node, metrics, rem_dx, rem_dy);
                                    if let Some(span_height) = node
                                        .get_handlers()
                                        .handler_for(&EventKind::Scroll(Point::new(rem_dx, rem_dy)))
                                    {
                                        out.push((
                                            span_height,
                                            Event::new(
                                                id,
                                                EventKind::Scroll(Point::new(rem_dx, rem_dy)),
                                            ),
                                        ));
                                    }
                                    ScrollStepOutcome {
                                        std_update: None,
                                        virtual_update: None,
                                        has_next_parent: has_parent,
                                        next_parent_id: next_pid,
                                        blocks_scroll: blocks,
                                    }
                                }
                            }
                            None => ScrollStepOutcome::default(),
                        };
                        if let Some((next, consumed_x, consumed_y)) = std_update {
                            tree.set_scroll_offset(id, next);
                            rem_dx -= consumed_x;
                            rem_dy -= consumed_y;
                            any_moved = true;
                            last_moved = Some(id);
                        }
                        if let Some((next_vy, total_h, consumed_y)) = virtual_update {
                            tree.set_virtual_scroll(id, next_vy, total_h);
                            rem_dy -= consumed_y;
                            any_moved = true;
                            last_moved = Some(id);
                        }
                        if rem_dx.abs() <= SCROLL_DELTA_EPS && rem_dy.abs() <= SCROLL_DELTA_EPS {
                            return ScrollDispatchOutcome::new(any_moved, last_moved);
                        }
                        if blocks_scroll {
                            return ScrollDispatchOutcome::new(any_moved, last_moved);
                        }
                        cursor = if has_next_parent {
                            Some(next_parent_id)
                        } else {
                            None
                        };
                    }
                    if !allow_scene_fallback
                        || any_moved
                        || live_locked.is_some()
                        || saw_scroll_box
                        || hit_overlay_barrier
                        || is_pure_horizontal
                    {
                        return ScrollDispatchOutcome::new(any_moved, last_moved);
                    }
                    let scroll_len: usize = tree.scroll_nodes().len();
                    for s_idx in 0..scroll_len {
                        let id: NodeId = tree.scroll_nodes()[s_idx];
                        if !tree.is_node_visible(id) {
                            continue;
                        }
                        let Some((cur_x, next_y, consumed_y, handler)) =
                            tree.get_node(id).and_then(|node: &SceneNode| {
                                let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
                                if !metrics.get_is_scroll_box() || metrics.get_is_virtual() {
                                    return None;
                                }
                                let (ny, cy, _): (f32, f32, f32) = consume_scroll_axis(
                                    metrics.get_cur_y(),
                                    metrics.get_max_y(),
                                    rem_dy,
                                );
                                if cy.abs() > SCROLL_DELTA_EPS {
                                    let on_scroll: Option<EventHandler> = node
                                        .get_handlers()
                                        .handler_for(&EventKind::Scroll(Point::new(0.0, cy)));
                                    Some((
                                        node.get_layout_box().get_scroll_offset().get_x(),
                                        ny,
                                        cy,
                                        on_scroll,
                                    ))
                                } else {
                                    None
                                }
                            })
                        else {
                            continue;
                        };
                        if let Some(cb) = handler {
                            out.push((
                                cb,
                                Event::new(id, EventKind::Scroll(Point::new(0.0, consumed_y))),
                            ));
                        }
                        tree.set_scroll_offset(id, Point::new(cur_x, next_y));
                        return ScrollDispatchOutcome::new(true, Some(id));
                    }
                    ScrollDispatchOutcome::new(false, None)
                },
                ScrollDispatchOutcome::default(),
            )
        };
        self.invoke_reused_callbacks();
        if outcome.get_moved() {
            self.clear_hover_for_scroll();
        }
        outcome
    }

    /// Collects visible focusable nodes in pre-order DFS traversal for keyboard Tab focus cycling.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current traversal node.
    /// - `&mut Vec<NodeId>` - Collected visible focusable node handles.
    fn collect_focusable_nodes(tree: &SceneTree, node_id: NodeId, out: &mut Vec<NodeId>) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        if node.layout_ref().get_display() == Display::None
            || node.style_ref().get_paint().get_opacity() <= 0.0
            || node.a11y_props_ref().is_some_and(A11yProps::get_hidden)
        {
            return;
        }
        let is_disabled: bool = node.a11y_props_ref().is_some_and(A11yProps::get_disabled)
            || match node.get_kind() {
                NodeKind::Input(input_st) => input_st.get_disabled(),
                _ => false,
            };
        let is_scrim: bool = matches!(node.get_kind(), NodeKind::Portal)
            || node.layout_ref().get_position() == Position::Fixed
            || node
                .a11y_props_ref()
                .is_some_and(|props: &A11yProps| props.get_role() == A11yRole::Dialog);
        if node.get_interaction().get_focusable() && !is_scrim && !is_disabled {
            out.push(node_id);
        }
        for child_id in tree.children_iter(node_id) {
            Self::collect_focusable_nodes(tree, child_id, out);
        }
    }

    /// Handles keyboard presses including Tab focus cycling, Enter/Space activation, scroll keys, and Input editing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `KeyEvent` - Keyboard event payload.
    fn handle_key_down(&mut self, key: KeyEvent) {
        self.set_caret_blink_secs(0.0);
        let scene: SceneHandle = self.get_scene().clone();
        if key.get_code() == KeyCode::Tab {
            self.sync_modal_focus_restoration();
            let focus_callbacks: Vec<(EventHandler, Event)> = scene.with_write(
                |tree: &mut SceneTree| {
                    let mut focusables: Vec<NodeId> = Vec::new();
                    let scope_root: NodeId =
                        Self::find_active_modal_root(tree).unwrap_or_else(|| tree.get_root());
                    Self::collect_focusable_nodes(tree, scope_root, &mut focusables);
                    let cur: Option<NodeId> = tree.get_focus().focused_node();
                    let cur_in_active_modal: bool = cur.is_some_and(|focused_id: NodeId| {
                        let mut walk: Option<NodeId> = Some(focused_id);
                        while let Some(nid) = walk {
                            let Some(node) = tree.get_node(nid) else {
                                return false;
                            };
                            if node.layout_ref().get_display() == Display::None
                                || node.a11y_props_ref().is_some_and(A11yProps::get_hidden)
                                || (matches!(node.get_kind(), NodeKind::Portal)
                                    && node.style_ref().get_paint().get_pointer_events()
                                        == PointerEvents::None)
                            {
                                return false;
                            }
                            if node.a11y_props_ref().is_some_and(A11yProps::get_modal) {
                                return true;
                            }
                            walk = node.parent_id();
                        }
                        false
                    });
                    if let Some(focused_id) = cur
                        && ((focusables.len() == 1 && focused_id == focusables[0])
                            || (cur_in_active_modal && !focusables.contains(&focused_id)))
                    {
                        let tab_kind: EventKind =
                            EventKind::KeyDown(KeyCode::Tab, key.get_modifiers());
                        if let Some(node) = tree.get_node(focused_id)
                            && let Some(handler) = node.get_handlers().handler_for(&tab_kind)
                        {
                            return vec![(handler, Event::new(focused_id, tab_kind))];
                        }
                    }
                    if focusables.is_empty() {
                        return Vec::new();
                    }
                    let next_idx: usize = match cur.and_then(|id: NodeId| {
                        focusables.iter().position(|cand: &NodeId| *cand == id)
                    }) {
                        Some(idx) if key.get_modifiers().get_shift() => {
                            if idx == 0 {
                                focusables.len() - 1
                            } else {
                                idx - 1
                            }
                        }
                        Some(idx) => (idx + 1) % focusables.len(),
                        None if key.get_modifiers().get_shift() => focusables.len() - 1,
                        None => 0,
                    };
                    tree.update_focus(Some(focusables[next_idx]))
                },
                Vec::new(),
            );
            {
                let Self {
                    input_caret_goal_x, ..
                } = self;
                *input_caret_goal_x = None;
            }
            self.sync_ime_focus();
            self.invoke_callbacks(focus_callbacks);
            return;
        }
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        let focused_is_input: bool = scene.with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|id: NodeId| tree.get_node(id))
                    .map(|scene_node: &SceneNode| {
                        matches!(scene_node.get_kind(), NodeKind::Input(_))
                    })
                    .unwrap_or(false)
            },
            false,
        );
        let cmd_or_ctrl: bool = key.get_modifiers().get_meta() || key.get_modifiers().get_ctrl();
        let is_find_shortcut: bool = (cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('f' | 'F')))
            || key.get_code() == KeyCode::F3;
        if is_find_shortcut {
            let mods: Modifiers = key.get_modifiers();
            let code: KeyCode = key.get_code();
            let find_cb: Option<(EventHandler, Event)> = scene.with_read(
                |tree: &SceneTree| {
                    Self::resolve_find_shortcut_target(tree, focused_is_input).map(
                        |(target_id, handler): (NodeId, EventHandler)| {
                            (
                                handler,
                                Event::new(target_id, EventKind::KeyDown(code, mods)),
                            )
                        },
                    )
                },
                None,
            );
            if let Some(cb) = find_cb {
                self.invoke_callbacks(vec![cb]);
                self.sync_ime_focus();
                return;
            }
        }
        if cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('c' | 'C'))
            && self.copy_selection().is_some()
        {
            return;
        }
        if focused_is_input
            && cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('a' | 'A'))
        {
            let selected_input: bool = scene.with_write(
                |tree: &mut SceneTree| {
                    tree.set_caret_visible(true);
                    let Some(focused_id) = tree.get_focus().focused_node() else {
                        return false;
                    };
                    if let Some(node) = tree.get_node_mut(focused_id)
                        && let NodeKind::Input(state) = node.get_mut_kind()
                    {
                        let changed: bool = state.select_all();
                        if changed {
                            tree.clear_text_selection();
                            tree.mark_dirty(focused_id, DIRTY_PAINT | DIRTY_TEXT);
                            let _: bool = with_native_text_metrics(
                                native_metrics.0,
                                native_metrics.1,
                                || tree.ensure_input_caret_visible(focused_id),
                            );
                        }
                        return true;
                    }
                    false
                },
                false,
            );
            if selected_input {
                let Self {
                    input_caret_goal_x, ..
                } = self;
                *input_caret_goal_x = None;
                return;
            }
        }
        if focused_is_input
            && cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('x' | 'X'))
        {
            let (cut_text, cut_cbs): (Option<String>, Vec<(EventHandler, Event)>) = scene
                .with_write(
                    |tree: &mut SceneTree| {
                        tree.set_caret_visible(true);
                        let Some(focused_id) = tree.get_focus().focused_node() else {
                            return (None, Vec::new());
                        };
                        let mut out: Vec<(EventHandler, Event)> = Vec::new();
                        let mut cut: Option<String> = None;
                        if let Some(node) = tree.get_node_mut(focused_id)
                            && let NodeKind::Input(state) = node.get_mut_kind()
                            && let Some(removed) = state.cut_selected()
                        {
                            let updated: String = state.get_value().clone();
                            cut = Some(removed);
                            if let Some(height_val) = node
                                .get_handlers()
                                .handler_for(&EventKind::Change(String::new()))
                            {
                                out.push((
                                    height_val,
                                    Event::new(focused_id, EventKind::Change(updated)),
                                ));
                            }
                        }
                        if cut.is_some() {
                            let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                            tree.mark_dirty(focused_id, mask | DIRTY_TEXT);
                            let _: bool = with_native_text_metrics(
                                native_metrics.0,
                                native_metrics.1,
                                || tree.ensure_input_caret_visible(focused_id),
                            );
                        }
                        (cut, out)
                    },
                    (None, Vec::new()),
                );
            if let Some(removed) = cut_text {
                {
                    let Self {
                        input_caret_goal_x, ..
                    } = self;
                    *input_caret_goal_x = None;
                }
                let _: Result<(), PlatformError> = self.write_clipboard(removed.as_str());
                self.sync_ime_focus();
                self.invoke_callbacks(cut_cbs);
                return;
            }
        }
        if focused_is_input
            && cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('v' | 'V'))
        {
            let paste_target: Option<(EventHandler, Event)> = scene.with_read(
                |tree: &SceneTree| {
                    let focused_id: NodeId = tree.get_focus().focused_node()?;
                    let handler: EventHandler = tree
                        .get_node(focused_id)?
                        .get_handlers()
                        .handler_for(&EventKind::KeyDown(key.get_code(), key.get_modifiers()))?;
                    Some((
                        handler,
                        Event::new(
                            focused_id,
                            EventKind::KeyDown(key.get_code(), key.get_modifiers()),
                        ),
                    ))
                },
                None,
            );
            let mut prevented: bool = false;
            if let Some((handler, event)) = paste_target {
                let has_boundaries: bool = self.get_scene().has_error_boundaries();
                let ctx: Context = self.get_context().clone();
                with_context(ctx, || {
                    self.invoke_single_callback(has_boundaries, handler, &event);
                });
                prevented = event.is_default_prevented();
            }
            if prevented {
                return;
            }
            if let Some(pasted) = self.read_clipboard()
                && !pasted.is_empty()
            {
                self.handle_text_input(pasted);
            }
            return;
        }
        if focused_is_input
            && cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('z' | 'Z' | 'y' | 'Y'))
        {
            let is_redo: bool = matches!(key.get_code(), KeyCode::Character('y' | 'Y'))
                || key.get_modifiers().get_shift();
            let (changed, hist_cbs): (bool, Vec<(EventHandler, Event)>) = scene.with_write(
                |tree: &mut SceneTree| {
                    tree.set_caret_visible(true);
                    let Some(focused_id) = tree.get_focus().focused_node() else {
                        return (false, Vec::new());
                    };
                    let mut out: Vec<(EventHandler, Event)> = Vec::new();
                    let mut did_change: bool = false;
                    if let Some(node) = tree.get_node_mut(focused_id)
                        && let NodeKind::Input(state) = node.get_mut_kind()
                    {
                        did_change = if is_redo { state.redo() } else { state.undo() };
                        if did_change {
                            let updated: String = state.get_value().clone();
                            if let Some(handler) = node
                                .get_handlers()
                                .handler_for(&EventKind::Change(String::new()))
                            {
                                out.push((
                                    handler,
                                    Event::new(focused_id, EventKind::Change(updated)),
                                ));
                            }
                        }
                    }
                    if did_change {
                        let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                        tree.mark_dirty(focused_id, mask | DIRTY_TEXT);
                        let _: bool =
                            with_native_text_metrics(native_metrics.0, native_metrics.1, || {
                                tree.ensure_input_caret_visible(focused_id)
                            });
                    }
                    (did_change, out)
                },
                (false, Vec::new()),
            );
            if changed {
                {
                    let Self {
                        input_caret_goal_x, ..
                    } = self;
                    *input_caret_goal_x = None;
                }
                self.sync_ime_focus();
                self.invoke_callbacks(hist_cbs);
            }
            return;
        }
        if !focused_is_input
            && cmd_or_ctrl
            && matches!(key.get_code(), KeyCode::Character('a' | 'A'))
        {
            let selected_all: bool = scene.with_write(
                |tree: &mut SceneTree| {
                    let target: Option<NodeId> = tree
                        .text_selection()
                        .map(|source_val: SelectionState| source_val.get_anchor_node())
                        .or_else(|| {
                            tree.get_focus()
                                .focused_node()
                                .filter(|id: &NodeId| tree.is_node_selectable(*id))
                        })
                        .or_else(|| {
                            tree.get_focus()
                                .hovered_node()
                                .filter(|id: &NodeId| tree.is_node_selectable(*id))
                        });
                    target
                        .map(|id: NodeId| tree.select_all_text(id))
                        .unwrap_or(false)
                },
                false,
            );
            if selected_all {
                return;
            }
        }
        if focused_is_input && matches!(key.get_code(), KeyCode::Back | KeyCode::Escape) {
            {
                let Self {
                    input_caret_goal_x, ..
                } = self;
                *input_caret_goal_x = None;
            }
            let mods: Modifiers = key.get_modifiers();
            let esc_code: KeyCode = key.get_code();
            let (consumed, key_cb, blur_cbs): InputEscapeOutcome = scene.with_write(
                |tree: &mut SceneTree| {
                    let Some(focused_id) = tree.get_focus().focused_node() else {
                        return (false, None, Vec::new());
                    };
                    let scope_root: NodeId =
                        Self::find_active_modal_root(tree).unwrap_or_else(|| tree.get_root());
                    let inside_find_scope: bool =
                        Self::find_ancestor_find_scope(tree, focused_id, scope_root).is_some();
                    if let Some(node) = tree.get_node_mut(focused_id)
                        && let NodeKind::Input(state) = node.get_mut_kind()
                    {
                        let has_preedit: bool =
                            !state.get_preedit().is_empty() || state.get_preedit_cursor().is_some();
                        if has_preedit {
                            let _: &mut InputNodeState =
                                state.set_preedit(String::new()).set_preedit_cursor(None);
                            let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                            tree.mark_dirty(focused_id, mask | DIRTY_TEXT);
                            return (true, None, Vec::new());
                        }
                        if !inside_find_scope && state.clear_selection() {
                            tree.mark_dirty(focused_id, DIRTY_PAINT | DIRTY_TEXT);
                            return (true, None, Vec::new());
                        }
                    }
                    if let Some(node) = tree.get_node(focused_id)
                        && let Some(handler) = node
                            .get_handlers()
                            .handler_for(&EventKind::KeyDown(esc_code, mods))
                    {
                        return (
                            true,
                            Some((
                                handler,
                                Event::new(focused_id, EventKind::KeyDown(esc_code, mods)),
                            )),
                            Vec::new(),
                        );
                    }
                    (false, None, tree.update_focus(None))
                },
                (false, None, Vec::new()),
            );
            self.sync_ime_focus();
            if let Some(cb) = key_cb {
                self.invoke_callbacks(vec![cb]);
            } else if !consumed {
                self.invoke_callbacks(blur_cbs);
                self.dispatch_system_event(SystemEvent::BackPressed);
            }
            return;
        }
        if key.get_code() == KeyCode::Escape {
            let cleared_selection: bool = scene.with_write(
                |tree: &mut SceneTree| {
                    if tree.text_selection().is_some() {
                        tree.clear_text_selection();
                        true
                    } else {
                        false
                    }
                },
                false,
            );
            if cleared_selection {
                return;
            }
        }
        if matches!(key.get_code(), KeyCode::Back | KeyCode::Escape) {
            self.dispatch_system_event(SystemEvent::BackPressed);
        }
        let focused_stops_key_scroll: bool = scene.with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|fid: NodeId| tree.get_node(fid))
                    .is_some_and(|focused_node: &SceneNode| {
                        focused_node
                            .style_ref()
                            .get_paint()
                            .get_stop_scroll_propagation()
                    })
            },
            false,
        );
        if !focused_is_input && !focused_stops_key_scroll && !self.has_active_game_viewport() {
            let is_unmodified: bool = key.get_modifiers() == Modifiers::default();
            let key_scroll_y: f32 = match key.get_code() {
                KeyCode::ArrowDown => 48.0,
                KeyCode::ArrowUp => -48.0,
                KeyCode::PageDown => 280.0,
                KeyCode::PageUp => -280.0,
                KeyCode::Home if is_unmodified => self.resolve_keyboard_scroll_extent_delta(true),
                KeyCode::End if is_unmodified => self.resolve_keyboard_scroll_extent_delta(false),
                _ => 0.0,
            };
            if key_scroll_y.abs() > 0.0 {
                let allow_large_extent: bool =
                    matches!(key.get_code(), KeyCode::Home | KeyCode::End);
                self.dispatch_keyboard_scroll(Point::new(0.0, key_scroll_y), allow_large_extent);
            }
        }
        let saved_goal_x: Option<(NodeId, f32)> = {
            let Self {
                input_caret_goal_x, ..
            } = self;
            *input_caret_goal_x
        };
        let (callbacks, goal_update): KeyDownInputOutcome = scene.with_write(
            |tree: &mut SceneTree| {
                tree.set_caret_visible(true);
                let Some(focused_id) = tree.get_focus().focused_node() else {
                    if matches!(key.get_code(), KeyCode::Escape | KeyCode::Back) {
                        return (Vec::new(), None);
                    }
                    let mods: Modifiers = key.get_modifiers();
                    let kd_kind: EventKind = EventKind::KeyDown(key.get_code(), mods);
                    let mut out: Vec<(EventHandler, Event)> = Vec::new();
                    let modal_root_opt: Option<NodeId> = Self::find_active_modal_root(tree);
                    if !cmd_or_ctrl && let Some(modal_root) = modal_root_opt {
                        let mut cur: Option<NodeId> = Some(modal_root);
                        while let Some(aid) = cur {
                            let Some(anc) = tree.get_node(aid) else {
                                break;
                            };
                            let is_portal: bool = matches!(anc.get_kind(), NodeKind::Portal);
                            if let Some(handler) = anc.get_handlers().handler_for(&kd_kind) {
                                out.push((
                                    handler,
                                    Event::new(aid, EventKind::KeyDown(key.get_code(), mods)),
                                ));
                                break;
                            }
                            if is_portal {
                                break;
                            }
                            cur = anc.parent_id();
                        }
                    }
                    if out.is_empty() && (modal_root_opt.is_none() || cmd_or_ctrl) {
                        let root_id: NodeId = tree.get_root();
                        let first_child: Option<NodeId> = tree.first_child(root_id);
                        for cand in [Some(root_id), first_child].into_iter().flatten() {
                            if let Some(node) = tree.get_node(cand)
                                && let Some(handler) = node.get_handlers().handler_for(&kd_kind)
                            {
                                out.push((
                                    handler,
                                    Event::new(cand, EventKind::KeyDown(key.get_code(), mods)),
                                ));
                                break;
                            }
                        }
                    }
                    return (out, None);
                };
                let mut out: Vec<(EventHandler, Event)> = Vec::new();
                let mut dirty_input_layout: bool = false;
                let mut dirty_input_caret: bool = false;
                let mut blur_single_line: bool = false;
                let mut next_goal_x: Option<(NodeId, f32)> = None;
                let mut escape_parent: Option<NodeId> = None;
                let mut focused_parent: Option<NodeId> = None;
                let mut focused_is_input_node: bool = false;
                let mut focused_handled_key: bool = false;
                let mods: Modifiers = key.get_modifiers();
                let word_mod: bool = mods.get_alt() || mods.get_ctrl();
                let shift_mod: bool = mods.get_shift();
                let meta_mod: bool = mods.get_meta();
                if let Some(node) = tree.get_node_mut(focused_id) {
                    let input_has_preedit: bool = matches!(
                        node.get_kind(),
                        NodeKind::Input(state) if !state.get_preedit().is_empty()
                    );
                    let suppress_key_handler: bool =
                        input_has_preedit && key.get_code() == KeyCode::Enter;
                    let has_key_handler: bool = if !suppress_key_handler
                        && let Some(span_height) = node
                            .get_handlers()
                            .handler_for(&EventKind::KeyDown(key.get_code(), mods))
                    {
                        out.push((
                            span_height,
                            Event::new(focused_id, EventKind::KeyDown(key.get_code(), mods)),
                        ));
                        true
                    } else {
                        false
                    };
                    focused_parent = node.parent_id();
                    focused_handled_key = has_key_handler;
                    if !has_key_handler && matches!(key.get_code(), KeyCode::Escape | KeyCode::Back)
                    {
                        escape_parent = node.parent_id();
                    }
                    let is_input: bool = matches!(node.get_kind(), NodeKind::Input(_));
                    focused_is_input_node = is_input;
                    let node_text_style: TextStyle = node.style_ref().get_text();
                    let content_w: f32 = node.layout_box_ref().get_content_bounds().get_width();
                    let clearance: f32 = if content_w > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0 {
                        INPUT_LEADING_CARET_CLEARANCE_PX
                    } else {
                        0.0
                    };
                    let wrap_w: f32 = (content_w - clearance).max(0.0);
                    let prev_goal: Option<f32> = saved_goal_x
                        .filter(|(nid, _): &(NodeId, f32)| *nid == focused_id)
                        .map(|(_, gx): (NodeId, f32)| gx);
                    if let NodeKind::Input(state) = node.get_mut_kind() {
                        if state.get_preedit().is_empty() {
                            match key.get_code() {
                                KeyCode::Backspace => {
                                    let before: String = state.get_value().clone();
                                    if meta_mod {
                                        state.backspace_to_line_start();
                                    } else if word_mod {
                                        state.backspace_word();
                                    } else {
                                        state.backspace();
                                    }
                                    dirty_input_caret = true;
                                    if *state.get_value() != before {
                                        let updated: String = state.get_value().clone();
                                        dirty_input_layout = true;
                                        if let Some(half_extent) = node
                                            .get_handlers()
                                            .handler_for(&EventKind::Change(String::new()))
                                        {
                                            out.push((
                                                half_extent,
                                                Event::new(focused_id, EventKind::Change(updated)),
                                            ));
                                        }
                                    }
                                }
                                KeyCode::Delete => {
                                    let before: String = state.get_value().clone();
                                    if meta_mod {
                                        state.delete_to_line_end();
                                    } else if word_mod {
                                        state.delete_word_forward();
                                    } else {
                                        state.delete_forward();
                                    }
                                    dirty_input_caret = true;
                                    if *state.get_value() != before {
                                        let updated: String = state.get_value().clone();
                                        dirty_input_layout = true;
                                        if let Some(height_val_primary) = node
                                            .get_handlers()
                                            .handler_for(&EventKind::Change(String::new()))
                                        {
                                            out.push((
                                                height_val_primary,
                                                Event::new(focused_id, EventKind::Change(updated)),
                                            ));
                                        }
                                    }
                                }
                                KeyCode::ArrowLeft => {
                                    state.move_left(word_mod, meta_mod, shift_mod);
                                    dirty_input_caret = true;
                                }
                                KeyCode::ArrowRight => {
                                    state.move_right(word_mod, meta_mod, shift_mod);
                                    dirty_input_caret = true;
                                }
                                KeyCode::ArrowUp => {
                                    if meta_mod {
                                        state.move_home(true, shift_mod);
                                    } else {
                                        next_goal_x = with_native_text_metrics(
                                            native_metrics.0,
                                            native_metrics.1,
                                            || {
                                                state.move_vertical_wrapped(
                                                    false,
                                                    shift_mod,
                                                    node_text_style,
                                                    wrap_w,
                                                    prev_goal,
                                                )
                                            },
                                        )
                                        .map(|gx: f32| (focused_id, gx));
                                    }
                                    dirty_input_caret = true;
                                }
                                KeyCode::ArrowDown => {
                                    if meta_mod {
                                        state.move_end(true, shift_mod);
                                    } else {
                                        next_goal_x = with_native_text_metrics(
                                            native_metrics.0,
                                            native_metrics.1,
                                            || {
                                                state.move_vertical_wrapped(
                                                    true,
                                                    shift_mod,
                                                    node_text_style,
                                                    wrap_w,
                                                    prev_goal,
                                                )
                                            },
                                        )
                                        .map(|gx: f32| (focused_id, gx));
                                    }
                                    dirty_input_caret = true;
                                }
                                KeyCode::Home => {
                                    state.move_home(cmd_or_ctrl, shift_mod);
                                    dirty_input_caret = true;
                                }
                                KeyCode::End => {
                                    state.move_end(cmd_or_ctrl, shift_mod);
                                    dirty_input_caret = true;
                                }
                                KeyCode::Enter => {
                                    if state.get_multiline() {
                                        if !has_key_handler {
                                            state.insert_str("\n");
                                            let updated: String = state.get_value().clone();
                                            dirty_input_layout = true;
                                            if let Some(height_val_secondary) = node
                                                .get_handlers()
                                                .handler_for(&EventKind::Change(String::new()))
                                            {
                                                out.push((
                                                    height_val_secondary,
                                                    Event::new(
                                                        focused_id,
                                                        EventKind::Change(updated),
                                                    ),
                                                ));
                                            }
                                        }
                                    } else if !has_key_handler {
                                        blur_single_line = true;
                                    }
                                }
                                _ => {}
                            }
                        }
                    } else if !is_input
                        && matches!(key.get_code(), KeyCode::Enter | KeyCode::Space)
                        && let Some(height_val_next) = node
                            .get_handlers()
                            .handler_for(&EventKind::Click(Point::default()))
                    {
                        let rect_bounds: Rect = node.get_layout_box().get_bounds();
                        let center: Point = Point::new(
                            rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                            rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                        );
                        out.push((
                            height_val_next,
                            Event::new(focused_id, EventKind::Click(center)),
                        ));
                    }
                }
                let mut walk: Option<NodeId> = escape_parent;
                let esc_kind: EventKind = EventKind::KeyDown(key.get_code(), mods);
                while let Some(aid) = walk {
                    let Some(anc) = tree.get_node(aid) else {
                        break;
                    };
                    let is_portal: bool = matches!(anc.get_kind(), NodeKind::Portal);
                    let is_barrier: bool = is_portal
                        || PaintPass::is_dialog_barrier(anc)
                        || anc.get_interaction().get_find_scope();
                    if is_barrier && let Some(handler) = anc.get_handlers().handler_for(&esc_kind) {
                        out.push((
                            handler,
                            Event::new(aid, EventKind::KeyDown(key.get_code(), mods)),
                        ));
                        break;
                    }
                    if is_portal {
                        break;
                    }
                    walk = anc.parent_id();
                }
                if out.is_empty()
                    && !focused_handled_key
                    && (!focused_is_input_node || cmd_or_ctrl)
                    && !matches!(key.get_code(), KeyCode::Escape | KeyCode::Back)
                {
                    let mut anc_walk: Option<NodeId> = focused_parent;
                    while let Some(aid) = anc_walk {
                        let Some(anc) = tree.get_node(aid) else {
                            break;
                        };
                        let is_portal: bool = matches!(anc.get_kind(), NodeKind::Portal);
                        let is_dialog_barrier: bool =
                            is_portal || PaintPass::is_dialog_barrier(anc);
                        let is_find_scope: bool = anc.get_interaction().get_find_scope();
                        if !is_find_scope
                            && let Some(handler) = anc.get_handlers().handler_for(&esc_kind)
                        {
                            out.push((
                                handler,
                                Event::new(aid, EventKind::KeyDown(key.get_code(), mods)),
                            ));
                            break;
                        }
                        if is_dialog_barrier && !cmd_or_ctrl {
                            break;
                        }
                        anc_walk = anc.parent_id();
                    }
                }
                if blur_single_line {
                    out.extend(tree.update_focus(None));
                } else if dirty_input_layout {
                    let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                    tree.mark_dirty(focused_id, mask | DIRTY_TEXT);
                    let _: bool =
                        with_native_text_metrics(native_metrics.0, native_metrics.1, || {
                            tree.ensure_input_caret_visible(focused_id)
                        });
                } else if dirty_input_caret {
                    tree.mark_dirty(focused_id, DIRTY_PAINT | DIRTY_TEXT);
                    let _: bool =
                        with_native_text_metrics(native_metrics.0, native_metrics.1, || {
                            tree.ensure_input_caret_visible(focused_id)
                        });
                }
                let mutated_input: bool = dirty_input_layout || dirty_input_caret;
                let next_update: Option<Option<(NodeId, f32)>> =
                    if mutated_input || blur_single_line {
                        Some(next_goal_x)
                    } else {
                        None
                    };
                (out, next_update)
            },
            (Vec::new(), None),
        );
        if let Some(updated_goal) = goal_update {
            let Self {
                input_caret_goal_x, ..
            } = self;
            *input_caret_goal_x = updated_goal;
        }
        self.sync_ime_focus();
        self.invoke_callbacks(callbacks);
    }

    /// Updates active IME pre-edit (composition) text and optional byte cursor range on the focused `NodeKind::Input`.
    ///
    /// # Arguments
    ///
    /// - `String` - Current pre-edit UTF-8 composition string (`""` clears pre-edit).
    /// - `Option<(usize, usize)>` - Optional UTF-8 byte selection range `(start, end)` inside `preedit`.
    fn handle_ime_preedit(&mut self, preedit: String, cursor: Option<(usize, usize)>) {
        self.set_caret_blink_secs(0.0);
        let clamped_cursor: Option<(usize, usize)> = if preedit.is_empty() {
            None
        } else {
            cursor.map(|(start_b, end_b): (usize, usize)| {
                let mut sb: usize = start_b.min(preedit.len());
                while sb > 0 && !preedit.is_char_boundary(sb) {
                    sb -= 1;
                }
                let mut eb: usize = end_b.min(preedit.len()).max(sb);
                while eb > sb && !preedit.is_char_boundary(eb) {
                    eb -= 1;
                }
                (sb, eb)
            })
        };
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        {
            let Self {
                input_caret_goal_x, ..
            } = self;
            *input_caret_goal_x = None;
        }
        let scene: SceneHandle = self.get_scene().clone();
        let _: () = scene.with_write(
            |tree: &mut SceneTree| {
                tree.set_caret_visible(true);
                let Some(focused_id) = tree.get_focus().focused_node() else {
                    return;
                };
                let mut changed: bool = false;
                if let Some(node) = tree.get_node_mut(focused_id)
                    && let NodeKind::Input(state) = node.get_mut_kind()
                    && !state.get_disabled()
                    && !state.get_password()
                    && (*state.get_preedit() != preedit
                        || state.get_preedit_cursor() != clamped_cursor)
                {
                    let _: &mut InputNodeState = state.set_preedit(preedit);
                    let _: &mut InputNodeState = state.set_preedit_cursor(clamped_cursor);
                    changed = true;
                }
                if changed {
                    let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                    tree.mark_dirty(focused_id, mask | DIRTY_TEXT);
                    let _: bool =
                        with_native_text_metrics(native_metrics.0, native_metrics.1, || {
                            tree.ensure_input_caret_visible(focused_id)
                        });
                }
            },
            (),
        );
        self.sync_ime_focus();
    }

    /// Commits text into the focused `NodeKind::Input` and fires `EventKind::Change`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable app.
    /// - `String` - Committed UTF-8 text.
    fn handle_text_input(&mut self, text: String) {
        let had_active_preedit: bool = if text.is_empty() {
            self.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_focus()
                        .focused_node()
                        .and_then(|fid: NodeId| tree.get_node(fid))
                        .is_some_and(|node: &SceneNode| {
                            matches!(
                                node.get_kind(),
                                NodeKind::Input(state)
                                    if !state.get_preedit().is_empty()
                                        || state.get_preedit_cursor().is_some()
                            )
                        })
                },
                false,
            )
        } else {
            false
        };
        if text.is_empty() && !had_active_preedit {
            return;
        }
        self.set_caret_blink_secs(0.0);
        let native_metrics: (bool, f32) = (
            self.uses_native_text_metrics(),
            self.get_window_state().get_scale_factor(),
        );
        {
            let Self {
                input_caret_goal_x, ..
            } = self;
            *input_caret_goal_x = None;
        }
        let scene: SceneHandle = self.get_scene().clone();
        let callbacks: Vec<(EventHandler, Event)> = scene.with_write(
            |tree: &mut SceneTree| {
                tree.set_caret_visible(true);
                let Some(focused_id) = tree.get_focus().focused_node() else {
                    return Vec::new();
                };
                let mut out: Vec<(EventHandler, Event)> = Vec::new();
                let mut changed: bool = false;
                if let Some(node) = tree.get_node_mut(focused_id)
                    && let NodeKind::Input(state) = node.get_mut_kind()
                {
                    let allow_newline: bool = state.get_multiline();
                    let normalized: String = text.replace("\r\n", "\n").replace('\r', "\n");
                    let mut sanitized: String = String::with_capacity(normalized.len());
                    for ch in normalized.chars() {
                        if ('\u{F700}'..='\u{F8FF}').contains(&ch) {
                            continue;
                        }
                        if ch == '\n' {
                            if allow_newline {
                                sanitized.push('\n');
                            } else {
                                sanitized.push(' ');
                            }
                        } else if !ch.is_control() {
                            sanitized.push(ch);
                        }
                    }
                    let had_preedit: bool =
                        !state.get_preedit().is_empty() || state.get_preedit_cursor().is_some();
                    if had_preedit {
                        let _: &mut InputNodeState = state.set_preedit(String::new());
                        let _: &mut InputNodeState = state.set_preedit_cursor(None);
                        changed = true;
                    }
                    if !sanitized.is_empty() {
                        state.insert_str(&sanitized);
                        let updated: String = state.get_value().clone();
                        changed = true;
                        if let Some(height_val) = node
                            .get_handlers()
                            .handler_for(&EventKind::Change(String::new()))
                        {
                            out.push((
                                height_val,
                                Event::new(focused_id, EventKind::Change(updated)),
                            ));
                        }
                    }
                }
                if changed {
                    let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                    tree.mark_dirty(focused_id, mask | DIRTY_TEXT);
                    let _: bool =
                        with_native_text_metrics(native_metrics.0, native_metrics.1, || {
                            tree.ensure_input_caret_visible(focused_id)
                        });
                }
                out
            },
            Vec::new(),
        );
        self.sync_ime_focus();
        self.invoke_callbacks(callbacks);
    }

    /// Invokes one UI event callback, isolating panics inside the target node's enclosing error boundary when present.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether the active scene currently has at least one registered error boundary.
    /// - `EventHandler` - Event handler closure to invoke.
    /// - `&Event` - Event payload passed to `handler`.
    fn invoke_single_callback(&self, has_boundaries: bool, handler: EventHandler, event: &Event) {
        if !has_boundaries {
            if let Ok(mut func) = handler.try_borrow_mut() {
                func(event);
            }
            return;
        }
        let tripper_opt: Option<Rc<ErrorBoundaryTripper>> = self
            .get_scene()
            .find_enclosing_error_boundary(event.get_target());
        if let Some(tripper) = tripper_opt {
            let exec_res: Result<(), String> = with_active_error_boundary(tripper.clone(), || {
                run_isolated(|| {
                    if let Ok(mut func) = handler.try_borrow_mut() {
                        func(event);
                    }
                })
            });
            if let Err(err_msg) = exec_res {
                tripper.trip(FaultOrigin::UserCallback, err_msg);
            }
        } else if let Ok(mut func) = handler.try_borrow_mut() {
            func(event);
        }
    }

    /// Invokes collected UI event callbacks outside any `SceneTree` borrow, isolating panics inside mounted error boundaries.
    ///
    /// # Arguments
    ///
    /// - `Vec<(EventHandler, Event)>` - Collected callback/event pairs.
    fn invoke_callbacks(&self, callbacks: Vec<(EventHandler, Event)>) {
        if callbacks.is_empty() {
            return;
        }
        let has_boundaries: bool = self.get_scene().has_error_boundaries();
        let ctx: Context = self.get_context().clone();
        with_context(ctx, || {
            for (handler, event) in callbacks.into_iter() {
                self.invoke_single_callback(has_boundaries, handler, &event);
            }
        });
    }

    /// Binds a Full-App Dynamic WASM `GuestHotSwapManager` to this `App` host runtime.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Rc<RefCell<GuestHotSwapManager>>` - Shared hot-swap manager orchestrating guest compilation, swap, and rollback.
    pub fn enable_guest_hot_swap(&mut self, manager: Rc<RefCell<GuestHotSwapManager>>) {
        let restore_opt: Option<NativeStateRestoreHook> = {
            let Self {
                native_state_restore,
                ..
            } = self;
            native_state_restore.clone()
        };
        if let Ok(mut guard) = manager.try_borrow_mut()
            && restore_opt.is_some()
        {
            guard.set_native_state_restore(restore_opt);
        }
        let has_pending: bool = manager
            .try_borrow()
            .map(|guard: Ref<'_, GuestHotSwapManager>| {
                guard.has_staged_ready() || guard.active_runtime().is_some()
            })
            .unwrap_or(false);
        self.get_dynamic_hub()
            .bind_guest_hot_swap(Rc::clone(&manager));
        let Self {
            guest_hot_swap,
            guest_needs_redraw,
            ..
        } = self;
        *guest_hot_swap = Some(manager);
        *guest_needs_redraw = has_pending;
        if has_pending {
            notify_frame_needed();
        }
    }

    /// Registers or clears a host callback handling `GuestUpdaterCommand` actions emitted by an active Full-App WASM guest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Option<GuestUpdaterCommandHook>` - Host handler invoked when the guest triggers update/proxy/rollback controls.
    pub fn set_guest_updater_command_handler(&mut self, handler: Option<GuestUpdaterCommandHook>) {
        let Self {
            guest_updater_handler,
            ..
        } = self;
        *guest_updater_handler = handler;
    }

    /// Pushes a custom host-to-guest event payload on `channel` directly into the active Full-App WASM guest (or replay buffer while staging).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `&str` - Logical custom channel name.
    /// - `Vec<u8>` - Raw binary message payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a guest manager was bound and received or queued the event.
    pub fn push_guest_custom_event(&mut self, channel: &str, payload: Vec<u8>) -> bool {
        if self.guest_hot_swap_manager().is_none() {
            return false;
        }
        self.forward_guest_event(GuestHostEvent::Custom {
            channel: channel.to_string(),
            payload,
        });
        true
    }

    /// Pushes a serialized `GuestUpdaterSyncState` snapshot to the active Full-App WASM guest on `GUEST_CHANNEL_UPDATER_SYNC`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `&GuestUpdaterSyncState` - Synchronized host updater and proxy status snapshot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when encoded and delivered/queued to the guest.
    pub fn push_guest_updater_sync(&mut self, sync_state: &GuestUpdaterSyncState) -> bool {
        let Ok(bytes) = sync_state.encode_json() else {
            return false;
        };
        self.push_guest_custom_event(GUEST_CHANNEL_UPDATER_SYNC, bytes)
    }

    /// Returns the currently bound `GuestHotSwapManager`, if Full-App Dynamic WASM hot-swap is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Rc<RefCell<GuestHotSwapManager>>>` - Shared hot-swap manager reference when enabled.
    pub fn guest_hot_swap_manager(&self) -> Option<&Rc<RefCell<GuestHotSwapManager>>> {
        let Self { guest_hot_swap, .. } = self;
        guest_hot_swap.as_ref()
    }

    /// Registers built-in native state snapshot and restore hooks used when transitioning between native UI and Full-App WASM guests.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `NativeStateSnapshotHook` - Callback serializing live native state before a Native-to-Guest swap.
    /// - `NativeStateRestoreHook` - Callback restoring state when falling back to native UI.
    pub fn set_native_state_hooks(
        &mut self,
        snapshot: NativeStateSnapshotHook,
        restore: NativeStateRestoreHook,
    ) {
        let mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
            let Self {
                guest_hot_swap,
                native_state_snapshot,
                native_state_restore,
                ..
            } = self;
            *native_state_snapshot = Some(snapshot);
            *native_state_restore = Some(restore.clone());
            guest_hot_swap.clone()
        };
        if let Some(mgr_rc) = mgr_opt
            && let Ok(mut mgr) = mgr_rc.try_borrow_mut()
        {
            mgr.set_native_state_restore(Some(restore));
        }
    }

    /// Returns `true` when a Full-App WASM guest instance is currently active and driving frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active guest runtime is mounted.
    pub fn is_guest_hot_swap_active(&self) -> bool {
        let Self { guest_hot_swap, .. } = self;
        guest_hot_swap
            .as_ref()
            .and_then(|cell: &Rc<RefCell<GuestHotSwapManager>>| cell.try_borrow().ok())
            .is_some_and(|guard: Ref<'_, GuestHotSwapManager>| guard.active_runtime().is_some())
    }

    /// Returns the monotonic generation counter incremented on every guest activation, Guest v1 to v2 swap, LKG rollback, and guest detach.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic guest swap generation counter (`0` when no guest has been activated).
    #[must_use]
    pub fn guest_swap_generation(&self) -> u64 {
        let Self { guest_hot_swap, .. } = self;
        guest_hot_swap
            .as_ref()
            .and_then(|cell: &Rc<RefCell<GuestHotSwapManager>>| cell.try_borrow().ok())
            .map(|guard: Ref<'_, GuestHotSwapManager>| guard.swap_generation())
            .unwrap_or(0)
    }

    /// Returns the active IME text buffer and UTF-16 selection `(text, sel_utf16_start, sel_utf16_len)` for either the active guest WASM input or native focused `NodeKind::Input`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<(String, usize, usize)>` - Active UTF-16 IME context (`Some(("", 0, 0))` for password inputs), or `None` when no non-disabled input is focused.
    #[must_use]
    pub fn active_ime_context(&self) -> Option<(String, usize, usize)> {
        if self.is_guest_hot_swap_active() {
            let Self { guest_hot_swap, .. } = self;
            return guest_hot_swap
                .as_ref()
                .and_then(|cell: &Rc<RefCell<GuestHotSwapManager>>| cell.try_borrow().ok())
                .and_then(|guard: Ref<'_, GuestHotSwapManager>| guard.active_bridge_ime_context());
        }
        self.get_scene().with_read(
            |tree: &SceneTree| -> Option<(String, usize, usize)> {
                let fid: NodeId = tree.get_focus().focused_node()?;
                let node: &SceneNode = tree.get_node(fid)?;
                let NodeKind::Input(state) = node.get_kind() else {
                    return None;
                };
                if state.get_disabled() {
                    return None;
                }
                if state.get_password() {
                    return Some((String::new(), 0, 0));
                }
                let value: &str = state.get_value().as_str();
                let mut caret_b: usize = state.get_caret().min(value.len());
                while caret_b > 0 && !value.is_char_boundary(caret_b) {
                    caret_b -= 1;
                }
                let mut anchor_b: usize = state
                    .get_selection_anchor()
                    .unwrap_or(caret_b)
                    .min(value.len());
                while anchor_b > 0 && !value.is_char_boundary(anchor_b) {
                    anchor_b -= 1;
                }
                let start_b: usize = caret_b.min(anchor_b);
                let end_b: usize = caret_b.max(anchor_b);
                let start_u16: usize = value[..start_b].chars().map(char::len_utf16).sum();
                let len_u16: usize = value[start_b..end_b].chars().map(char::len_utf16).sum();
                Some((value.to_string(), start_u16, len_u16))
            },
            None,
        )
    }

    /// Returns the active IME caret cursor rectangle in logical window coordinates for either the active guest WASM input or native focused `NodeKind::Input`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Active logical IME cursor rectangle, or `None` when no non-disabled input is focused.
    #[must_use]
    pub fn active_ime_cursor_rect(&self) -> Option<Rect> {
        if self.is_guest_hot_swap_active() {
            let Self { guest_hot_swap, .. } = self;
            return guest_hot_swap
                .as_ref()
                .and_then(|cell: &Rc<RefCell<GuestHotSwapManager>>| cell.try_borrow().ok())
                .and_then(|guard: Ref<'_, GuestHotSwapManager>| {
                    guard.active_bridge_ime_cursor_rect()
                });
        }
        self.get_scene().with_read(
            |tree: &SceneTree| -> Option<Rect> {
                let fid: NodeId = tree.get_focus().focused_node()?;
                let node: &SceneNode = tree.get_node(fid)?;
                let NodeKind::Input(state) = node.get_kind() else {
                    return None;
                };
                if state.get_disabled() {
                    return None;
                }
                tree.input_caret_screen_rect(fid)
            },
            None,
        )
    }

    /// Computes grapheme-aligned `(backspaces, deletes)` counts for a surrounding UTF-16 delete request around `(sel_start_u16, sel_len_u16)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active UTF-8 input text buffer.
    /// - `usize` - UTF-16 selection or caret start offset.
    /// - `usize` - UTF-16 selection length (`0` when collapsed).
    /// - `usize` - Requested UTF-16 code units to delete before the caret.
    /// - `usize` - Requested UTF-16 code units to delete after the caret.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Grapheme-aligned `(backspaces, deletes)` key press counts.
    #[must_use]
    fn compute_surrounding_delete_counts(
        value: &str,
        sel_start_u16: usize,
        sel_len_u16: usize,
        before_utf16: usize,
        after_utf16: usize,
    ) -> (usize, usize) {
        if sel_len_u16 > 0 {
            return (1, 0);
        }
        let mut clamped_caret: usize =
            GlyphKey::utf16_offset_to_utf8_byte(value, sel_start_u16).min(value.len());
        while clamped_caret > 0 && !value.is_char_boundary(clamped_caret) {
            clamped_caret -= 1;
        }
        let mut before_clusters: usize = 0;
        if before_utf16 > 0 && clamped_caret > 0 {
            let mut cluster_units: Vec<usize> = Vec::new();
            let mut pos: usize = 0;
            while pos < clamped_caret {
                let next: usize = GlyphKey::next_grapheme_boundary(value, pos);
                if next <= pos {
                    break;
                }
                let slice_end: usize = next.min(clamped_caret);
                let units: usize = value[pos..slice_end].chars().map(char::len_utf16).sum();
                cluster_units.push(units);
                pos = next;
            }
            let mut acc_units: usize = 0;
            for units in cluster_units.into_iter().rev() {
                if acc_units >= before_utf16 {
                    break;
                }
                acc_units = acc_units.saturating_add(units);
                before_clusters = before_clusters.saturating_add(1);
            }
        }
        let mut after_clusters: usize = 0;
        if after_utf16 > 0 && clamped_caret < value.len() {
            let mut pos: usize = clamped_caret;
            let mut acc_units: usize = 0;
            while pos < value.len() && acc_units < after_utf16 {
                let next: usize = GlyphKey::next_grapheme_boundary(value, pos);
                if next <= pos {
                    break;
                }
                let units: usize = value[pos..next].chars().map(char::len_utf16).sum();
                acc_units = acc_units.saturating_add(units);
                after_clusters = after_clusters.saturating_add(1);
                pos = next;
            }
        }
        (before_clusters, after_clusters)
    }

    /// Counts extended grapheme clusters within the UTF-8 byte slice `value[start_b..end_b]`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 text.
    /// - `usize` - Start byte offset.
    /// - `usize` - Exclusive end byte offset.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of grapheme clusters spanning `[start_b, end_b)`.
    #[must_use]
    fn count_grapheme_clusters(value: &str, start_b: usize, end_b: usize) -> usize {
        let lo: usize = start_b.min(end_b).min(value.len());
        let hi: usize = start_b.max(end_b).min(value.len());
        let mut pos: usize = lo;
        let mut count: usize = 0;
        while pos < hi {
            let next: usize = GlyphKey::next_grapheme_boundary(value, pos);
            if next <= pos {
                break;
            }
            count = count.saturating_add(1);
            pos = next.min(hi);
        }
        count
    }

    /// Dispatches a synthetic `KeyDown` and `KeyUp` pair for `code` with `modifiers` through `App::dispatch_window_event`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `WindowId` - Target host window handle.
    /// - `KeyCode` - Logical key code to press and release.
    /// - `Modifiers` - Active modifier state.
    fn dispatch_synthetic_key_tap(&mut self, wid: WindowId, code: KeyCode, modifiers: Modifiers) {
        self.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(code, modifiers, false),
        ));
        self.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(code, modifiers, false),
        ));
    }

    /// Deletes grapheme-aligned surrounding UTF-16 text around the active caret or selection across both native and active guest WASM inputs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `usize` - Number of UTF-16 code units to delete immediately before the caret.
    /// - `usize` - Number of UTF-16 code units to delete immediately after the caret.
    pub fn active_ime_delete_surrounding_utf16(&mut self, before_utf16: usize, after_utf16: usize) {
        if before_utf16 == 0 && after_utf16 == 0 {
            return;
        }
        let guest_active: bool = self.is_guest_hot_swap_active();
        let (backspaces, deletes): (usize, usize) = if !guest_active {
            let native_password_ctx: Option<(String, usize, usize)> = self.get_scene().with_read(
                |tree: &SceneTree| -> Option<(String, usize, usize)> {
                    let fid: NodeId = tree.get_focus().focused_node()?;
                    let node: &SceneNode = tree.get_node(fid)?;
                    let NodeKind::Input(state) = node.get_kind() else {
                        return None;
                    };
                    if state.get_disabled() || !state.get_password() {
                        return None;
                    }
                    let val: &str = state.get_value().as_str();
                    let caret_b: usize = state.get_caret().min(val.len());
                    let anchor_b: usize = state
                        .get_selection_anchor()
                        .unwrap_or(caret_b)
                        .min(val.len());
                    let start_b: usize = caret_b.min(anchor_b);
                    let end_b: usize = caret_b.max(anchor_b);
                    Some((
                        val.to_string(),
                        val[..start_b].chars().map(char::len_utf16).sum(),
                        val[start_b..end_b].chars().map(char::len_utf16).sum(),
                    ))
                },
                None,
            );
            let Some((value, sel_start, sel_len)) =
                native_password_ctx.or_else(|| self.active_ime_context())
            else {
                return;
            };
            Self::compute_surrounding_delete_counts(
                &value,
                sel_start,
                sel_len,
                before_utf16,
                after_utf16,
            )
        } else {
            let Some((value, sel_start, sel_len)) = self.active_ime_context() else {
                return;
            };
            if value.is_empty() && sel_len == 0 {
                (before_utf16.min(64), after_utf16.min(64))
            } else {
                Self::compute_surrounding_delete_counts(
                    &value,
                    sel_start,
                    sel_len,
                    before_utf16,
                    after_utf16,
                )
            }
        };
        let wid: WindowId = self.get_window_state().get_id();
        let mods: Modifiers = Modifiers::default();
        for _ in 0..backspaces {
            self.dispatch_synthetic_key_tap(wid, KeyCode::Backspace, mods);
        }
        for _ in 0..deletes {
            self.dispatch_synthetic_key_tap(wid, KeyCode::Delete, mods);
        }
    }

    /// Replaces the UTF-16 range `[start_utf16, start_utf16 + len_utf16)` with `replacement` across both native and active guest WASM inputs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `usize` - Starting UTF-16 code unit offset of the range to replace.
    /// - `usize` - UTF-16 code unit length of the range to replace.
    /// - `&str` - UTF-8 replacement string (empty deletes the range cleanly).
    pub fn active_ime_replace_utf16(
        &mut self,
        start_utf16: usize,
        len_utf16: usize,
        replacement: &str,
    ) {
        let wid: WindowId = self.get_window_state().get_id();
        let mods: Modifiers = Modifiers::default();
        if !self.is_guest_hot_swap_active() {
            let end_u16: usize = start_utf16.saturating_add(len_utf16);
            let (applied, has_sel): (bool, bool) = self.get_scene().with_write(
                |tree: &mut SceneTree| -> (bool, bool) {
                    let Some(fid) = tree.get_focus().focused_node() else {
                        return (false, false);
                    };
                    let Some(node) = tree.get_node_mut(fid) else {
                        return (false, false);
                    };
                    let NodeKind::Input(state) = node.get_mut_kind() else {
                        return (false, false);
                    };
                    if state.get_disabled() || state.get_password() {
                        return (false, false);
                    }
                    let (start_b, end_b): (usize, usize) = {
                        let value: &str = state.get_value().as_str();
                        (
                            GlyphKey::utf16_offset_to_utf8_byte(value, start_utf16),
                            GlyphKey::utf16_offset_to_utf8_byte(value, end_u16),
                        )
                    };
                    let _: &mut InputNodeState = state.set_selection_anchor(if start_b != end_b {
                        Some(start_b)
                    } else {
                        None
                    });
                    let _: &mut InputNodeState = state.set_caret(end_b);
                    state.clamp_caret();
                    (true, start_b != end_b)
                },
                (false, false),
            );
            if !applied {
                return;
            }
            if replacement.is_empty() {
                if has_sel {
                    self.dispatch_synthetic_key_tap(wid, KeyCode::Backspace, mods);
                }
            } else {
                self.dispatch_window_event(WindowEvent::Ime(
                    wid,
                    ImeEvent::Commit(replacement.to_string()),
                ));
            }
            return;
        }
        let Some((value, cur_sel_start_u16, cur_sel_len_u16)) = self.active_ime_context() else {
            return;
        };
        let end_u16: usize = start_utf16.saturating_add(len_utf16);
        let start_b: usize = GlyphKey::utf16_offset_to_utf8_byte(&value, start_utf16);
        let end_b: usize = GlyphKey::utf16_offset_to_utf8_byte(&value, end_u16);
        let cur_start_b: usize = GlyphKey::utf16_offset_to_utf8_byte(&value, cur_sel_start_u16);
        let cur_end_b: usize = GlyphKey::utf16_offset_to_utf8_byte(
            &value,
            cur_sel_start_u16.saturating_add(cur_sel_len_u16),
        );
        if cur_sel_len_u16 > 0 && cur_start_b == start_b && cur_end_b == end_b {
            if replacement.is_empty() {
                self.dispatch_synthetic_key_tap(wid, KeyCode::Backspace, mods);
            } else {
                self.dispatch_window_event(WindowEvent::Ime(
                    wid,
                    ImeEvent::Commit(replacement.to_string()),
                ));
            }
            return;
        }
        let cur_b: usize = if cur_sel_len_u16 > 0 {
            if start_b <= cur_start_b {
                self.dispatch_synthetic_key_tap(wid, KeyCode::ArrowLeft, mods);
                cur_start_b
            } else {
                self.dispatch_synthetic_key_tap(wid, KeyCode::ArrowRight, mods);
                cur_end_b
            }
        } else {
            cur_start_b
        };
        if start_b < cur_b {
            let left_steps: usize = Self::count_grapheme_clusters(&value, start_b, cur_b);
            for _ in 0..left_steps {
                self.dispatch_synthetic_key_tap(wid, KeyCode::ArrowLeft, mods);
            }
        } else if start_b > cur_b {
            let right_steps: usize = Self::count_grapheme_clusters(&value, cur_b, start_b);
            for _ in 0..right_steps {
                self.dispatch_synthetic_key_tap(wid, KeyCode::ArrowRight, mods);
            }
        }
        let del_steps: usize = Self::count_grapheme_clusters(&value, start_b, end_b);
        for _ in 0..del_steps {
            self.dispatch_synthetic_key_tap(wid, KeyCode::Delete, mods);
        }
        if !replacement.is_empty() {
            self.dispatch_window_event(WindowEvent::Ime(
                wid,
                ImeEvent::Commit(replacement.to_string()),
            ));
        }
    }

    /// Resolves a normalized BCP-47 host locale tag from the live `Context` locale signal or host OS environment variables.
    ///
    /// # Arguments
    ///
    /// - `&str` - Active locale string stored on `Context::get_locale()`.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized BCP-47 locale tag (for example `"zh-CN"` or `"en-US"`).
    #[must_use]
    pub(crate) fn resolve_guest_host_locale(ctx_locale: &str) -> String {
        let trimmed_ctx: &str = ctx_locale.trim();
        if !trimmed_ctx.is_empty() && trimmed_ctx != GUEST_HOST_DEFAULT_LOCALE {
            return trimmed_ctx
                .chars()
                .map(|ch: char| if ch == '_' { '-' } else { ch })
                .collect();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let env_keys: [&str; 4] = [
                ENV_GUEST_LOCALE_OVERRIDE,
                ENV_GUEST_LOCALE_LC_ALL,
                ENV_GUEST_LOCALE_LC_MESSAGES,
                ENV_GUEST_LOCALE_LANG,
            ];
            for key in env_keys {
                if let Ok(raw_val) = env::var(key) {
                    let base: &str = raw_val
                        .trim()
                        .split(['.', '@'])
                        .next()
                        .unwrap_or_default()
                        .trim();
                    if !base.is_empty()
                        && !base.eq_ignore_ascii_case(GUEST_LOCALE_POSIX_C)
                        && !base.eq_ignore_ascii_case(GUEST_LOCALE_POSIX_NAME)
                    {
                        return base
                            .chars()
                            .map(|ch: char| if ch == '_' { '-' } else { ch })
                            .collect();
                    }
                }
            }
        }
        if !trimmed_ctx.is_empty() {
            trimmed_ctx
                .chars()
                .map(|ch: char| if ch == '_' { '-' } else { ch })
                .collect()
        } else {
            GUEST_HOST_DEFAULT_LOCALE.to_string()
        }
    }

    /// Builds a normalized `GuestHostInit` descriptor from the current live `App` viewport, DPI, safe area, theme, and platform.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    /// - `&str` - Candidate guest application version string.
    ///
    /// # Returns
    ///
    /// - `GuestHostInit` - Populated host initialization descriptor.
    pub fn build_guest_host_init(&self, app_version: &str) -> GuestHostInit {
        let ws: WindowState = self.get_window_state();
        let safe: SafeAreaInsets = self.get_context().safe_area();
        let dark: bool = self.get_context().theme_mode() == ThemeMode::Dark;
        let kb_visible: bool = self.get_context().keyboard_visible();
        let kb_height: f32 = self.get_context().keyboard_height();
        let ctx_locale: String = self.get_context().locale();
        let resolved_locale: String = Self::resolve_guest_host_locale(&ctx_locale);
        let plat_name: &str = match self.platform_kind() {
            PlatformKind::MacOs => GUEST_PLAT_MACOS,
            PlatformKind::Windows => GUEST_PLAT_WINDOWS,
            PlatformKind::Linux => GUEST_PLAT_LINUX,
            PlatformKind::Android => GUEST_PLAT_ANDROID,
            PlatformKind::Ios => GUEST_PLAT_IOS,
            PlatformKind::IpadOs => GUEST_PLAT_IPADOS,
            PlatformKind::Web => GUEST_PLAT_WEB,
            PlatformKind::HarmonyOs => GUEST_PLAT_HARMONYOS,
            PlatformKind::Wearable => GUEST_PLAT_WEARABLE,
            PlatformKind::Headless => GUEST_PLAT_HEADLESS,
            _ => GUEST_PLAT_OTHER,
        };
        let host_target: ReleaseTarget = ReleaseTarget::current();
        let mut init: GuestHostInit = GuestHostInit::default();
        init.set_viewport_width(ws.get_logical_width().max(1.0));
        init.set_viewport_height(ws.get_logical_height().max(1.0));
        init.set_scale_factor(ws.get_scale_factor().clamp(0.25, 16.0));
        init.set_safe_area([
            safe.get_top(),
            safe.get_right(),
            safe.get_bottom(),
            safe.get_left(),
        ]);
        init.set_dark_mode(dark);
        init.set_platform_name(plat_name.to_string());
        init.set_host_arch(host_target.get_arch().clone());
        init.set_host_is_simulator(host_target.get_is_simulator());
        init.set_keyboard_visible(kb_visible);
        init.set_keyboard_height(kb_height);
        init.set_locale(resolved_locale);
        init.set_app_version(app_version.to_string());
        init.set_host_version(GUEST_HOST_RUNTIME_VERSION.to_string());
        init.set_unix_time_ms(AppGuestHostBridge::current_unix_ms());
        init
    }

    /// Returns `true` when the bound `GuestHotSwapManager` has background compilation in flight, a staged module ready, unconfirmed cold-start health, or pending guest redraw work.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the event loop must wake for guest work.
    fn has_pending_guest_work(&self) -> bool {
        let Self {
            guest_hot_swap,
            guest_needs_redraw,
            ..
        } = self;
        let Some(mgr_rc) = guest_hot_swap else {
            return false;
        };
        mgr_rc
            .try_borrow()
            .map(|guard: Ref<'_, GuestHotSwapManager>| {
                guard.is_staging()
                    || guard.has_staged_ready()
                    || (guard.active_runtime().is_some()
                        && (*guest_needs_redraw
                            || !guard.is_health_confirmed()
                            || guard.has_pending_bridge_host_events()))
            })
            .unwrap_or(false)
    }

    /// Forwards a host `WindowEvent` or `SystemEvent` to the active guest instance or replay ring buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `GuestHostEvent` - Encodable host event envelope.
    fn forward_guest_event(&mut self, event: GuestHostEvent) {
        let mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
            let Self { guest_hot_swap, .. } = self;
            guest_hot_swap.clone()
        };
        let Some(mgr_rc) = mgr_opt else {
            return;
        };
        let mut fell_back_to_native: bool = false;
        let mut rolled_back_to_lkg: bool = false;
        let mut mark_redraw: bool = false;
        if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
            if mgr.has_staged_ready() {
                mgr.push_event(event);
                mark_redraw = true;
            } else if mgr.active_runtime().is_some() {
                let swap_gen_before: u64 = mgr.swap_generation();
                match mgr.handle_event(&event) {
                    Ok(_) => {
                        mark_redraw = true;
                    }
                    Err(err) => {
                        if mgr.active_runtime().is_some()
                            && mgr.swap_generation() != swap_gen_before
                        {
                            rolled_back_to_lkg = true;
                            mark_redraw = true;
                        } else {
                            let err_msg: String = err.to_string();
                            Self::detach_trapped_guest(&mut mgr, &err_msg);
                            fell_back_to_native = true;
                        }
                    }
                }
            }
        }
        if rolled_back_to_lkg {
            let wid: WindowId = self.get_window_state().get_id();
            self.sync_ime_context_if_changed(wid, "", 0, 0);
            self.set_last_ime_context_sig((0, 0, 0));
        }
        if mark_redraw {
            self.drain_active_guest_bridge_commands(&mgr_rc);
            self.set_guest_needs_redraw(true);
            notify_frame_needed();
        }
        if fell_back_to_native {
            self.restore_native_state_after_guest_exit();
        }
    }

    /// Shuts down and quarantines an unrecoverable active guest when no warm LKG instance remains.
    ///
    /// # Arguments
    ///
    /// - `&mut GuestHotSwapManager` - Mutable guest hot-swap manager.
    /// - `&str` - Diagnostic fallback reason string.
    fn detach_trapped_guest(mgr: &mut GuestHotSwapManager, reason: &str) {
        let diag: String = if reason.trim().is_empty() {
            GUEST_FALLBACK_REASON_TRAP.to_string()
        } else {
            reason.to_string()
        };
        if let Some(mut faulty) = mgr.active.take() {
            let bad_sha: String = faulty.get_sha256().to_string();
            faulty.shutdown();
            let _: bool = mgr.quarantined_hashes.insert(bad_sha.clone());
            if let Some(store) = mgr.persistence.as_ref() {
                let _: Result<GuestPersistenceMetadata, GuestRuntimeError> =
                    store.quarantine_and_rollback(&bad_sha);
            }
            for item in mgr.version_history.iter_mut() {
                item.set_active(false);
            }
            mgr.healthy_frames = 0;
            mgr.health_confirmed = false;
            mgr.last_error = Some(diag.clone());
            mgr.bump_swap_generation();
            mgr.state = GuestHotSwapState::RolledBack {
                version: GUEST_HOST_RUNTIME_VERSION.to_string(),
                sha256: String::new(),
                reason: diag,
            };
        }
    }

    /// Invokes the registered native state restore hook (when present) and forces a full native redraw.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    fn restore_native_state_after_guest_exit(&mut self) {
        let wid: WindowId = self.get_window_state().get_id();
        self.sync_ime_context_if_changed(wid, "", 0, 0);
        self.set_last_ime_context_sig((0, 0, 0));
        self.set_last_guest_was_active(false);
        let restore_pair: Option<(NativeStateRestoreHook, GuestSwapEnvelope)> = {
            let Self {
                native_state_restore,
                last_guest_envelope,
                ..
            } = self;
            native_state_restore
                .clone()
                .zip(last_guest_envelope.clone())
        };
        if let Some((restore_cb, envelope)) = restore_pair {
            let _: Result<(), GuestAbiError> = restore_cb(envelope);
        }
        self.set_guest_needs_redraw(false);
        self.set_pending_full_damage(FullRedrawReason::Forced);
        notify_frame_needed();
    }

    /// Executes staged guest swap, guest tick, guest `DisplayList` render, and native presentation when a guest is staged or active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `bool` - Whether OS input events were dispatched on this frame.
    /// - `u64` - Input phase timing in microseconds.
    /// - `&mut PhaseMark` - Active frame telemetry phase stopwatch.
    ///
    /// # Returns
    ///
    /// - `Result<Option<FrameStats>, PlatformError>` - `Ok(Some(stats))` when the guest handled this frame, or `Ok(None)` to run built-in native UI.
    fn try_step_guest_frame(
        &mut self,
        had_input_events: bool,
        input_us: u64,
        phase_mark: &mut PhaseMark,
    ) -> Result<Option<FrameStats>, PlatformError> {
        let mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
            let Self { guest_hot_swap, .. } = self;
            guest_hot_swap.clone()
        };
        let Some(mgr_rc) = mgr_opt else {
            return Ok(None);
        };
        let ws: WindowState = self.get_window_state();
        let viewport: Size = Size::new(
            ws.get_logical_width().max(1.0),
            ws.get_logical_height().max(1.0),
        );
        let scale: f32 = ws.get_scale_factor().clamp(0.25, 16.0);
        let phys_w: u32 = ws
            .get_physical_width()
            .max((viewport.get_width() * scale).round().max(1.0) as u32);
        let phys_h: u32 = ws
            .get_physical_height()
            .max((viewport.get_height() * scale).round().max(1.0) as u32);
        let clear: Color = self.get_config().get_clear_color();
        let raw_dt: f32 = self.get_frame_clock().get_delta_secs();
        let native_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        let wall_dt: f32 = if raw_dt > RUNNER_MIN_FRAME_DT_SECS {
            raw_dt.clamp(RUNNER_MIN_FRAME_DT_SECS, 0.05)
        } else {
            1.0 / native_hz
        };
        let dt_ns: u64 = ((wall_dt.max(0.0) as f64) * 1_000_000_000.0).round() as u64;
        let now_ns: u64 = self.get_monotonic_clock_ns().saturating_add(dt_ns.max(1));
        self.set_monotonic_clock_ns(now_ns);
        let mut swapped_display_list: Option<DisplayList> = None;
        let mut guest_is_active: bool = false;
        let mut guest_health_confirmed: bool = true;
        let mut need_native_restore: bool = false;
        let mut guest_tick_render: bool = false;
        let mut guest_tick_animating: bool = false;
        if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
            if let Err(stage_err) = mgr.poll_staged() {
                let stage_msg: String = stage_err.to_string();
                let _: bool = SystemCapabilities::dispatch_native_action(
                    APP_GUEST_LOG_NATIVE_ACTION,
                    APP_GUEST_LOG_LEVEL_ERROR,
                    &stage_msg,
                );
            }
            if mgr.has_staged_ready() {
                let was_native: bool = mgr.active_runtime().is_none();
                let staged_ver: String = mgr
                    .staged
                    .as_ref()
                    .map(|module: &StagedGuestModule| module.get_version().to_string())
                    .unwrap_or_else(|| GUEST_HOST_RUNTIME_VERSION.to_string());
                let init_desc: GuestHostInit = self.build_guest_host_init(&staged_ver);
                let native_snap: Option<GuestSwapEnvelope> = if was_native {
                    let Self {
                        native_state_snapshot,
                        ..
                    } = self;
                    native_state_snapshot
                        .as_ref()
                        .map(|cb: &NativeStateSnapshotHook| cb())
                } else {
                    None
                };
                let guest_http: Option<ReleaseHttpHandler> = {
                    let Self {
                        guest_http_handler, ..
                    } = self;
                    guest_http_handler.clone()
                };
                let bridge: AppGuestHostBridge = AppGuestHostBridge::with_host_services(
                    self.get_context().storage_handle(),
                    self.uses_native_text_metrics(),
                    scale,
                )
                .with_http_handler(guest_http);
                if let Some(envelope) = native_snap.as_ref() {
                    let Self {
                        last_guest_envelope,
                        ..
                    } = self;
                    *last_guest_envelope = Some(envelope.clone());
                }
                match mgr.commit_staged_swap_with_initial_snapshot(
                    &init_desc,
                    Box::new(bridge),
                    native_snap.as_ref(),
                    viewport,
                    scale,
                ) {
                    Ok(staged_dl) => {
                        swapped_display_list = Some(staged_dl);
                        guest_is_active = true;
                    }
                    Err(commit_err) => {
                        let commit_msg: String = commit_err.to_string();
                        let _: bool = SystemCapabilities::dispatch_native_action(
                            APP_GUEST_LOG_NATIVE_ACTION,
                            APP_GUEST_LOG_LEVEL_ERROR,
                            &commit_msg,
                        );
                        guest_is_active = mgr.active_runtime().is_some();
                        if !guest_is_active && !was_native {
                            need_native_restore = true;
                        }
                    }
                }
            } else {
                guest_is_active = mgr.active_runtime().is_some();
            }
            if guest_is_active {
                mgr.set_bridge_scale_factor(scale);
                guest_health_confirmed = mgr.is_health_confirmed();
                let async_events: Vec<GuestHostEvent> = mgr.drain_bridge_host_events();
                for host_ev in async_events.into_iter() {
                    let swap_gen_before: u64 = mgr.swap_generation();
                    if let Err(err) = mgr.handle_event(&host_ev) {
                        if mgr.active_runtime().is_some()
                            && mgr.swap_generation() != swap_gen_before
                        {
                            guest_tick_render = true;
                        } else {
                            let err_msg: String = err.to_string();
                            Self::detach_trapped_guest(&mut mgr, &err_msg);
                            guest_is_active = false;
                            need_native_restore = true;
                        }
                        break;
                    }
                    guest_tick_render = true;
                }
            }
            if guest_is_active && swapped_display_list.is_none() {
                let swap_gen_before: u64 = mgr.swap_generation();
                match mgr.tick(now_ns, dt_ns) {
                    Ok(outcome) => {
                        guest_tick_render = guest_tick_render || outcome.needs_render();
                        guest_tick_animating = outcome.is_animating();
                    }
                    Err(err) => {
                        if mgr.active_runtime().is_some()
                            && mgr.swap_generation() != swap_gen_before
                        {
                            guest_tick_render = true;
                        } else {
                            let err_msg: String = err.to_string();
                            Self::detach_trapped_guest(&mut mgr, &err_msg);
                            guest_is_active = false;
                            need_native_restore = true;
                        }
                    }
                }
            }
        }
        if swapped_display_list.is_some() {
            let wid: WindowId = self.get_window_state().get_id();
            self.sync_ime_context_if_changed(wid, "", 0, 0);
            self.set_last_ime_context_sig((0, 0, 0));
        }
        if guest_is_active {
            self.set_last_guest_was_active(true);
            self.drain_active_guest_bridge_commands(&mgr_rc);
        }
        if need_native_restore {
            self.restore_native_state_after_guest_exit();
            return Ok(None);
        }
        if !guest_is_active {
            if self.get_last_guest_was_active() {
                let wid: WindowId = self.get_window_state().get_id();
                self.sync_ime_context_if_changed(wid, "", 0, 0);
                self.set_last_ime_context_sig((0, 0, 0));
                self.set_last_guest_was_active(false);
                self.set_pending_full_damage(FullRedrawReason::Forced);
            }
            self.set_guest_needs_redraw(false);
            return Ok(None);
        }
        let should_render: bool = swapped_display_list.is_some()
            || guest_tick_render
            || guest_tick_animating
            || had_input_events
            || !guest_health_confirmed
            || self.get_guest_needs_redraw()
            || self.get_pending_full_redraw_reason() != FullRedrawReason::None;
        let reactive_us: u64 = Self::phase_lap_us(phase_mark);
        if let Some(staged_dl) = swapped_display_list {
            let effective_clear: Color = match staged_dl.get_commands().first() {
                Some(DrawCommand::Clear(guest_clear)) => *guest_clear,
                _ => clear,
            };
            let staged_split: usize = staged_dl.get_portal_split_index();
            if !self.is_immersive_fullscreen() && staged_split > 0 {
                let staged_cmds: &[DrawCommand] = staged_dl.get_commands().as_slice();
                let staged_base: &[DrawCommand] =
                    &staged_cmds[..staged_split.min(staged_cmds.len())];
                let guest_bg: Color = Self::detect_display_list_background(staged_base, viewport)
                    .unwrap_or(effective_clear);
                self.sync_window_background_color(guest_bg, true);
            }
            let mut params: FrameRenderParams = FrameRenderParams::new(viewport)
                .with_scale(scale)
                .with_physical_size(phys_w, phys_h);
            let _: &mut FrameRenderParams = params
                .set_clear_color(effective_clear)
                .set_damage(DamageRegion::full());
            let frame_stats: FrameStats = self
                .get_mut_renderer()
                .render_display_list(&staged_dl, &params)?;
            let raster_us: u64 = Self::phase_lap_us(phase_mark);
            let presented: FrameStats = self.present_guest_rendered_frame(
                frame_stats,
                effective_clear,
                (viewport, scale, phys_w, phys_h),
                (input_us, reactive_us, raster_us),
                phase_mark,
            )?;
            let still_confirming: bool = if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
                mgr.record_presented_frame();
                !mgr.is_health_confirmed()
            } else {
                false
            };
            let keep_pumping: bool = guest_tick_animating || still_confirming;
            self.set_guest_needs_redraw(keep_pumping);
            if keep_pumping {
                notify_frame_needed();
            }
            return Ok(Some(presented));
        }
        if !should_render {
            let last: FrameStats = self.get_renderer().get_last_stats();
            let mut skipped: FrameStats = last;
            skipped.set_submit_outcome(FrameSubmitOutcome::SkippedNoDamage);
            skipped.set_draw_commands(0);
            skipped.set_pixels_shaded(0);
            return Ok(Some(skipped));
        }
        let swap_gen_before_render: u64 = mgr_rc
            .try_borrow()
            .map(|mgr: Ref<'_, GuestHotSwapManager>| mgr.swap_generation())
            .unwrap_or(0);
        let render_result: Result<bool, GuestRuntimeError> = {
            let Self { renderer, .. } = self;
            if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
                mgr.render_into(viewport, scale, renderer.get_mut_display_list())
            } else {
                Ok(false)
            }
        };
        self.drain_active_guest_bridge_commands(&mgr_rc);
        let still_confirming: bool = mgr_rc
            .try_borrow()
            .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                mgr.active_runtime().is_some() && !mgr.is_health_confirmed()
            })
            .unwrap_or(false);
        match render_result {
            Ok(true) => {
                let effective_clear: Color = match self
                    .get_renderer()
                    .get_display_list()
                    .get_commands()
                    .first()
                {
                    Some(DrawCommand::Clear(guest_clear)) => *guest_clear,
                    _ => clear,
                };
                let cur_dl: &DisplayList = self.get_renderer().get_display_list();
                let cur_split: usize = cur_dl.get_portal_split_index();
                if !self.is_immersive_fullscreen() && cur_split > 0 {
                    let cur_cmds: &[DrawCommand] = cur_dl.get_commands().as_slice();
                    let cur_base: &[DrawCommand] = &cur_cmds[..cur_split.min(cur_cmds.len())];
                    let guest_bg: Color = Self::detect_display_list_background(cur_base, viewport)
                        .unwrap_or(effective_clear);
                    self.sync_window_background_color(guest_bg, true);
                }
                let mut params: FrameRenderParams = FrameRenderParams::new(viewport)
                    .with_scale(scale)
                    .with_physical_size(phys_w, phys_h);
                let _: &mut FrameRenderParams = params
                    .set_clear_color(effective_clear)
                    .set_damage(DamageRegion::full());
                let frame_stats: FrameStats = self
                    .get_mut_renderer()
                    .render_current_display_list(&params)?;
                let raster_us: u64 = Self::phase_lap_us(phase_mark);
                let keep_pumping: bool = guest_tick_animating || still_confirming;
                self.set_guest_needs_redraw(keep_pumping);
                if keep_pumping {
                    notify_frame_needed();
                }
                self.present_guest_rendered_frame(
                    frame_stats,
                    effective_clear,
                    (viewport, scale, phys_w, phys_h),
                    (input_us, reactive_us, raster_us),
                    phase_mark,
                )
                .map(Some)
            }
            Ok(false) => {
                self.set_guest_needs_redraw(still_confirming);
                if still_confirming {
                    notify_frame_needed();
                }
                let mut skipped: FrameStats = self.get_renderer().get_last_stats();
                skipped.set_submit_outcome(FrameSubmitOutcome::SkippedNoDamage);
                skipped.set_draw_commands(0);
                skipped.set_pixels_shaded(0);
                Ok(Some(skipped))
            }
            Err(err) => {
                let recovered_lkg: bool = mgr_rc
                    .try_borrow()
                    .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                        mgr.active_runtime().is_some()
                            && mgr.swap_generation() != swap_gen_before_render
                    })
                    .unwrap_or(false);
                if recovered_lkg {
                    let wid: WindowId = self.get_window_state().get_id();
                    self.sync_ime_context_if_changed(wid, "", 0, 0);
                    self.set_last_ime_context_sig((0, 0, 0));
                    self.set_guest_needs_redraw(true);
                    notify_frame_needed();
                    let mut skipped: FrameStats = self.get_renderer().get_last_stats();
                    skipped.set_submit_outcome(FrameSubmitOutcome::SkippedNoDamage);
                    skipped.set_draw_commands(0);
                    skipped.set_pixels_shaded(0);
                    return Ok(Some(skipped));
                }
                let err_msg: String = err.to_string();
                if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
                    Self::detach_trapped_guest(&mut mgr, &err_msg);
                }
                self.restore_native_state_after_guest_exit();
                Ok(None)
            }
        }
    }

    /// Drains pending `WindowCommand` and `GuestUpdaterCommand` items queued by the active guest bridge and flushes them immediately on the host.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `&Rc<RefCell<GuestHotSwapManager>>` - Shared guest hot-swap manager handle.
    fn drain_active_guest_bridge_commands(&mut self, mgr_rc: &Rc<RefCell<GuestHotSwapManager>>) {
        let (bridge_cmds, updater_cmds, ime_update): GuestBridgeDrainBatch = mgr_rc
            .try_borrow_mut()
            .map(|mut mgr: RefMut<'_, GuestHotSwapManager>| {
                (
                    mgr.drain_bridge_window_commands(),
                    mgr.drain_bridge_updater_commands(),
                    mgr.drain_bridge_ime_context(),
                )
            })
            .unwrap_or_default();
        let host_wid: WindowId = self.get_window_state().get_id();
        if let Some(next_ime) = ime_update {
            match next_ime {
                Some((text, sel_start, sel_len)) => {
                    self.sync_ime_context_if_changed(host_wid, &text, sel_start, sel_len);
                }
                None => {
                    self.sync_ime_context_if_changed(host_wid, "", 0, 0);
                }
            }
        }
        if !bridge_cmds.is_empty() {
            for cmd in bridge_cmds.into_iter() {
                self.queue_window_command(Self::rebind_window_command_id(cmd, host_wid));
            }
            let _: Result<(), PlatformError> = self.flush_window_commands();
        }
        if !updater_cmds.is_empty() {
            let handler_opt: Option<GuestUpdaterCommandHook> = {
                let Self {
                    guest_updater_handler,
                    ..
                } = self;
                guest_updater_handler.clone()
            };
            if let Some(handler) = handler_opt {
                for cmd in updater_cmds.into_iter() {
                    handler(cmd);
                }
            }
        }
    }

    /// Presents a guest-rendered native GPU or Software frame through the active `PlatformBackend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `FrameStats` - Frame statistics produced by `Renderer::render_display_list`.
    /// - `Color` - Surface clear color.
    /// - `(Size, f32, u32, u32)` - Logical viewport, DPI scale, physical width, and physical height.
    /// - `(u64, u64, u64)` - Input, reactive/guest, and raster phase timings in microseconds.
    /// - `&mut PhaseMark` - Active phase stopwatch.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Presented frame statistics.
    fn present_guest_rendered_frame(
        &mut self,
        mut frame_stats: FrameStats,
        clear: Color,
        surface_dims: (Size, f32, u32, u32),
        phase_timings: (u64, u64, u64),
        phase_mark: &mut PhaseMark,
    ) -> Result<FrameStats, PlatformError> {
        let (viewport, scale, phys_w, phys_h): (Size, f32, u32, u32) = surface_dims;
        let (input_us, reactive_us, raster_us): (u64, u64, u64) = phase_timings;
        let damage: DamageRegion = DamageRegion::full();
        let window_id: WindowId = self.get_window_state().get_id();
        let present_res: Result<(), PlatformError> = {
            let Self {
                platform, renderer, ..
            } = self;
            let try_direct_gpu: bool =
                frame_stats.get_gpu_direct_draw() || renderer.framebuffer().is_none();
            if try_direct_gpu {
                if let Some(submit_res) =
                    renderer.with_direct_gpu_submission(clear, |submission: &GpuFrameSubmission| {
                        platform.present_gpu_frame(window_id, submission)
                    })
                {
                    match submit_res {
                        Ok(receipt) if receipt.get_presented() && !receipt.get_device_lost() => {
                            Ok(())
                        }
                        Ok(_) | Err(PlatformError::SurfaceError(_)) => {
                            renderer.invalidate_gpu_surface_resources();
                            let _: bool = renderer.recover_gpu_present_fault(damage);
                            frame_stats.set_active_mode(RenderMode::Software);
                            frame_stats.set_gpu_direct_draw(false);
                            if let Some(fb) = renderer.framebuffer() {
                                platform.present_framebuffer_region(window_id, fb, damage)
                            } else {
                                Err(PlatformError::SurfaceError(
                                    ERR_GPU_PRESENT_NO_FRAME.to_string(),
                                ))
                            }
                        }
                        Err(other_err) => Err(other_err),
                    }
                } else if let Some(frame_pixels) = renderer.framebuffer() {
                    platform.present_framebuffer_region(window_id, frame_pixels, damage)
                } else {
                    Err(PlatformError::SurfaceError(
                        ERR_GPU_PRESENT_NO_FRAME.to_string(),
                    ))
                }
            } else if let Some(frame_pixels) = renderer.framebuffer() {
                platform.present_framebuffer_region(window_id, frame_pixels, damage)
            } else {
                Err(PlatformError::SurfaceError(
                    ERR_GPU_PRESENT_NO_FRAME.to_string(),
                ))
            }
        };
        let present_us: u64 = Self::phase_lap_us(phase_mark);
        let target_hz: f32 = self.target_hz();
        let native_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        let dirty_area_ratio: f32 = Self::compute_dirty_area_ratio(damage, phys_w, phys_h);
        if let Err(err) = present_res {
            self.get_mut_renderer().invalidate_gpu_surface_resources();
            self.get_mut_surface_present().record_submit_failed();
            frame_stats.set_submit_outcome(FrameSubmitOutcome::SubmitFailed);
            return Err(err);
        }
        let present_ts_ns: u64 = self.get_monotonic_clock_ns();
        self.get_mut_surface_present()
            .record_submitted(Some(present_ts_ns));
        frame_stats.set_submit_outcome(FrameSubmitOutcome::Submitted);
        self.set_last_frame_damage(damage);
        self.set_last_rendered_viewport(viewport);
        self.set_last_rendered_scale(scale);
        self.set_last_native_text_metrics(self.uses_native_text_metrics());
        self.set_pending_damage(DamageRegion::default());
        self.set_pending_full_redraw_reason(FullRedrawReason::None);
        self.set_last_frame_telemetry(FrameTelemetry {
            frame_id: frame_stats.get_frame_index(),
            phases: FramePhaseMetrics {
                input_us,
                reactive_us,
                layout_us: 0,
                paint_list_us: 0,
                raster_us,
                present_us,
            },
            dirty_area_ratio,
            full_redraw_reason: FullRedrawReason::Forced,
            target_hz,
            present_fps: self.get_active_present_fps(),
            is_idle: false,
            layout_nodes: frame_stats.get_layout_nodes(),
            draw_commands: frame_stats.get_draw_commands(),
            pixels_shaded: frame_stats.get_pixels_shaded(),
            target_refresh_mode_hz: native_hz,
            callback_rate_hz: self.get_last_callback_rate_hz(),
            has_callback_sample: self.get_has_callback_rate_sample(),
            completed_frame_rate_hz: target_hz,
            has_completed_sample: true,
            present_timestamp_ns: present_ts_ns,
            has_present_timestamp: true,
            submit_outcome: FrameSubmitOutcome::Submitted,
            composite_only: false,
            layout_telemetry: self.get_layout_engine().layout_telemetry(),
        });
        Ok(frame_stats)
    }

    /// Rebinds a host `WindowEvent` to this `App`'s local `WindowId` so guest-hosted full applications process host input events regardless of host window numbering.
    ///
    /// # Arguments
    ///
    /// - `&WindowEvent` - Incoming host window event.
    /// - `WindowId` - Local guest application window handle.
    ///
    /// # Returns
    ///
    /// - `WindowEvent` - Cloned event bound to `local_wid`.
    #[must_use]
    fn rebind_window_event_id(event: &WindowEvent, local_wid: WindowId) -> WindowEvent {
        match event {
            WindowEvent::Resized(_, w, h, scale) => WindowEvent::Resized(local_wid, *w, *h, *scale),
            WindowEvent::SafeAreaChanged(_, insets) => {
                WindowEvent::SafeAreaChanged(local_wid, *insets)
            }
            WindowEvent::ThemeChanged(_, mode) => WindowEvent::ThemeChanged(local_wid, *mode),
            WindowEvent::Focused(_, focused) => WindowEvent::Focused(local_wid, *focused),
            WindowEvent::CloseRequested(_) => WindowEvent::CloseRequested(local_wid),
            WindowEvent::PointerDown(_, ptr) => WindowEvent::PointerDown(local_wid, *ptr),
            WindowEvent::PointerMove(_, ptr) => WindowEvent::PointerMove(local_wid, *ptr),
            WindowEvent::PointerUp(_, ptr) => WindowEvent::PointerUp(local_wid, *ptr),
            WindowEvent::PointerLeave(_) => WindowEvent::PointerLeave(local_wid),
            WindowEvent::PointerCancel(_, pid) => WindowEvent::PointerCancel(local_wid, *pid),
            WindowEvent::PointerLockChanged(_, locked) => {
                WindowEvent::PointerLockChanged(local_wid, *locked)
            }
            WindowEvent::Scroll(_, delta) => WindowEvent::Scroll(local_wid, *delta),
            WindowEvent::KeyDown(_, key) => WindowEvent::KeyDown(local_wid, *key),
            WindowEvent::KeyUp(_, key) => WindowEvent::KeyUp(local_wid, *key),
            WindowEvent::TextInput(_, text) => WindowEvent::TextInput(local_wid, text.clone()),
            WindowEvent::Ime(_, ime) => WindowEvent::Ime(local_wid, ime.clone()),
            WindowEvent::Lifecycle(lc) => WindowEvent::Lifecycle(*lc),
            WindowEvent::RedrawRequested(_) => WindowEvent::RedrawRequested(local_wid),
            WindowEvent::DeepLink(link) => WindowEvent::DeepLink(link.clone()),
            WindowEvent::System(sys) => WindowEvent::System(sys.clone()),
            WindowEvent::FileDrop(_, drop_evt) => {
                WindowEvent::FileDrop(local_wid, drop_evt.clone())
            }
            WindowEvent::Gamepad(_, gp_evt) => WindowEvent::Gamepad(local_wid, gp_evt.clone()),
        }
    }

    /// Computes the live screen-space `ImeCandidateAnchor` from the currently focused `NodeKind::Input` so OS IME candidate bars align beneath the active caret.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `ImeCandidateAnchor` - Active caret anchor geometry or inactive default when no input is focused.
    #[must_use]
    pub fn ime_candidate_anchor(&self) -> ImeCandidateAnchor {
        self.get_scene().with_read(
            |tree: &SceneTree| {
                let Some(fid) = tree.get_focus().focused_node() else {
                    return ImeCandidateAnchor::default();
                };
                let Some(node) = tree.get_node(fid) else {
                    return ImeCandidateAnchor::default();
                };
                if !matches!(node.get_kind(), NodeKind::Input(_)) {
                    return ImeCandidateAnchor::default();
                }
                let screen_rect: Rect = tree
                    .node_screen_bounds(fid)
                    .unwrap_or_else(|| node.get_layout_box().get_bounds());
                let font_size: f32 = node.style_ref().text_ref().get_font_size().max(12.0);
                let pad: Edges = node.style_ref().layout_ref().get_padding();
                let anchor_rect: Rect = Rect::new(
                    screen_rect.get_x() + pad.get_left(),
                    screen_rect.get_y() + pad.get_top(),
                    screen_rect.get_width().max(1.0),
                    (font_size * 1.35).min(screen_rect.get_height().max(font_size)),
                );
                ImeCandidateAnchor::new(anchor_rect, font_size, true)
            },
            ImeCandidateAnchor::default(),
        )
    }

    /// Dispatches a decoded `GuestHostEvent` into this mounted `App` (enabling real full `euv::App` instances running inside `guest-wasm` modules to consume all host input and system events).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `&GuestHostEvent` - Host event envelope delivered across the Guest ABI v2 boundary.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the event mutated scene state, triggered redraw damage, or armed pending animations/scrolls.
    pub fn dispatch_guest_host_event(&mut self, event: &GuestHostEvent) -> bool {
        let rev_before: u64 = self.get_scene().with_read(SceneTree::get_revision, 0);
        let full_reason_before: FullRedrawReason = self.get_pending_full_redraw_reason();
        let local_wid: WindowId = self.get_window_state().get_id();
        let force_redraw: bool = match event {
            GuestHostEvent::Window(win_ev) => {
                let rebound: WindowEvent = Self::rebind_window_event_id(win_ev, local_wid);
                let is_structural: bool = matches!(
                    &rebound,
                    WindowEvent::RedrawRequested(_)
                        | WindowEvent::Resized(..)
                        | WindowEvent::SafeAreaChanged(..)
                        | WindowEvent::ThemeChanged(..)
                );
                self.dispatch_window_event(rebound);
                is_structural
            }
            GuestHostEvent::System(sys_ev) => {
                self.dispatch_window_event(WindowEvent::System(sys_ev.clone()));
                matches!(
                    sys_ev,
                    SystemEvent::ThemeChanged(_)
                        | SystemEvent::SafeAreaChanged(_)
                        | SystemEvent::LocaleChanged(_)
                )
            }
            GuestHostEvent::ClipboardData { request_id, text } => {
                SystemCapabilities::deliver_guest_clipboard_data(*request_id, text);
                self.flush_reactive_and_scene_updates();
                true
            }
            GuestHostEvent::HttpChunk { .. }
            | GuestHostEvent::HttpError { .. }
            | GuestHostEvent::ExecOutput { .. }
            | GuestHostEvent::ExecExit { .. }
            | GuestHostEvent::StorageResult { .. }
            | GuestHostEvent::FsResult { .. }
            | GuestHostEvent::AudioEvent { .. }
            | GuestHostEvent::Custom { .. } => {
                self.flush_reactive_and_scene_updates();
                false
            }
        };
        let rev_after: u64 = self.get_scene().with_read(SceneTree::get_revision, 0);
        force_redraw
            || rev_after != rev_before
            || self.get_pending_full_redraw_reason() != full_reason_before
            || self.has_pending_work()
    }

    /// Installs or clears a custom host HTTP callback forwarded into every `AppGuestHostBridge` created for hot-swapped WASM guests.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Option<ReleaseHttpHandler>` - Custom host HTTP handler, or `None` to use the platform default transport.
    pub fn set_guest_http_handler(&mut self, handler: Option<ReleaseHttpHandler>) {
        let Self {
            guest_http_handler, ..
        } = self;
        *guest_http_handler = handler;
    }

    /// Returns `true` when the guest application has active UI transitions, scroll inertia, or a visible interactive game viewport requiring continuous frame ticking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the guest needs continuous frame ticks.
    #[must_use]
    pub fn has_active_guest_animation(&self) -> bool {
        self.has_active_animations()
            || self.has_active_scroll_motion()
            || self.has_active_game_viewport()
    }

    /// Runs reactive flush, layout, active game host ticks, and retained paint compilation for `(viewport, scale_factor)` without pixel rasterization, returning the complete backend-agnostic `DisplayList` for `guest-wasm` hosts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Size` - Target logical viewport dimensions in logical pixels.
    /// - `f32` - Active host DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `&DisplayList` - Compiled retained `DisplayList` ready for Guest ABI v2 serialization.
    pub fn render_guest_display_list(&mut self, viewport: Size, scale_factor: f32) -> &DisplayList {
        self.render_guest_display_list_with_dt(viewport, scale_factor, 0.0)
    }

    /// Runs reactive flush, layout, active game host ticks with explicit `dt_secs`, and retained paint compilation for `(viewport, scale_factor)` without pixel rasterization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable application reference.
    /// - `Size` - Target logical viewport dimensions in logical pixels.
    /// - `f32` - Active host DPI scale factor.
    /// - `f32` - Host-supplied elapsed frame delta in seconds (`<= 0.0` falls back to frame clock / refresh cadence).
    ///
    /// # Returns
    ///
    /// - `&DisplayList` - Compiled retained `DisplayList` ready for Guest ABI v2 serialization.
    pub fn render_guest_display_list_with_dt(
        &mut self,
        viewport: Size,
        scale_factor: f32,
        dt_secs: f32,
    ) -> &DisplayList {
        let safe_w: f32 = if viewport.get_width().is_finite() {
            viewport.get_width().max(1.0)
        } else {
            1.0
        };
        let safe_h: f32 = if viewport.get_height().is_finite() {
            viewport.get_height().max(1.0)
        } else {
            1.0
        };
        let safe_viewport: Size = Size::new(safe_w, safe_h);
        let safe_scale: f32 = if scale_factor.is_finite() {
            scale_factor.clamp(0.25, 16.0)
        } else {
            1.0
        };
        let logical_w: u32 = safe_w.round().max(1.0) as u32;
        let logical_h: u32 = safe_h.round().max(1.0) as u32;
        let phys_w: u32 = (safe_w * safe_scale).round().max(1.0) as u32;
        let phys_h: u32 = (safe_h * safe_scale).round().max(1.0) as u32;
        let ws_before: WindowState = self.get_window_state();
        let size_changed: bool = (ws_before.get_logical_width() - safe_w).abs() > 0.5
            || (ws_before.get_logical_height() - safe_h).abs() > 0.5
            || (ws_before.get_scale_factor() - safe_scale).abs() > 0.001;
        if size_changed {
            let local_wid: WindowId = ws_before.get_id();
            self.dispatch_window_event(WindowEvent::Resized(
                local_wid, logical_w, logical_h, safe_scale,
            ));
            self.set_exact_physical_viewport(phys_w, phys_h, safe_scale);
        }
        self.flush_reactive_and_scene_updates();
        self.prune_dead_or_hidden_gesture_targets();
        let native_hz: f32 = self.get_display_refresh_rate_hz().max(MIN_REFRESH_RATE_HZ);
        let raw_dt: f32 = if dt_secs.is_finite() && dt_secs > RUNNER_MIN_FRAME_DT_SECS {
            dt_secs
        } else {
            self.get_frame_clock().get_delta_secs()
        };
        let step_dt: f32 = if raw_dt > RUNNER_MIN_FRAME_DT_SECS {
            raw_dt.clamp(RUNNER_MIN_FRAME_DT_SECS, 0.05)
        } else {
            1.0 / native_hz
        };
        let dt_ns: u64 = ((step_dt.max(0.0) as f64) * 1_000_000_000.0).round() as u64;
        self.set_monotonic_clock_ns(self.get_monotonic_clock_ns().saturating_add(dt_ns.max(1)));
        let (has_focused_input, active_host_indices): (bool, Vec<usize>) = {
            let Self {
                scene, game_hosts, ..
            } = self;
            scene.with_read(
                |tree: &SceneTree| {
                    let focused_input: bool = tree
                        .get_focus()
                        .focused_node()
                        .and_then(|fid: NodeId| tree.get_node(fid))
                        .is_some_and(|node: &SceneNode| {
                            matches!(node.get_kind(), NodeKind::Input(_))
                        });
                    let mut indices: Vec<usize> = Vec::new();
                    let mut scratch_bounds: Vec<Rect> = Vec::new();
                    for (host_idx, host) in game_hosts.iter().enumerate() {
                        if host.collect_active_viewport_bounds(tree, &mut scratch_bounds) {
                            indices.push(host_idx);
                        }
                    }
                    (focused_input, indices)
                },
                (false, Vec::new()),
            )
        };
        if has_focused_input {
            let next_blink: f32 = (self.get_caret_blink_secs() + step_dt) % 1.06;
            self.set_caret_blink_secs(next_blink);
            let next_caret_vis: bool = next_blink < 0.53;
            let Self { scene, .. } = self;
            scene.with_write(
                |tree: &mut SceneTree| {
                    if let Some(fid) = tree.get_focus().focused_node()
                        && tree.get_caret_visible() != next_caret_vis
                    {
                        tree.set_caret_visible(next_caret_vis);
                        tree.mark_dirty_paint_only(fid, DIRTY_PAINT);
                    }
                },
                (),
            );
        } else if self.get_caret_blink_secs() > 0.0 {
            self.set_caret_blink_secs(0.0);
        }
        for host_idx in active_host_indices.into_iter() {
            if let Some(host) = self.get_game_hosts().get(host_idx) {
                let _: u32 = host.step(step_dt);
            }
        }
        self.get_context()
            .advance_clock_ms((step_dt.max(0.0) * 1000.0).round() as u64);
        let _: usize = self.get_context().drain_due_timeouts();
        if self.get_context().exit_requested() && self.get_running() {
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::Close(wid));
            self.set_running(false);
        }
        if take_toggle_window_maximize_request() && self.get_running() {
            let wid: WindowId = self.get_window_state().get_id();
            self.queue_window_command(WindowCommand::ToggleMaximize(wid));
        }
        let anim_ticked: bool = {
            let Self { scene, .. } = self;
            scene.with_write(
                |tree: &mut SceneTree| {
                    if tree.has_active_transitions() {
                        tree.tick_transitions(step_dt)
                    } else {
                        false
                    }
                },
                false,
            )
        };
        if anim_ticked {
            self.prune_dead_or_hidden_gesture_targets();
        } else if take_cancel_scroll_inertia_request() {
            self.set_scroll_velocity(Point::default());
            self.set_touch_scroll_target(None);
        }
        self.tick_gesture_timers(step_dt);
        self.sample_touch_drag_velocity(step_dt);
        self.tick_smooth_scroll(step_dt);
        self.tick_scroll_inertia(step_dt);
        self.flush_reactive_and_scene_updates();
        let _: bool = take_frame_needed();
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        let use_native_text_metrics: bool = true;
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        let use_native_text_metrics: bool = self.uses_native_text_metrics();
        let clear_color: Color = self.get_config().get_clear_color();
        let is_first_frame: bool = self.get_last_rendered_revision() == 0;
        let scene_rev: u64 = {
            let Self {
                scene,
                layout_engine,
                renderer,
                ..
            } = self;
            scene.with_write(
                |tree: &mut SceneTree| {
                    let layout_stats: LayoutStats =
                        with_native_text_metrics(use_native_text_metrics, safe_scale, || {
                            layout_engine.compute(tree, safe_viewport)
                        });
                    if layout_stats.get_nodes_computed() > 0 || size_changed {
                        let _: bool = clamp_tree_scroll_offsets(tree);
                    }
                    let _: bool = tree.flush_scroll_into_view_requests();
                    let geom_changed: bool = layout_stats.get_nodes_computed() > 0 || size_changed;
                    let changed: bool = geom_changed || is_first_frame;
                    let _: &DisplayList = renderer.build_display_list_only(
                        tree,
                        safe_viewport,
                        safe_scale,
                        clear_color,
                        changed,
                    );
                    let _: (DamageRegion, bool) =
                        tree.collect_surgical_paint_damage(safe_scale, false);
                    let _: bool = tree.take_full_damage_overflow();
                    tree.get_revision()
                },
                0,
            )
        };
        self.set_last_rendered_revision(scene_rev);
        self.set_last_rendered_viewport(safe_viewport);
        self.set_last_rendered_scale(safe_scale);
        self.set_last_native_text_metrics(use_native_text_metrics);
        self.set_pending_damage(DamageRegion::default());
        self.set_pending_full_redraw_reason(FullRedrawReason::None);
        self.sync_hovered_mouse_cursor();
        self.sync_immersive_fullscreen();
        self.sync_ime_focus();
        let _: Result<(), PlatformError> = self.flush_window_commands();
        self.get_renderer().get_display_list()
    }

    /// Rebinds a host `WindowCommand` emitted by a guest bridge to this `App`'s active `WindowId`.
    ///
    /// # Arguments
    ///
    /// - `WindowCommand` - Command produced by `AppGuestHostBridge`.
    /// - `WindowId` - Host application primary window ID.
    ///
    /// # Returns
    ///
    /// - `WindowCommand` - Command targeting `host_wid`.
    #[must_use]
    pub(crate) fn rebind_window_command_id(
        command: WindowCommand,
        host_wid: WindowId,
    ) -> WindowCommand {
        match command {
            WindowCommand::SetTitle(_, title) => WindowCommand::SetTitle(host_wid, title),
            WindowCommand::SetSize(_, width, height) => {
                WindowCommand::SetSize(host_wid, width, height)
            }
            WindowCommand::SetPosition(_, x, y) => WindowCommand::SetPosition(host_wid, x, y),
            WindowCommand::SetResizable(_, resizable) => {
                WindowCommand::SetResizable(host_wid, resizable)
            }
            WindowCommand::SetDecorations(_, decorations) => {
                WindowCommand::SetDecorations(host_wid, decorations)
            }
            WindowCommand::SetAlwaysOnTop(_, on_top) => {
                WindowCommand::SetAlwaysOnTop(host_wid, on_top)
            }
            WindowCommand::SetFullscreen(_, mode) => WindowCommand::SetFullscreen(host_wid, mode),
            WindowCommand::ToggleMaximize(_) => WindowCommand::ToggleMaximize(host_wid),
            WindowCommand::SetVisible(_, visible) => WindowCommand::SetVisible(host_wid, visible),
            WindowCommand::SetCursor(_, cursor) => WindowCommand::SetCursor(host_wid, cursor),
            WindowCommand::SetPointerLock(_, locked) => {
                WindowCommand::SetPointerLock(host_wid, locked)
            }
            WindowCommand::SetIme(_, enabled, rect) => {
                WindowCommand::SetIme(host_wid, enabled, rect)
            }
            WindowCommand::SetStatusBarStyle(_, style) => {
                WindowCommand::SetStatusBarStyle(host_wid, style)
            }
            WindowCommand::RequestRedraw(_) => WindowCommand::RequestRedraw(host_wid),
            WindowCommand::SetRenderMode(_, mode) => WindowCommand::SetRenderMode(host_wid, mode),
            WindowCommand::Close(_) => WindowCommand::Close(host_wid),
        }
    }
}

/// Default constructor creating an `AppGuestHostBridge` backed by live OS clocks and host capabilities.
impl Default for AppGuestHostBridge {
    /// Creates a default `AppGuestHostBridge`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized host bridge.
    fn default() -> Self {
        Self::new()
    }
}

/// Constructors, clock helpers, and persistent host service accessors for `AppGuestHostBridge`.
impl AppGuestHostBridge {
    /// Creates a native `AppGuestHostBridge` backed by live OS clocks, host `NativeSystemFont` metrics, clipboard, persistent KV storage, HTTP transport, and image table.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized host bridge.
    pub fn new() -> Self {
        let native_font_ready: bool = !NativeSystemFont::system().get_deterministic_only();
        Self::with_host_services(PlatformStorageHandle::in_memory(), native_font_ready, 1.0)
    }

    /// Creates an `AppGuestHostBridge` bound to explicit host persistent storage, native text metrics mode, and DPI scale factor.
    ///
    /// # Arguments
    ///
    /// - `PlatformStorageHandle` - Persistent key-value storage handle exposed to guest `"euv_host::storage_op"` calls.
    /// - `bool` - Whether `"euv_host::measure_text"` delegates to real host `NativeSystemFont` metrics.
    /// - `f32` - Active host display scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized host bridge wired to real host services.
    #[must_use]
    pub fn with_host_services(
        storage: PlatformStorageHandle,
        use_native_text_metrics: bool,
        scale_factor: f32,
    ) -> Self {
        let safe_scale: f32 = if scale_factor.is_finite() {
            scale_factor.clamp(0.25, 16.0)
        } else {
            1.0
        };
        Self {
            next_image_id: 1,
            images: HashMap::new(),
            prng_state: APP_GUEST_BRIDGE_PRNG_SEED ^ Self::current_unix_ms(),
            started_at: MonotonicInstant::now(),
            use_native_text_metrics,
            scale_factor: safe_scale,
            storage,
            next_async_op_id: 1,
            active_http_requests: Arc::new(RwLock::new(HashMap::new())),
            guest_ime_context: Arc::new(RwLock::new(None)),
            guest_ime_rect: Arc::new(RwLock::new(None)),
            pending_ime_context: Arc::new(RwLock::new(None)),
            pending_host_events: Arc::new(RwLock::new(Vec::new())),
            pending_window_commands: Arc::new(RwLock::new(Vec::new())),
            pending_updater_commands: Arc::new(RwLock::new(Vec::new())),
            http_handler: None,
        }
    }

    /// Attaches an optional custom host HTTP transport callback invoked by `http_start`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base bridge instance.
    /// - `Option<ReleaseHttpHandler>` - Custom host HTTP handler, or `None` to use the platform default transport.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bridge instance.
    #[must_use]
    pub fn with_http_handler(mut self, handler: Option<ReleaseHttpHandler>) -> Self {
        let Self { http_handler, .. } = &mut self;
        *http_handler = handler;
        self
    }

    /// Returns a cloned handle to the persistent key-value storage backing this bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Shared host storage handle.
    #[must_use]
    pub fn storage_handle(&self) -> PlatformStorageHandle {
        let Self { storage, .. } = self;
        storage.clone()
    }

    /// Drains all completed asynchronous host events (`StorageResult`, `HttpChunk`, `HttpError`) queued by `storage_op` and `http_start`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestHostEvent>` - FIFO list of completed host events ready for guest delivery.
    pub fn drain_pending_events(&mut self) -> Vec<GuestHostEvent> {
        let Self {
            pending_host_events,
            ..
        } = self;
        SafeSync::rwlock_write(pending_host_events)
            .map(|mut guard: RwLockWriteGuard<'_, Vec<GuestHostEvent>>| take(&mut *guard))
            .unwrap_or_default()
    }

    /// Allocates the next non-zero monotonic async operation handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique non-zero async operation handle ID.
    fn alloc_async_op_id(&mut self) -> u64 {
        let Self {
            next_async_op_id, ..
        } = self;
        let id: u64 = (*next_async_op_id).max(1);
        *next_async_op_id = id.saturating_add(1).max(1);
        id
    }

    /// Enqueues a completed `GuestHostEvent` into `pending_host_events` and triggers a host frame wakeup.
    ///
    /// # Arguments
    ///
    /// - `&Arc<RwLock<Vec<GuestHostEvent>>>` - Shared event queue.
    /// - `GuestHostEvent` - Completed event to enqueue.
    fn push_host_event(queue: &Arc<RwLock<Vec<GuestHostEvent>>>, event: GuestHostEvent) {
        if let Some(mut guard) = SafeSync::rwlock_write(queue) {
            guard.push(event);
        }
        notify_frame_needed();
    }

    /// Extracts and validates an `http://` or `https://` target URL from raw UTF-8, JSON `{"url":"..."}`, or length-prefixed guest request bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw encoded request payload from `euv_host::http_start`.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Validated HTTP/HTTPS URL string when present.
    #[must_use]
    fn parse_guest_http_url(req_bytes: &[u8]) -> Option<String> {
        if req_bytes.is_empty() {
            return None;
        }
        if let Ok(text) = from_utf8(req_bytes) {
            let trimmed: &str = text.trim();
            if trimmed.starts_with(APP_GUEST_HTTP_PREFIX_HTTPS)
                || trimmed.starts_with(APP_GUEST_HTTP_PREFIX_HTTP)
            {
                return Some(trimmed.to_string());
            }
            if let Some(key_pos) = trimmed.find(APP_GUEST_HTTP_JSON_URL_KEY) {
                let after_key: &str = &trimmed[key_pos + APP_GUEST_HTTP_JSON_URL_KEY.len()..];
                if let Some(colon_pos) = after_key.find(':') {
                    let after_colon: &str = after_key[colon_pos + 1..].trim_start();
                    if let Some(rest) = after_colon.strip_prefix('"')
                        && let Some(end_quote) = rest.find('"')
                    {
                        let candidate: &str = &rest[..end_quote];
                        if candidate.starts_with(APP_GUEST_HTTP_PREFIX_HTTPS)
                            || candidate.starts_with(APP_GUEST_HTTP_PREFIX_HTTP)
                        {
                            return Some(candidate.to_string());
                        }
                    }
                }
            }
        }
        if req_bytes.len() >= 4 {
            let url_len: usize =
                u32::from_le_bytes([req_bytes[0], req_bytes[1], req_bytes[2], req_bytes[3]])
                    as usize;
            if url_len > 0
                && req_bytes.len() >= 4 + url_len
                && let Ok(url_str) = from_utf8(&req_bytes[4..4 + url_len])
                && (url_str.starts_with(APP_GUEST_HTTP_PREFIX_HTTPS)
                    || url_str.starts_with(APP_GUEST_HTTP_PREFIX_HTTP))
            {
                return Some(url_str.to_string());
            }
        }
        None
    }

    /// Encodes a `CursorIcon` into its canonical Guest ABI v2 numeric cursor code.
    ///
    /// # Arguments
    ///
    /// - `CursorIcon` - Logical cursor icon variant.
    ///
    /// # Returns
    ///
    /// - `u32` - Canonical numeric cursor code.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn cursor_icon_to_code(cursor: CursorIcon) -> u32 {
        match cursor {
            CursorIcon::Default => 0,
            CursorIcon::Pointer => 1,
            CursorIcon::Text => 2,
            CursorIcon::Crosshair => 3,
            CursorIcon::Move => 4,
            CursorIcon::NotAllowed => 5,
            CursorIcon::EwResize => 6,
            CursorIcon::NsResize => 7,
            CursorIcon::ColResize => 8,
            CursorIcon::RowResize => 9,
            CursorIcon::EResize => 10,
            CursorIcon::WResize => 11,
            CursorIcon::Grab => 12,
            CursorIcon::Grabbing => 13,
        }
    }

    /// Decodes a canonical Guest ABI v2 numeric cursor code into `CursorIcon`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Numeric cursor discriminant from `euv_host::set_cursor`.
    ///
    /// # Returns
    ///
    /// - `CursorIcon` - Decoded cursor icon (`CursorIcon::Default` for unknown codes).
    #[must_use]
    pub(crate) fn cursor_code_to_icon(code: u32) -> CursorIcon {
        match code {
            1 => CursorIcon::Pointer,
            2 => CursorIcon::Text,
            3 => CursorIcon::Crosshair,
            4 => CursorIcon::Move,
            5 => CursorIcon::NotAllowed,
            6 => CursorIcon::EwResize,
            7 => CursorIcon::NsResize,
            8 => CursorIcon::ColResize,
            9 => CursorIcon::RowResize,
            10 => CursorIcon::EResize,
            11 => CursorIcon::WResize,
            12 => CursorIcon::Grab,
            13 => CursorIcon::Grabbing,
            _ => CursorIcon::Default,
        }
    }

    /// Maps a `HapticStyle` into its canonical Guest ABI v2 numeric code.
    ///
    /// # Arguments
    ///
    /// - `HapticStyle` - Tactile feedback waveform.
    ///
    /// # Returns
    ///
    /// - `u32` - Canonical Guest ABI v2 numeric haptic code.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn haptic_style_to_code(style: HapticStyle) -> u32 {
        match style {
            HapticStyle::Light => 0,
            HapticStyle::Medium => 1,
            HapticStyle::Heavy => 2,
            HapticStyle::Selection => 3,
            HapticStyle::Success => 4,
            HapticStyle::Warning => 5,
            HapticStyle::Error => 6,
        }
    }

    /// Encodes a guest `dispatch_native_action(kind, arg1, arg2)` invocation into compact ABI v2 window-command bytes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Action category string.
    /// - `&str` - Primary argument string.
    /// - `&str` - Secondary argument string.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Wire payload accepted by `AppGuestHostBridge::push_window_command`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn encode_native_action_command(kind: &str, arg1: &str, arg2: &str) -> Vec<u8> {
        let kb: &[u8] = kind.as_bytes();
        let a1: &[u8] = arg1.as_bytes();
        let a2: &[u8] = arg2.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(13 + kb.len() + a1.len() + a2.len());
        out.push(APP_GUEST_WIN_CMD_NATIVE_ACTION);
        out.extend_from_slice(&(kb.len() as u32).to_le_bytes());
        out.extend_from_slice(kb);
        out.extend_from_slice(&(a1.len() as u32).to_le_bytes());
        out.extend_from_slice(a1);
        out.extend_from_slice(&(a2.len() as u32).to_le_bytes());
        out.extend_from_slice(a2);
        out
    }

    /// Reads one little-endian length-prefixed UTF-8 string from a guest window-command buffer.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte buffer.
    /// - `&mut usize` - Mutable cursor offset advanced past the decoded string.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Decoded UTF-8 string when bounds and encoding are valid.
    #[must_use]
    fn decode_guest_len_prefixed_str(buf: &[u8], offset: &mut usize) -> Option<String> {
        let end_len: usize = (*offset).checked_add(4)?;
        let len_bytes: &[u8] = buf.get(*offset..end_len)?;
        let len: usize =
            u32::from_le_bytes([len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3]]) as usize;
        let end_str: usize = end_len.checked_add(len)?;
        let raw: &[u8] = buf.get(end_len..end_str)?;
        *offset = end_str;
        from_utf8(raw).ok().map(str::to_string)
    }

    /// Decodes a guest `APP_GUEST_WIN_CMD_NATIVE_ACTION` payload into `(kind, arg1, arg2)`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw window-command payload bytes.
    ///
    /// # Returns
    ///
    /// - `Option<(String, String, String)>` - Decoded `(kind, arg1, arg2)` triple when valid.
    #[must_use]
    pub(crate) fn decode_native_action_command(payload: &[u8]) -> Option<(String, String, String)> {
        if *payload.first()? != APP_GUEST_WIN_CMD_NATIVE_ACTION {
            return None;
        }
        let mut offset: usize = 1;
        let kind: String = Self::decode_guest_len_prefixed_str(payload, &mut offset)?;
        let arg1: String = Self::decode_guest_len_prefixed_str(payload, &mut offset)?;
        let arg2: String = Self::decode_guest_len_prefixed_str(payload, &mut offset)?;
        if kind.is_empty() {
            return None;
        }
        Some((kind, arg1, arg2))
    }

    /// Encodes a guest UTF-16 IME context update into ABI v2 window-command bytes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Plain unmasked UTF-8 input buffer.
    /// - `usize` - UTF-16 selection start offset.
    /// - `usize` - UTF-16 selection length.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Wire payload accepted by `AppGuestHostBridge::push_window_command`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn encode_ime_context_command(
        text: &str,
        sel_utf16_start: usize,
        sel_utf16_len: usize,
    ) -> Vec<u8> {
        let tb: &[u8] = text.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(13 + tb.len());
        out.push(APP_GUEST_WIN_CMD_IME_CONTEXT);
        out.extend_from_slice(&(sel_utf16_start as u32).to_le_bytes());
        out.extend_from_slice(&(sel_utf16_len as u32).to_le_bytes());
        out.extend_from_slice(&(tb.len() as u32).to_le_bytes());
        out.extend_from_slice(tb);
        out
    }

    /// Decodes a guest `APP_GUEST_WIN_CMD_IME_CONTEXT` payload into `(text, sel_utf16_start, sel_utf16_len)`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw window-command payload bytes.
    ///
    /// # Returns
    ///
    /// - `Option<(String, usize, usize)>` - Decoded text and UTF-16 selection bounds when valid.
    #[must_use]
    pub(crate) fn decode_ime_context_command(payload: &[u8]) -> Option<(String, usize, usize)> {
        if *payload.first()? != APP_GUEST_WIN_CMD_IME_CONTEXT || payload.len() < 13 {
            return None;
        }
        let sel_start: usize =
            u32::from_le_bytes([payload[1], payload[2], payload[3], payload[4]]) as usize;
        let sel_len: usize =
            u32::from_le_bytes([payload[5], payload[6], payload[7], payload[8]]) as usize;
        let text_len: usize =
            u32::from_le_bytes([payload[9], payload[10], payload[11], payload[12]]) as usize;
        let end: usize = 13usize.checked_add(text_len)?;
        let raw: &[u8] = payload.get(13..end)?;
        let text: String = from_utf8(raw).ok()?.to_string();
        Some((text, sel_start, sel_len))
    }

    /// Maps a Guest ABI v2 numeric haptic code into `HapticStyle`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Numeric haptic code from `euv_host::haptic`.
    ///
    /// # Returns
    ///
    /// - `HapticStyle` - Decoded tactile feedback waveform.
    #[must_use]
    fn haptic_code_to_style(code: u32) -> HapticStyle {
        match code {
            1 => HapticStyle::Medium,
            2 => HapticStyle::Heavy,
            3 => HapticStyle::Selection,
            4 => HapticStyle::Success,
            5 => HapticStyle::Warning,
            6 => HapticStyle::Error,
            _ => HapticStyle::Light,
        }
    }

    /// Encodes a supported `WindowCommand` into compact binary wire bytes for `euv_host::push_window_command`.
    ///
    /// # Arguments
    ///
    /// - `&WindowCommand` - Window command emitted inside `guest-wasm`.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<u8>>` - Encoded wire bytes when the command is transferable across the guest boundary.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn encode_window_command(cmd: &WindowCommand) -> Option<Vec<u8>> {
        match cmd {
            WindowCommand::SetTitle(_, title) => {
                let bytes: &[u8] = title.as_bytes();
                let mut out: Vec<u8> = Vec::with_capacity(5 + bytes.len());
                out.push(APP_GUEST_WIN_CMD_SET_TITLE);
                out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                out.extend_from_slice(bytes);
                Some(out)
            }
            WindowCommand::SetSize(_, width, height) => {
                let mut out: Vec<u8> = Vec::with_capacity(9);
                out.push(APP_GUEST_WIN_CMD_SET_SIZE);
                out.extend_from_slice(&width.to_le_bytes());
                out.extend_from_slice(&height.to_le_bytes());
                Some(out)
            }
            WindowCommand::SetFullscreen(_, mode) => {
                let code: u8 = match mode {
                    FullscreenMode::Windowed => 0,
                    FullscreenMode::Borderless => 1,
                    FullscreenMode::Exclusive => 2,
                };
                Some(vec![APP_GUEST_WIN_CMD_SET_FULLSCREEN, code])
            }
            WindowCommand::ToggleMaximize(_) => Some(vec![APP_GUEST_WIN_CMD_TOGGLE_MAXIMIZE]),
            WindowCommand::Close(_) => Some(vec![APP_GUEST_WIN_CMD_CLOSE]),
            WindowCommand::RequestRedraw(_) => Some(vec![APP_GUEST_WIN_CMD_REQUEST_REDRAW]),
            WindowCommand::SetPointerLock(_, locked) => {
                Some(vec![APP_GUEST_WIN_CMD_SET_POINTER_LOCK, u8::from(*locked)])
            }
            _ => None,
        }
    }

    /// Decodes a compact binary wire payload from `euv_host::push_window_command` into a host `WindowCommand`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded window command payload bytes.
    ///
    /// # Returns
    ///
    /// - `Option<WindowCommand>` - Decoded window command targeting placeholder `WindowId::new(1)`.
    #[must_use]
    fn decode_window_command(payload: &[u8]) -> Option<WindowCommand> {
        let tag: u8 = *payload.first()?;
        let placeholder_wid: WindowId = WindowId::new(1);
        match tag {
            APP_GUEST_WIN_CMD_SET_TITLE => {
                if payload.len() < 5 {
                    return None;
                }
                let len: usize =
                    u32::from_le_bytes([payload[1], payload[2], payload[3], payload[4]]) as usize;
                let end: usize = 5usize.checked_add(len)?;
                if payload.len() < end {
                    return None;
                }
                let title: String = from_utf8(&payload[5..end]).ok()?.to_string();
                Some(WindowCommand::SetTitle(placeholder_wid, title))
            }
            APP_GUEST_WIN_CMD_SET_SIZE => {
                if payload.len() < 9 {
                    return None;
                }
                let width: u32 =
                    u32::from_le_bytes([payload[1], payload[2], payload[3], payload[4]]);
                let height: u32 =
                    u32::from_le_bytes([payload[5], payload[6], payload[7], payload[8]]);
                Some(WindowCommand::SetSize(
                    placeholder_wid,
                    width.max(1),
                    height.max(1),
                ))
            }
            APP_GUEST_WIN_CMD_SET_FULLSCREEN => {
                let code: u8 = *payload.get(1)?;
                let mode: FullscreenMode = match code {
                    1 => FullscreenMode::Borderless,
                    2 => FullscreenMode::Exclusive,
                    _ => FullscreenMode::Windowed,
                };
                Some(WindowCommand::SetFullscreen(placeholder_wid, mode))
            }
            APP_GUEST_WIN_CMD_TOGGLE_MAXIMIZE => {
                Some(WindowCommand::ToggleMaximize(placeholder_wid))
            }
            APP_GUEST_WIN_CMD_CLOSE => Some(WindowCommand::Close(placeholder_wid)),
            APP_GUEST_WIN_CMD_REQUEST_REDRAW => Some(WindowCommand::RequestRedraw(placeholder_wid)),
            APP_GUEST_WIN_CMD_SET_POINTER_LOCK => {
                let locked: bool = *payload.get(1)? != 0;
                Some(WindowCommand::SetPointerLock(placeholder_wid, locked))
            }
            _ => None,
        }
    }

    /// Enqueues a host `WindowCommand` into `pending_window_commands` for application on the host frame loop.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `WindowCommand` - Command emitted by a guest host import.
    fn push_window_cmd(&self, cmd: WindowCommand) {
        let Self {
            pending_window_commands,
            ..
        } = self;
        if let Some(mut guard) = SafeSync::rwlock_write(pending_window_commands) {
            guard.push(cmd);
        }
        notify_frame_needed();
    }

    /// Decodes a binary or NUL-delimited text guest storage operation into `(opcode, key, value)`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw encoded operation payload from `euv_host::storage_op`.
    ///
    /// # Returns
    ///
    /// - `Option<(u8, String, String)>` - Decoded `(opcode, key, value)` tuple when well-formed.
    #[must_use]
    fn decode_guest_storage_op(op_bytes: &[u8]) -> Option<(u8, String, String)> {
        if op_bytes.is_empty() {
            return None;
        }
        let tag: u8 = op_bytes[0];
        if matches!(
            tag,
            APP_GUEST_STORAGE_OP_GET
                | APP_GUEST_STORAGE_OP_SET
                | APP_GUEST_STORAGE_OP_REMOVE
                | APP_GUEST_STORAGE_OP_CLEAR
        ) {
            if tag == APP_GUEST_STORAGE_OP_CLEAR {
                if op_bytes.len() == 1 {
                    return Some((tag, String::new(), String::new()));
                }
                if op_bytes.len() >= 5 {
                    let prefix_len: usize =
                        u32::from_le_bytes([op_bytes[1], op_bytes[2], op_bytes[3], op_bytes[4]])
                            as usize;
                    let prefix_end: usize = 5usize.checked_add(prefix_len)?;
                    if op_bytes.len() >= prefix_end {
                        let prefix: String = from_utf8(&op_bytes[5..prefix_end]).ok()?.to_string();
                        return Some((tag, prefix, String::new()));
                    }
                }
                return None;
            }
            if op_bytes.len() < 5 {
                return None;
            }
            let key_len: usize =
                u32::from_le_bytes([op_bytes[1], op_bytes[2], op_bytes[3], op_bytes[4]]) as usize;
            let key_end: usize = 5usize.checked_add(key_len)?;
            if op_bytes.len() < key_end {
                return None;
            }
            let key: String = from_utf8(&op_bytes[5..key_end]).ok()?.to_string();
            if tag == APP_GUEST_STORAGE_OP_SET {
                if op_bytes.len() < key_end + 4 {
                    return None;
                }
                let val_len: usize = u32::from_le_bytes([
                    op_bytes[key_end],
                    op_bytes[key_end + 1],
                    op_bytes[key_end + 2],
                    op_bytes[key_end + 3],
                ]) as usize;
                let val_start: usize = key_end + 4;
                let val_end: usize = val_start.checked_add(val_len)?;
                if op_bytes.len() < val_end {
                    return None;
                }
                let val: String = from_utf8(&op_bytes[val_start..val_end]).ok()?.to_string();
                return Some((tag, key, val));
            }
            return Some((tag, key, String::new()));
        }
        let text: &str = from_utf8(op_bytes).ok()?;
        if text == APP_GUEST_STORAGE_CMD_CLEAR {
            return Some((APP_GUEST_STORAGE_OP_CLEAR, String::new(), String::new()));
        }
        let (cmd, rest): (&str, &str) = text.split_once('\0')?;
        if cmd == APP_GUEST_STORAGE_CMD_GET {
            return Some((APP_GUEST_STORAGE_OP_GET, rest.to_string(), String::new()));
        }
        if cmd == APP_GUEST_STORAGE_CMD_DEL {
            return Some((APP_GUEST_STORAGE_OP_REMOVE, rest.to_string(), String::new()));
        }
        if cmd == APP_GUEST_STORAGE_CMD_SET {
            let (key, val): (&str, &str) = match rest.split_once('\0') {
                Some(pair) => pair,
                None => (rest, &rest[rest.len()..]),
            };
            return Some((APP_GUEST_STORAGE_OP_SET, key.to_string(), val.to_string()));
        }
        None
    }

    /// Returns current wall-clock Unix epoch milliseconds across native, Web, and `guest-wasm`.
    ///
    /// # Returns
    ///
    /// - `u64` - Unix epoch milliseconds.
    pub(crate) fn current_unix_ms() -> u64 {
        MonotonicInstant::unix_time_ms()
    }
}

/// `GuestHostBridge` implementation wiring `"euv_host"` imports to native `App` platform services.
impl GuestHostBridge for AppGuestHostBridge {
    /// Returns current Unix wall-clock milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Unix epoch milliseconds.
    fn now_unix_ms(&mut self) -> u64 {
        Self::current_unix_ms()
    }

    /// Returns monotonic elapsed nanoseconds since bridge creation across all targets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic nanoseconds.
    fn now_monotonic_ns(&mut self) -> u64 {
        let Self { started_at, .. } = self;
        started_at.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64
    }

    /// Forwards structured guest log messages to the host native action bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Numeric severity level.
    /// - `&str` - UTF-8 log message text.
    fn log(&mut self, level: u32, message: &str) {
        let level_label: &str = match level {
            0 => "trace",
            1 => "debug",
            2 => "info",
            3 => "warn",
            _ => "error",
        };
        let _: bool = SystemCapabilities::dispatch_native_action(
            APP_GUEST_LOG_NATIVE_ACTION,
            level_label,
            message,
        );
    }

    /// Queues a host `WindowCommand::SetCursor` matching `cursor_code`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Canonical Guest ABI v2 cursor discriminant.
    fn set_cursor(&mut self, cursor_code: u32) {
        let icon: CursorIcon = Self::cursor_code_to_icon(cursor_code);
        self.push_window_cmd(WindowCommand::SetCursor(WindowId::new(1), icon));
    }

    /// Queues a host `WindowCommand::SetIme` matching the active guest text-input bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `Rect` - Active logical IME composition rectangle (empty rect hides IME).
    fn set_ime_rect(&mut self, rect: Rect) {
        let enabled: bool = rect.get_width() > 0.0 || rect.get_height() > 0.0;
        {
            let Self {
                guest_ime_context,
                guest_ime_rect,
                pending_ime_context,
                ..
            } = self;
            if enabled {
                if let Some(mut guard) = SafeSync::rwlock_write(guest_ime_rect) {
                    *guard = Some(rect);
                }
            } else {
                if let Some(mut guard) = SafeSync::rwlock_write(guest_ime_rect) {
                    *guard = None;
                }
                if let Some(mut guard) = SafeSync::rwlock_write(guest_ime_context) {
                    *guard = None;
                }
                if let Some(mut guard) = SafeSync::rwlock_write(pending_ime_context) {
                    *guard = Some(None);
                }
            }
        }
        self.push_window_cmd(WindowCommand::SetIme(WindowId::new(1), enabled, rect));
    }

    /// Decodes and queues a serialized guest `WindowCommand` for host execution.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded window command payload bytes.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on acceptance, `1` on malformed command payload.
    fn push_window_command(&mut self, payload: &[u8]) -> u32 {
        if let Some(updater_cmd) = GuestUpdaterCommand::decode_window_command(payload) {
            let Self {
                pending_updater_commands,
                ..
            } = self;
            if let Some(mut guard) = SafeSync::rwlock_write(pending_updater_commands) {
                guard.push(updater_cmd);
            }
            notify_frame_needed();
            return 0;
        }
        if let Some((kind, arg1, arg2)) = Self::decode_native_action_command(payload) {
            if kind == NATIVE_ACTION_IME && arg1 == IME_ACTION_HIDE {
                let Self {
                    guest_ime_context,
                    guest_ime_rect,
                    pending_ime_context,
                    ..
                } = self;
                if let Some(mut guard) = SafeSync::rwlock_write(guest_ime_rect) {
                    *guard = None;
                }
                if let Some(mut guard) = SafeSync::rwlock_write(guest_ime_context) {
                    *guard = None;
                }
                if let Some(mut guard) = SafeSync::rwlock_write(pending_ime_context) {
                    *guard = Some(None);
                }
            }
            let _: bool = dispatch_native_action(&kind, &arg1, &arg2);
            return 0;
        }
        if let Some((text, sel_start, sel_len)) = Self::decode_ime_context_command(payload) {
            let Self {
                guest_ime_context,
                pending_ime_context,
                ..
            } = self;
            if let Some(mut guard) = SafeSync::rwlock_write(guest_ime_context) {
                *guard = Some((text.clone(), sel_start, sel_len));
            }
            if let Some(mut guard) = SafeSync::rwlock_write(pending_ime_context) {
                *guard = Some(Some((text, sel_start, sel_len)));
            }
            notify_frame_needed();
            return 0;
        }
        let Some(cmd) = Self::decode_window_command(payload) else {
            return 1;
        };
        self.push_window_cmd(cmd);
        0
    }

    /// Fills `dest` with host-supplied random bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&mut [u8]` - Destination byte slice.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success.
    fn random_fill(&mut self, dest: &mut [u8]) -> u32 {
        let Self { prng_state, .. } = self;
        for byte in dest.iter_mut() {
            *prng_state = prng_state
                .wrapping_mul(6_364_136_223_846_793_005u64)
                .wrapping_add(1_442_695_040_888_963_407u64);
            *byte = (*prng_state >> 56) as u8;
        }
        0
    }

    /// Measures UTF-8 text using the host `NativeSystemFont` metrics and full line-wrapping measurer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&str` - UTF-8 text string to measure.
    /// - `&TextStyle` - Typography style descriptor.
    /// - `f32` - Maximum line wrap width constraint.
    ///
    /// # Returns
    ///
    /// - `Size` - Measured logical `(width, height)`.
    fn measure_text(&mut self, text: &str, style: &TextStyle, max_width: f32) -> Size {
        let Self {
            use_native_text_metrics,
            scale_factor,
            ..
        } = self;
        let wrap_w: Option<f32> = if max_width.is_finite() && max_width > 0.0 {
            Some(max_width)
        } else {
            None
        };
        with_native_text_metrics(*use_native_text_metrics, *scale_factor, || {
            DeterministicTextMeasurer.measure_size(text, *style, wrap_w)
        })
    }

    /// Starts an asynchronous host HTTP request forwarded through `ReleaseUpdateController`'s registered handler or native host HTTP transport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded HTTP request descriptor bytes (raw UTF-8 URL, JSON `{"url":"..."}`, or length-prefixed URL).
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero request handle on acceptance, `0` on invalid URL.
    fn http_start(&mut self, req_bytes: &[u8]) -> u64 {
        let Some(url) = Self::parse_guest_http_url(req_bytes) else {
            let err_id: u64 = self.alloc_async_op_id();
            let queue: Arc<RwLock<Vec<GuestHostEvent>>> = {
                let Self {
                    pending_host_events,
                    ..
                } = self;
                Arc::clone(pending_host_events)
            };
            Self::push_host_event(
                &queue,
                GuestHostEvent::HttpError {
                    request_id: err_id,
                    message: APP_GUEST_HTTP_ERR_INVALID_URL.to_string(),
                },
            );
            return 0;
        };
        let req_id: u64 = self.alloc_async_op_id();
        let cancel_flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let (active_map, queue, custom_handler): GuestHttpStartContext = {
            let Self {
                active_http_requests,
                pending_host_events,
                http_handler,
                ..
            } = self;
            if let Some(mut guard) = SafeSync::rwlock_write(active_http_requests) {
                let _: Option<Arc<AtomicBool>> = guard.insert(req_id, Arc::clone(&cancel_flag));
            }
            (
                Arc::clone(active_http_requests),
                Arc::clone(pending_host_events),
                http_handler.clone(),
            )
        };
        let resolved_handler: Option<ReleaseHttpHandler> = custom_handler.or_else(|| {
            safe_rwlock_read(&EXTERNAL_RELEASE_HTTP_HANDLER)
                .and_then(|guard: RwLockReadGuard<'_, Option<ReleaseHttpHandler>>| guard.clone())
        });
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(handler) = resolved_handler {
            let cancel_worker: Arc<AtomicBool> = Arc::clone(&cancel_flag);
            let queue_worker: Arc<RwLock<Vec<GuestHostEvent>>> = Arc::clone(&queue);
            let active_worker: Arc<RwLock<HashMap<u64, Arc<AtomicBool>>>> = Arc::clone(&active_map);
            let _handle: JoinHandle<()> = spawn(move || {
                let event: GuestHostEvent = if cancel_worker.load(Ordering::Acquire) {
                    GuestHostEvent::HttpError {
                        request_id: req_id,
                        message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                    }
                } else {
                    match handler(&url, None, &|_: u64, _: u64| {}, &cancel_worker) {
                        Ok(chunk) if !cancel_worker.load(Ordering::Acquire) => {
                            GuestHostEvent::HttpChunk {
                                request_id: req_id,
                                status: 200,
                                headers_json: String::new(),
                                chunk,
                                done: true,
                            }
                        }
                        Ok(_) => GuestHostEvent::HttpError {
                            request_id: req_id,
                            message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                        },
                        Err(message) => GuestHostEvent::HttpError {
                            request_id: req_id,
                            message,
                        },
                    }
                };
                if let Some(mut guard) = SafeSync::rwlock_write(&active_worker) {
                    let _: Option<Arc<AtomicBool>> = guard.remove(&req_id);
                }
                Self::push_host_event(&queue_worker, event);
            });
            return req_id;
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(handler) = resolved_handler {
            let event: GuestHostEvent = if cancel_flag.load(Ordering::Acquire) {
                GuestHostEvent::HttpError {
                    request_id: req_id,
                    message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                }
            } else {
                match handler(&url, None, &|_: u64, _: u64| {}, &cancel_flag) {
                    Ok(chunk) if !cancel_flag.load(Ordering::Acquire) => {
                        GuestHostEvent::HttpChunk {
                            request_id: req_id,
                            status: 200,
                            headers_json: String::new(),
                            chunk,
                            done: true,
                        }
                    }
                    Ok(_) => GuestHostEvent::HttpError {
                        request_id: req_id,
                        message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                    },
                    Err(message) => GuestHostEvent::HttpError {
                        request_id: req_id,
                        message,
                    },
                }
            };
            if let Some(mut guard) = SafeSync::rwlock_write(&active_map) {
                let _: Option<Arc<AtomicBool>> = guard.remove(&req_id);
            }
            Self::push_host_event(&queue, event);
            return req_id;
        }
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        {
            let cancel_worker: Arc<AtomicBool> = Arc::clone(&cancel_flag);
            let queue_worker: Arc<RwLock<Vec<GuestHostEvent>>> = Arc::clone(&queue);
            let active_worker: Arc<RwLock<HashMap<u64, Arc<AtomicBool>>>> = Arc::clone(&active_map);
            let _handle: JoinHandle<()> = spawn(move || {
                if cancel_worker.load(Ordering::Acquire) {
                    if let Some(mut guard) = SafeSync::rwlock_write(&active_worker) {
                        let _: Option<Arc<AtomicBool>> = guard.remove(&req_id);
                    }
                    Self::push_host_event(
                        &queue_worker,
                        GuestHostEvent::HttpError {
                            request_id: req_id,
                            message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                        },
                    );
                    return;
                }
                let seq: u64 = CURL_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
                let stamp: u64 = Self::current_unix_ms();
                let tmp_path: PathBuf = env::temp_dir().join(format!(
                    "{APP_GUEST_HTTP_TMP_PREFIX}-{stamp}-{req_id}-{seq}{APP_GUEST_HTTP_TMP_EXT}"
                ));
                let tmp_str: String = tmp_path.to_string_lossy().into_owned();
                let spawn_res: Result<Child, io::Error> = Command::new(APP_GUEST_HTTP_CURL_BIN)
                    .args([
                        APP_GUEST_HTTP_CURL_FLAG_SILENT_FAIL,
                        APP_GUEST_HTTP_CURL_FLAG_MAX_TIME,
                        APP_GUEST_HTTP_CURL_MAX_TIME_SECS,
                        APP_GUEST_HTTP_CURL_FLAG_OUTPUT,
                        tmp_str.as_str(),
                        url.as_str(),
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn();
                let event: GuestHostEvent = match spawn_res {
                    Ok(mut child) => loop {
                        if cancel_worker.load(Ordering::Acquire) {
                            let _: io::Result<()> = child.kill();
                            let _: io::Result<ExitStatus> = child.wait();
                            let _: io::Result<()> = fs::remove_file(&tmp_path);
                            break GuestHostEvent::HttpError {
                                request_id: req_id,
                                message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                            };
                        }
                        match child.try_wait() {
                            Ok(Some(status)) => {
                                let body_res: io::Result<Vec<u8>> = fs::read(&tmp_path);
                                let _: io::Result<()> = fs::remove_file(&tmp_path);
                                if cancel_worker.load(Ordering::Acquire) {
                                    break GuestHostEvent::HttpError {
                                        request_id: req_id,
                                        message: APP_GUEST_HTTP_ERR_CANCELLED.to_string(),
                                    };
                                }
                                if status.success() {
                                    match body_res {
                                        Ok(chunk) => {
                                            break GuestHostEvent::HttpChunk {
                                                request_id: req_id,
                                                status: 200,
                                                headers_json: String::new(),
                                                chunk,
                                                done: true,
                                            };
                                        }
                                        Err(err) => {
                                            break GuestHostEvent::HttpError {
                                                request_id: req_id,
                                                message: err.to_string(),
                                            };
                                        }
                                    }
                                }
                                break GuestHostEvent::HttpError {
                                    request_id: req_id,
                                    message: APP_GUEST_HTTP_ERR_CURL_STATUS.to_string(),
                                };
                            }
                            Ok(None) => sleep(Duration::from_millis(20)),
                            Err(err) => {
                                let _: io::Result<()> = child.kill();
                                let _: io::Result<ExitStatus> = child.wait();
                                let _: io::Result<()> = fs::remove_file(&tmp_path);
                                break GuestHostEvent::HttpError {
                                    request_id: req_id,
                                    message: err.to_string(),
                                };
                            }
                        }
                    },
                    Err(err) => {
                        let _: io::Result<()> = fs::remove_file(&tmp_path);
                        GuestHostEvent::HttpError {
                            request_id: req_id,
                            message: err.to_string(),
                        }
                    }
                };
                if let Some(mut guard) = SafeSync::rwlock_write(&active_worker) {
                    let _: Option<Arc<AtomicBool>> = guard.remove(&req_id);
                }
                Self::push_host_event(&queue_worker, event);
            });
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            if let Some(mut guard) = SafeSync::rwlock_write(&active_map) {
                let _: Option<Arc<AtomicBool>> = guard.remove(&req_id);
            }
            Self::push_host_event(
                &queue,
                GuestHostEvent::HttpError {
                    request_id: req_id,
                    message: APP_GUEST_HTTP_ERR_NO_HANDLER.to_string(),
                },
            );
        }
        req_id
    }

    /// Cancels an active asynchronous host HTTP request by handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u64` - Active request handle returned by `http_start`.
    fn http_cancel(&mut self, req_id: u64) {
        let Self {
            active_http_requests,
            ..
        } = self;
        if let Some(mut guard) = SafeSync::rwlock_write(active_http_requests)
            && let Some(flag) = guard.remove(&req_id)
        {
            flag.store(true, Ordering::Release);
        }
    }

    /// Executes a host persistent key-value storage operation against the bound `PlatformStorageHandle` and enqueues `GuestHostEvent::StorageResult`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded storage operation bytes (binary `[op, key_len, key, val_len, val]` or NUL-delimited `"GET\0k"`/`"SET\0k\0v"`/`"DEL\0k"`/`"CLEAR"`).
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero operation handle ID on acceptance, `0` on malformed operation payload.
    fn storage_op(&mut self, op_bytes: &[u8]) -> u64 {
        let Some((op, key, value)) = Self::decode_guest_storage_op(op_bytes) else {
            return 0;
        };
        let op_id: u64 = self.alloc_async_op_id();
        let (storage, queue): (PlatformStorageHandle, Arc<RwLock<Vec<GuestHostEvent>>>) = {
            let Self {
                storage,
                pending_host_events,
                ..
            } = self;
            (storage.clone(), Arc::clone(pending_host_events))
        };
        let (ok, payload): (bool, Vec<u8>) = match op {
            APP_GUEST_STORAGE_OP_GET => match storage.get(&key) {
                Some(found) => (true, found.into_bytes()),
                None => (false, Vec::new()),
            },
            APP_GUEST_STORAGE_OP_SET => match storage.set(&key, &value) {
                Ok(()) => (true, Vec::new()),
                Err(err) => (false, err.to_string().into_bytes()),
            },
            APP_GUEST_STORAGE_OP_REMOVE => match storage.remove(&key) {
                Ok(()) => (true, Vec::new()),
                Err(err) => (false, err.to_string().into_bytes()),
            },
            APP_GUEST_STORAGE_OP_CLEAR => match storage.clear() {
                Ok(()) => (true, Vec::new()),
                Err(err) => (false, err.to_string().into_bytes()),
            },
            _ => (false, Vec::new()),
        };
        Self::push_host_event(&queue, GuestHostEvent::StorageResult { op_id, ok, payload });
        op_id
    }

    /// Executes a host audio engine operation and queues an acknowledgement `GuestHostEvent::AudioEvent`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded audio operation payload bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero audio operation handle ID on acceptance, `0` on empty payload.
    fn audio_op(&mut self, op_bytes: &[u8]) -> u64 {
        if op_bytes.is_empty() {
            return 0;
        }
        let handle: u64 = self.alloc_async_op_id();
        let queue: Arc<RwLock<Vec<GuestHostEvent>>> = {
            let Self {
                pending_host_events,
                ..
            } = self;
            Arc::clone(pending_host_events)
        };
        let kind: u32 = u32::from(op_bytes[0]);
        Self::push_host_event(
            &queue,
            GuestHostEvent::AudioEvent {
                handle,
                kind,
                position_ms: 0,
            },
        );
        handle
    }

    /// Writes UTF-8 text to the host system clipboard via `SystemCapabilities`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&str` - UTF-8 clipboard text.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, `1` on failure.
    fn clipboard_write(&mut self, text: &str) -> u32 {
        if SystemCapabilities::write_clipboard(text) {
            0
        } else {
            1
        }
    }

    /// Initiates a host clipboard read via `SystemCapabilities::request_clipboard` and queues `GuestHostEvent::ClipboardData`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero request handle ID matching the queued `GuestHostEvent::ClipboardData`.
    fn clipboard_read(&mut self) -> u64 {
        let request_id: u64 = self.alloc_async_op_id();
        let queue: Arc<RwLock<Vec<GuestHostEvent>>> = {
            let Self {
                pending_host_events,
                ..
            } = self;
            Arc::clone(pending_host_events)
        };
        SystemCapabilities::request_clipboard(Rc::new(move |value: Option<String>| {
            Self::push_host_event(
                &queue,
                GuestHostEvent::ClipboardData {
                    request_id,
                    text: value.unwrap_or_default(),
                },
            );
        }));
        request_id
    }

    /// Opens an external HTTP/HTTPS URL via `SystemCapabilities`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&str` - Target external URL string.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, `1` on rejection/failure.
    fn open_external_url(&mut self, url: &str) -> u32 {
        if SystemCapabilities::open_external_url(url) {
            0
        } else {
            1
        }
    }

    /// Displays an OS-level user notification via `SystemCapabilities`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - UTF-8 notification payload (`"title\0body"` or plain message string).
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, `1` on invalid UTF-8 or empty payload.
    fn notify(&mut self, payload: &[u8]) -> u32 {
        let Ok(text) = from_utf8(payload) else {
            return 1;
        };
        if text.is_empty() {
            return 1;
        }
        let (title, body, target_route): (&str, &str, &str) = match text.split_once('\0') {
            Some((head, rest)) => match rest.split_once('\0') {
                Some((msg, route)) => (head, msg, route),
                None => (head, rest, ""),
            },
            None => (text, "", ""),
        };
        let mut hub: PlatformServiceHub = PlatformServiceHub::default();
        let mut notif: SystemNotification = SystemNotification::new(
            APP_GUEST_NOTIFY_DEFAULT_ID.to_string(),
            title.to_string(),
            body.to_string(),
        );
        if !target_route.trim().is_empty() {
            let _: &mut SystemNotification =
                notif.set_target_route(target_route.trim().to_string());
        }
        hub.send_notification(notif);
        let target_opt: Option<&str> =
            (!target_route.trim().is_empty()).then_some(target_route.trim());
        let _: bool = SystemCapabilities::notify_progress(
            APP_GUEST_NOTIFY_DEFAULT_ID,
            title,
            body,
            None,
            false,
            target_opt,
        );
        0
    }

    /// Triggers a host tactile haptic feedback waveform via `SystemCapabilities`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Canonical Guest ABI v2 haptic pattern code.
    fn haptic(&mut self, kind: u32) {
        let style: HapticStyle = Self::haptic_code_to_style(kind);
        let _: bool = dispatch_native_action(NATIVE_ACTION_HAPTIC, style.as_str(), "");
    }

    /// Registers a persistent RGBA8 image texture and returns its handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `Vec<u8>` - Tightly packed RGBA8 pixel bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero image handle ID on success, `0` on invalid dimensions.
    fn register_image(&mut self, width: u32, height: u32, rgba: Vec<u8>) -> u64 {
        let expected: usize = (width as usize)
            .saturating_mul(height as usize)
            .saturating_mul(4);
        if width == 0 || height == 0 || rgba.len() != expected {
            return 0;
        }
        let Self {
            next_image_id,
            images,
            ..
        } = self;
        let id: u64 = *next_image_id;
        *next_image_id = next_image_id.saturating_add(1).max(1);
        let _: Option<ImageBuffer> = images.insert(id, ImageBuffer::new(width, height, rgba));
        id
    }

    /// Releases a previously registered image handle from the host texture table.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u64` - Registered image handle ID.
    fn release_image(&mut self, image_id: u64) {
        let Self { images, .. } = self;
        let _: Option<ImageBuffer> = images.remove(&image_id);
    }

    /// Resolves a registered image handle to its cloned `ImageBuffer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `u64` - Registered image handle ID.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - Cloned `ImageBuffer` when registered.
    fn resolve_image(&self, image_id: u64) -> Option<ImageBuffer> {
        let Self { images, .. } = self;
        images.get(&image_id).cloned()
    }

    /// Updates the active host display scale factor forwarded to `measure_text`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `f32` - Active host display scale factor.
    fn set_scale_factor(&mut self, next_scale: f32) {
        let Self { scale_factor, .. } = self;
        if next_scale.is_finite() {
            *scale_factor = next_scale.clamp(0.25, 16.0);
        }
    }

    /// Drains all completed asynchronous `GuestHostEvent` responses queued by host imports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestHostEvent>` - FIFO list of completed host events.
    fn drain_pending_host_events(&mut self) -> Vec<GuestHostEvent> {
        self.drain_pending_events()
    }

    /// Drains all host `WindowCommand` entries queued by guest cursor, IME, or window imports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowCommand>` - FIFO list of host window commands.
    fn drain_pending_window_commands(&mut self) -> Vec<WindowCommand> {
        let Self {
            pending_window_commands,
            ..
        } = self;
        SafeSync::rwlock_write(pending_window_commands)
            .map(|mut guard: RwLockWriteGuard<'_, Vec<WindowCommand>>| take(&mut *guard))
            .unwrap_or_default()
    }

    /// Drains all structured `GuestUpdaterCommand` entries queued by guest updater UI controls.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestUpdaterCommand>` - FIFO list of host updater commands.
    fn drain_pending_updater_commands(&mut self) -> Vec<GuestUpdaterCommand> {
        let Self {
            pending_updater_commands,
            ..
        } = self;
        SafeSync::rwlock_write(pending_updater_commands)
            .map(|mut guard: RwLockWriteGuard<'_, Vec<GuestUpdaterCommand>>| take(&mut *guard))
            .unwrap_or_default()
    }

    /// Returns `true` when asynchronous host events are queued awaiting delivery to the guest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether pending asynchronous host events exist.
    fn has_pending_host_events(&self) -> bool {
        let Self {
            pending_host_events,
            ..
        } = self;
        SafeSync::rwlock_read(pending_host_events)
            .map(|guard: RwLockReadGuard<'_, Vec<GuestHostEvent>>| !guard.is_empty())
            .unwrap_or(false)
    }

    /// Returns the latest cached guest UTF-16 IME context `(text, sel_utf16_start, sel_utf16_len)`, if active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<(String, usize, usize)>` - Active guest IME context when present.
    fn active_ime_context(&self) -> Option<(String, usize, usize)> {
        let Self {
            guest_ime_context, ..
        } = self;
        SafeSync::rwlock_read(guest_ime_context)
            .and_then(|guard: RwLockReadGuard<'_, Option<(String, usize, usize)>>| guard.clone())
    }

    /// Returns the latest cached guest logical IME cursor rectangle, if active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Active guest IME cursor rectangle when present.
    fn active_ime_cursor_rect(&self) -> Option<Rect> {
        let Self { guest_ime_rect, .. } = self;
        SafeSync::rwlock_read(guest_ime_rect)
            .and_then(|guard: RwLockReadGuard<'_, Option<Rect>>| *guard)
    }

    /// Drains the latest pending guest IME context update for host platform synchronization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<Option<(String, usize, usize)>>` - Pending IME context transition, if any.
    fn drain_pending_ime_context(&mut self) -> Option<Option<(String, usize, usize)>> {
        let Self {
            pending_ime_context,
            ..
        } = self;
        SafeSync::rwlock_write(pending_ime_context).and_then(
            |mut guard: RwLockWriteGuard<'_, Option<Option<(String, usize, usize)>>>| guard.take(),
        )
    }
}

/// Ensures every platform backend pauses its frame pump, closes its window, and clears retained scene state when `App` drops.
impl Drop for App {
    /// Pauses any OS frame pump, closes the primary native window, and releases mounted scopes, pending timers, and scene nodes on shutdown.
    fn drop(&mut self) {
        let wid: WindowId = self.get_window_state().get_id();
        let Self {
            platform,
            scene,
            context,
            mount_owner_tag,
            mount_cleanup,
            frame_arena,
            ..
        } = self;
        platform.set_frame_pump_paused(true);
        let _: Result<(), PlatformError> = platform.apply_command(WindowCommand::Close(wid));
        *mount_owner_tag = None;
        if let Some(cleanup) = mount_cleanup.take() {
            cleanup();
        }
        frame_arena.callbacks.clear();
        context.clear_pending_timers();
        scene.clear_for_drop();
    }
}
