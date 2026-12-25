use super::*;

/// Shared font, glyph atlas, and text shaping constructors for `FontAtlasService`.
impl FontAtlasService {
    /// Creates a shared font and glyph service bound to `font_provider` with zero eager glyph allocation.
    ///
    /// # Arguments
    ///
    /// - `NativeSystemFont` - Native OS or deterministic font provider.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized shared font service.
    #[must_use]
    pub fn with_font_provider(font_provider: NativeSystemFont) -> Self {
        Self {
            font_provider,
            glyph_atlas: GlyphAtlas::default(),
            text_shaping_cache: TextShapingCache::default(),
        }
    }
}

/// Fluent builder helpers for `FrameRenderParams`.
impl FrameRenderParams {
    /// Creates frame render parameters for `viewport` with `1.0` scale, white clear color, and full damage.
    ///
    /// # Arguments
    ///
    /// - `Size` - Logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready render parameters.
    #[must_use]
    pub fn new(viewport: Size) -> Self {
        Self {
            viewport,
            scale_factor: 1.0,
            clear_color: COLOR_WHITE,
            layout_stats: LayoutStats::default(),
            damage: DamageRegion::full(),
            physical_width: 0,
            physical_height: 0,
        }
    }

    /// Sets the active DPI scale factor clamped to `[0.25, 16.0]`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base parameters.
    /// - `f32` - Scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated parameters.
    #[must_use]
    pub fn with_scale(mut self, scale_factor: f32) -> Self {
        self.set_scale_factor(scale_factor.clamp(0.25, 16.0));
        self
    }

    /// Attaches exact authoritative physical backing dimensions `(physical_width, physical_height)` preventing fractional-DPI round-trip drift.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base parameters.
    /// - `u32` - Authoritative physical width in pixels.
    /// - `u32` - Authoritative physical height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated parameters.
    #[must_use]
    pub fn with_physical_size(mut self, physical_width: u32, physical_height: u32) -> Self {
        self.set_physical_width(physical_width);
        self.set_physical_height(physical_height);
        self
    }
}

/// Single-backend pipeline construction, live mode switching, and frame rendering for `Renderer`.
impl Renderer {
    /// Creates a `Renderer` instantiating strictly ONE active backend for `platform` and `config`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active execution platform.
    /// - `PlatformCapabilities` - Hardware capabilities reported by the platform backend.
    /// - `u32` - Initial physical width.
    /// - `u32` - Initial physical height.
    /// - `RenderConfig` - Requested rendering configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized single-backend renderer facade with zero eager fallback allocation.
    #[must_use]
    pub fn new(
        platform: PlatformKind,
        capabilities: PlatformCapabilities,
        width: u32,
        height: u32,
        config: RenderConfig,
    ) -> Self {
        Self::with_display_hz(
            platform,
            capabilities,
            width,
            height,
            config,
            platform.default_refresh_rate_hz(),
        )
    }

    /// Creates a `Renderer` bound to live `display_refresh_hz` and instantiating strictly ONE active backend.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active execution platform.
    /// - `PlatformCapabilities` - Hardware capabilities reported by the platform backend.
    /// - `u32` - Initial physical width.
    /// - `u32` - Initial physical height.
    /// - `RenderConfig` - Requested rendering configuration.
    /// - `f32` - Live native display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized single-backend renderer facade.
    #[must_use]
    pub fn with_display_hz(
        platform: PlatformKind,
        capabilities: PlatformCapabilities,
        width: u32,
        height: u32,
        config: RenderConfig,
        display_refresh_hz: f32,
    ) -> Self {
        let (active_mode, active_backend): (RenderMode, GraphicsBackend) =
            Self::resolve_mode_and_backend(platform, capabilities, config);
        let readback_mirror: bool = !config.get_direct_gpu_present();
        let compute_pixel_hash: bool =
            platform == PlatformKind::Headless || active_backend == GraphicsBackend::Headless;
        let font_provider: NativeSystemFont = if platform == PlatformKind::Headless {
            NativeSystemFont::deterministic()
        } else {
            NativeSystemFont::system()
        };
        let font_service: FontAtlasService =
            FontAtlasService::with_font_provider(font_provider.clone());
        let mut display_list: DisplayList = DisplayList::default();
        display_list.reserve_steady_state();
        let active_backend_impl: ActiveRenderBackend = match active_mode {
            RenderMode::Software => ActiveRenderBackend::Software(Box::new(
                SoftwareRenderer::with_font_provider(width, height, config, font_provider),
            )),
            RenderMode::Hybrid => {
                ActiveRenderBackend::Hybrid(Box::new(HybridRenderer::with_backend_and_font(
                    active_backend,
                    width,
                    height,
                    config,
                    font_provider,
                )))
            }
            RenderMode::Hardware | RenderMode::Auto => {
                let (hw_w, hw_h): (u32, u32) = if readback_mirror {
                    (width, height)
                } else {
                    (0, 0)
                };
                ActiveRenderBackend::Hardware(Box::new(HardwareRenderer::with_backend_and_font(
                    active_backend,
                    hw_w,
                    hw_h,
                    config,
                    readback_mirror,
                    font_provider,
                )))
            }
        };
        let semantics: RenderSemanticsContract =
            RenderSemanticsContract::from_render_config(config, 1.0);
        let host_profile: HostCapabilityProfile =
            HostCapabilityProfile::from_platform(platform, capabilities);
        let mut router_cfg: AdaptiveRouterConfig = AdaptiveRouterConfig::default();
        router_cfg.set_switch_mode(config.get_adaptive_switch_mode());
        let mut adaptive_router: AdaptiveRenderRouter =
            AdaptiveRenderRouter::new(router_cfg, host_profile, display_refresh_hz as f64);
        let active_candidate: RenderBackendCandidate = match active_mode {
            RenderMode::Software => {
                if platform == PlatformKind::Terminal {
                    RenderBackendCandidate::Terminal
                } else {
                    RenderBackendCandidate::Software
                }
            }
            RenderMode::Hybrid => RenderBackendCandidate::Hybrid,
            RenderMode::Hardware | RenderMode::Auto => {
                if config.get_direct_gpu_present() {
                    RenderBackendCandidate::GpuDirect
                } else {
                    RenderBackendCandidate::GpuUpload
                }
            }
        };
        adaptive_router.set_active_candidate(active_candidate);
        adaptive_router.set_recommended_candidate(active_candidate);
        let initial_metrics: AdaptiveFrameMetrics = AdaptiveFrameMetrics::with_context(
            ObservableMetric::Measured(display_refresh_hz as f64),
            PresentTimingSource::Unobservable,
            adaptive_router.snapshot(),
        );
        Self {
            config,
            active_mode,
            active_backend,
            active_platform: platform,
            active_backend_impl,
            fallback_software: None,
            font_service,
            surface_width: width,
            surface_height: height,
            paint_pass: PaintPass,
            paint_fragment_cache: PaintFragmentCache::default(),
            display_list,
            frame_index: 0,
            compute_pixel_hash,
            telemetry_enabled: false,
            last_hashed_mode: None,
            last_hashed_dims: (0, 0),
            last_stats: FrameStats::default(),
            fallback_policy: FallbackPolicyEngine::with_display_hz(display_refresh_hz, semantics),
            composite_fast_path_frames: 0,
            cpu_fallback_frames: 0,
            adaptive_router,
            last_adaptive_metrics: initial_metrics,
            execution_router: AdaptiveExecutionRouter::default(),
            render_graph: RenderGraph::default(),
            last_scale_bits: 0,
            last_aa_mode: None,
            direct_submission_scratch: Box::new(GpuFrameSubmission::default()),
            direct_batch_tail_pool: Vec::new(),
        }
    }

    /// Returns an immutable reference to the single active rendering backend enum.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `&ActiveRenderBackend` - Active backend variant.
    #[must_use]
    pub fn active_backend_ref(&self) -> &ActiveRenderBackend {
        let Self {
            active_backend_impl,
            ..
        } = self;
        active_backend_impl
    }

    /// Returns a reference to the active or lazily-instantiated `SoftwareRenderer`, if one exists.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `Option<&SoftwareRenderer>` - Software renderer reference when active or lazily allocated.
    #[must_use]
    pub fn software(&self) -> Option<&SoftwareRenderer> {
        let Self {
            active_backend_impl,
            fallback_software,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => Some(stroke_width.as_ref()),
            ActiveRenderBackend::Hybrid(hy) => Some(hy.get_software()),
            ActiveRenderBackend::Hardware(_) => fallback_software.as_deref(),
        }
    }

    /// Returns a reference to the active `HardwareRenderer` when hardware mode is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `Option<&HardwareRenderer>` - Active hardware renderer, or `None` when inactive.
    #[must_use]
    pub fn hardware(&self) -> Option<&HardwareRenderer> {
        let Self {
            active_backend_impl,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Hardware(hw) => Some(hw.as_ref()),
            ActiveRenderBackend::Software(_) | ActiveRenderBackend::Hybrid(_) => None,
        }
    }

    /// Returns a reference to the active `HybridRenderer` when hybrid mode is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `Option<&HybridRenderer>` - Active hybrid renderer, or `None` when inactive.
    #[must_use]
    pub fn hybrid(&self) -> Option<&HybridRenderer> {
        let Self {
            active_backend_impl,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Hybrid(hy) => Some(hy.as_ref()),
            ActiveRenderBackend::Software(_) | ActiveRenderBackend::Hardware(_) => None,
        }
    }

    /// Returns `true` when the lazy CPU fallback `SoftwareRenderer` has been instantiated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `fallback_software` is currently allocated.
    #[must_use]
    pub fn has_fallback_software(&self) -> bool {
        let Self {
            fallback_software, ..
        } = self;
        fallback_software.is_some()
    }

    /// Returns total CPU RGBA8 framebuffer bytes currently allocated across active and fallback renderers (`0` in GPU direct-draw mode).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Total allocated CPU framebuffer pixel bytes.
    #[must_use]
    pub fn allocated_cpu_framebuffer_bytes(&self) -> usize {
        let Self {
            active_backend_impl,
            fallback_software,
            ..
        } = self;
        let active_bytes: usize = match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => {
                stroke_width.allocated_framebuffer_bytes()
            }
            ActiveRenderBackend::Hybrid(hy) => hy.get_software().allocated_framebuffer_bytes(),
            ActiveRenderBackend::Hardware(hw) => hw.get_readback().allocated_framebuffer_bytes(),
        };
        let fallback_bytes: usize = fallback_software
            .as_deref()
            .map_or(0, SoftwareRenderer::allocated_framebuffer_bytes);
        active_bytes.saturating_add(fallback_bytes)
    }

    /// Lazily allocates `fallback_software` if unset and returns a mutable reference to it, reusing `font_service`.
    ///
    /// # Arguments
    ///
    /// - `&'a mut Option<Box<SoftwareRenderer>>` - Fallback slot to populate lazily.
    /// - `&mut FontAtlasService` - Shared font and glyph atlas service.
    /// - `(RenderConfig, u32, u32, bool)` - Tuple `(config, width, height, telemetry_enabled)`.
    ///
    /// # Returns
    ///
    /// - `&'a mut SoftwareRenderer` - Mutable reference to the lazy CPU reference renderer.
    fn ensure_fallback_software<'a>(
        fallback_slot: &'a mut Option<Box<SoftwareRenderer>>,
        font_service: &mut FontAtlasService,
        opts: (RenderConfig, u32, u32, bool),
    ) -> &'a mut SoftwareRenderer {
        let (config, width, height, telemetry_enabled): (RenderConfig, u32, u32, bool) = opts;
        let sw_box: &mut Box<SoftwareRenderer> = fallback_slot.get_or_insert_with(|| {
            let mut sw_cfg: RenderConfig = config;
            sw_cfg.set_mode(RenderMode::Software);
            sw_cfg.set_direct_gpu_present(false);
            let mut stroke_width: SoftwareRenderer = SoftwareRenderer::with_font_provider(
                width,
                height,
                sw_cfg,
                font_service.get_font_provider().clone(),
            );
            swap(
                stroke_width.get_mut_glyph_atlas(),
                font_service.get_mut_glyph_atlas(),
            );
            stroke_width.set_telemetry_enabled(telemetry_enabled);
            Box::new(stroke_width)
        });
        sw_box.as_mut()
    }

    /// Returns a mutable reference to the active software renderer, lazily instantiating `fallback_software` only when in hardware mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    ///
    /// # Returns
    ///
    /// - `&mut SoftwareRenderer` - Mutable software renderer reference.
    pub fn get_mut_software(&mut self) -> &mut SoftwareRenderer {
        let Self {
            active_backend_impl,
            fallback_software,
            font_service,
            config,
            surface_width,
            surface_height,
            telemetry_enabled,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => stroke_width.as_mut(),
            ActiveRenderBackend::Hybrid(hy) => hy.get_mut_software(),
            ActiveRenderBackend::Hardware(_) => Self::ensure_fallback_software(
                fallback_software,
                font_service,
                (*config, *surface_width, *surface_height, *telemetry_enabled),
            ),
        }
    }

    /// Updates whether timing instrumentation (`Instant::now`) is active inside software band scheduling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `bool` - `true` to enable per-dispatch microsecond timing instrumentation.
    pub fn set_timing_telemetry_enabled(&mut self, enabled: bool) {
        self.set_telemetry_enabled(enabled);
        let Self {
            active_backend_impl,
            fallback_software,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => {
                stroke_width.set_telemetry_enabled(enabled);
            }
            ActiveRenderBackend::Hybrid(hy) => {
                hy.get_mut_software().set_telemetry_enabled(enabled);
            }
            ActiveRenderBackend::Hardware(hw) => {
                hw.get_mut_readback().set_telemetry_enabled(enabled);
            }
        }
        if let Some(source_width) = fallback_software.as_deref_mut() {
            source_width.set_telemetry_enabled(enabled);
        }
    }

    /// Updates adaptive worker-pool spin behavior for active animation/scroll vs idle periods.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `bool` - `true` during active animation or scrolling; `false` when idle to drop worker spin to `0`.
    pub fn set_high_frequency_active(&mut self, active: bool) {
        let Self {
            active_backend_impl,
            fallback_software,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => {
                stroke_width.set_high_frequency_active(active)
            }
            ActiveRenderBackend::Hybrid(hy) => {
                hy.get_mut_software().set_high_frequency_active(active);
            }
            ActiveRenderBackend::Hardware(hw) => {
                hw.get_mut_readback().set_high_frequency_active(active);
            }
        }
        if let Some(source_width) = fallback_software.as_deref_mut() {
            source_width.set_high_frequency_active(active);
        }
    }

    /// Invalidates cached GPU batch reuse state and forces full glyph and image atlas re-uploads on the next frame after surface or context recreation.
    pub fn invalidate_gpu_surface_resources(&mut self) {
        let Self {
            active_backend_impl,
            last_hashed_mode,
            ..
        } = self;
        *last_hashed_mode = None;
        match active_backend_impl {
            ActiveRenderBackend::Hardware(hw) => {
                hw.invalidate_gpu_surface_resources();
            }
            ActiveRenderBackend::Hybrid(hy) => {
                hy.invalidate_gpu_surface_resources();
            }
            ActiveRenderBackend::Software(_) => {}
        }
    }

    /// Enables or disables direct GPU rendering without steady-state CPU RGBA readback mirroring.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `bool` - `true` for GPU direct-draw (zero CPU RGBA mirror); `false` to enable software readback mirror.
    pub fn set_direct_gpu_present(&mut self, enabled: bool) {
        let mut config_spec: RenderConfig = self.get_config();
        config_spec.set_direct_gpu_present(enabled);
        self.set_config(config_spec);
        let Self {
            active_backend_impl,
            last_hashed_mode,
            ..
        } = self;
        if let ActiveRenderBackend::Hardware(hw) = active_backend_impl {
            hw.set_enable_readback(!enabled);
            hw.set_per_glyph_atlas(enabled);
            if enabled {
                hw.get_mut_readback().release_framebuffer();
                hw.invalidate_gpu_surface_resources();
            }
        }
        *last_hashed_mode = None;
    }

    /// Synchronizes the fallback policy engine with the active native display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `f32` - Active display refresh rate in Hertz.
    pub fn set_display_refresh_rate_hz(&mut self, display_refresh_hz: f32) {
        self.get_mut_fallback_policy()
            .update_display_refresh_hz(display_refresh_hz);
        if display_refresh_hz.is_finite() && display_refresh_hz > 0.0 {
            self.get_mut_adaptive_router()
                .set_display_mode_hz(display_refresh_hz as f64);
        }
    }

    /// Returns a compact serializable telemetry snapshot of the active `AdaptiveRenderRouter`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveRouterSnapshot` - Current adaptive router and handoff snapshot.
    #[must_use]
    pub fn adaptive_router_snapshot(&self) -> AdaptiveRouterSnapshot {
        self.get_adaptive_router().snapshot()
    }

    /// Returns the active rollout switch mode (`RecommendOnly` vs `AutoSwitch`) on `AdaptiveRenderRouter`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveSwitchMode` - Active rollout switch policy.
    #[must_use]
    pub fn adaptive_switch_mode(&self) -> AdaptiveSwitchMode {
        self.get_adaptive_router().get_config().get_switch_mode()
    }

    /// Updates the rollout switch mode (`RecommendOnly` vs `AutoSwitch`) on both `RenderConfig` and the live `AdaptiveRenderRouter`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `AdaptiveSwitchMode` - Requested rollout switch policy.
    pub fn set_adaptive_switch_mode(&mut self, mode: AdaptiveSwitchMode) {
        let mut config_spec: RenderConfig = self.get_config();
        config_spec.set_adaptive_switch_mode(mode);
        self.set_config(config_spec);
        let mut router_cfg: AdaptiveRouterConfig = self.get_adaptive_router().get_config();
        router_cfg.set_switch_mode(mode);
        self.get_mut_adaptive_router().set_config(router_cfg);
        let snap: AdaptiveRouterSnapshot = self.get_adaptive_router().snapshot();
        self.get_mut_last_adaptive_metrics()
            .set_adaptive_router(snap);
    }

    /// Returns the most recent truthful `AdaptiveFrameMetrics` snapshot synchronized with the live router state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveFrameMetrics` - Truthful per-frame adaptive observability snapshot.
    #[must_use]
    pub fn adaptive_frame_metrics(&self) -> AdaptiveFrameMetrics {
        let mut metrics: AdaptiveFrameMetrics = self.get_last_adaptive_metrics();
        metrics.set_adaptive_router(self.get_adaptive_router().snapshot());
        metrics
    }

    /// Applies an adaptive candidate selection to the active pipeline, aligning `direct_gpu_present` strictly with GPU-first selection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `PlatformKind` - Active platform kind.
    /// - `PlatformCapabilities` - Host hardware capabilities.
    /// - `RenderBackendCandidate` - Candidate backend to activate.
    pub fn apply_adaptive_candidate(
        &mut self,
        platform: PlatformKind,
        capabilities: PlatformCapabilities,
        candidate: RenderBackendCandidate,
    ) {
        let direct_gpu: bool = candidate.is_direct_gpu();
        let mut config_spec: RenderConfig = self.get_config();
        config_spec.set_direct_gpu_present(direct_gpu);
        self.set_config(config_spec);
        self.switch_mode(platform, capabilities, candidate.to_render_mode());
        self.set_direct_gpu_present(direct_gpu);
        self.get_mut_adaptive_router()
            .set_active_candidate(candidate);
        self.get_mut_adaptive_router()
            .set_recommended_candidate(candidate);
    }

    /// Captures the active visual semantics contract verifying zero quality degradation across fallback transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `RenderSemanticsContract` - Immutable visual fidelity snapshot.
    #[must_use]
    pub fn semantics_contract(&self, scale_factor: f32) -> RenderSemanticsContract {
        RenderSemanticsContract::from_render_config(self.get_config(), scale_factor)
    }

    /// Returns `true` when the active render backend's font provider uses native OS system fonts (CoreText/DirectWrite/FreeType) rather than deterministic 5x7 bitmap fallback glyphs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when layout, paint, and rasterization must all use native OS font metrics consistently.
    #[must_use]
    pub fn uses_native_text_metrics(&self) -> bool {
        let Self {
            active_backend_impl,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(sw) => !sw.get_font_provider().get_deterministic_only(),
            ActiveRenderBackend::Hybrid(hyb) => !hyb
                .get_software()
                .get_font_provider()
                .get_deterministic_only(),
            ActiveRenderBackend::Hardware(hw) => !hw
                .get_readback()
                .get_font_provider()
                .get_deterministic_only(),
        }
    }

    /// Captures an on-demand CPU reference framebuffer for pixel-parity verification even while direct GPU draw is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `DamageRegion` - Damage region to rasterize into the reference framebuffer.
    ///
    /// # Returns
    ///
    /// - `&Framebuffer` - Rendered full-fidelity CPU reference RGBA8 framebuffer.
    pub fn capture_reference_framebuffer(&mut self, damage: DamageRegion) -> &Framebuffer {
        let Self {
            active_backend_impl,
            fallback_software,
            font_service,
            config,
            surface_width,
            surface_height,
            telemetry_enabled,
            display_list,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => {
                let (_, _): (usize, usize) = stroke_width.render(display_list, damage);
                stroke_width.get_framebuffer()
            }
            ActiveRenderBackend::Hybrid(hy) => hy.get_software().get_framebuffer(),
            ActiveRenderBackend::Hardware(hw) => {
                if hw.get_enable_readback() {
                    hw.capture_reference_readback(display_list, damage)
                } else {
                    let source_width: &mut SoftwareRenderer = Self::ensure_fallback_software(
                        fallback_software,
                        font_service,
                        (*config, *surface_width, *surface_height, *telemetry_enabled),
                    );
                    let (_, _): (usize, usize) = source_width.render(display_list, damage);
                    source_width.get_framebuffer()
                }
            }
        }
    }

    /// Evaluates `trigger` through `FallbackPolicyEngine` and applies strictly non-degrading cache trimming or CPU reference switching.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `FallbackTrigger` - Runtime pressure, frame overrun, or GPU fault trigger.
    /// - `u64` - Monotonic clock timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `FallbackAction` - Strictly non-degrading action applied.
    pub fn apply_fallback_trigger(
        &mut self,
        trigger: FallbackTrigger,
        now_ms: u64,
    ) -> FallbackAction {
        let action: FallbackAction = self
            .get_mut_fallback_policy()
            .evaluate_trigger(trigger, now_ms);
        match action {
            FallbackAction::TrimPrefetchAndColdCache { retain_ratio } => {
                let Self {
                    active_backend_impl,
                    fallback_software,
                    font_service,
                    paint_fragment_cache,
                    ..
                } = self;
                let budget: usize =
                    ((GLYPH_ATLAS_DEFAULT_BUDGET_BYTES as f32) * retain_ratio.clamp(0.1, 1.0))
                        .round()
                        .max(GLYPH_ATLAS_MIN_BUDGET_BYTES as f32) as usize;
                font_service.get_mut_glyph_atlas().set_memory_budget(budget);
                match active_backend_impl {
                    ActiveRenderBackend::Software(stroke_width) => {
                        stroke_width.get_mut_glyph_atlas().set_memory_budget(budget);
                    }
                    ActiveRenderBackend::Hybrid(hy) => {
                        hy.get_mut_software()
                            .get_mut_glyph_atlas()
                            .set_memory_budget(budget);
                    }
                    ActiveRenderBackend::Hardware(hw) => {
                        let _: usize = hw.trim_gpu_caches(retain_ratio);
                        hw.get_mut_readback()
                            .get_mut_glyph_atlas()
                            .set_memory_budget(budget);
                    }
                }
                if let Some(source_width) = fallback_software.as_deref_mut() {
                    source_width.get_mut_glyph_atlas().set_memory_budget(budget);
                }
                if retain_ratio <= FALLBACK_CRITICAL_RETAIN_RATIO + 0.01 {
                    paint_fragment_cache.clear();
                }
            }
            FallbackAction::SwitchToCpuReference { .. } => {
                let mut next_cfg: RenderConfig = self.get_config();
                next_cfg.set_mode(RenderMode::Software);
                next_cfg.set_direct_gpu_present(false);
                self.set_config(next_cfg);
                self.set_active_mode(RenderMode::Software);
                self.set_active_backend(GraphicsBackend::SoftwareCpu);
                let Self {
                    active_backend_impl,
                    fallback_software,
                    font_service,
                    surface_width,
                    surface_height,
                    telemetry_enabled,
                    last_hashed_mode,
                    ..
                } = self;
                if !matches!(active_backend_impl, ActiveRenderBackend::Software(_)) {
                    let next_sw: Box<SoftwareRenderer> = match fallback_software.take() {
                        Some(existing) => existing,
                        None => {
                            let mut span_width: SoftwareRenderer =
                                SoftwareRenderer::with_font_provider(
                                    *surface_width,
                                    *surface_height,
                                    next_cfg,
                                    font_service.get_font_provider().clone(),
                                );
                            swap(
                                span_width.get_mut_glyph_atlas(),
                                font_service.get_mut_glyph_atlas(),
                            );
                            span_width.set_telemetry_enabled(*telemetry_enabled);
                            Box::new(span_width)
                        }
                    };
                    *active_backend_impl = ActiveRenderBackend::Software(next_sw);
                }
                *last_hashed_mode = None;
            }
            FallbackAction::None
            | FallbackAction::AdjustPresentCadence { .. }
            | FallbackAction::RouteLayerToCpuReference => {}
        }
        action
    }

    /// Resolves `(RenderMode, GraphicsBackend)` deterministically from platform capabilities and user preference.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target platform.
    /// - `PlatformCapabilities` - Hardware support flags.
    /// - `RenderConfig` - User configuration.
    ///
    /// # Returns
    ///
    /// - `(RenderMode, GraphicsBackend)` - Concrete resolved mode and backend.
    #[must_use]
    pub fn resolve_mode_and_backend(
        platform: PlatformKind,
        capabilities: PlatformCapabilities,
        config: RenderConfig,
    ) -> (RenderMode, GraphicsBackend) {
        let default_gpu: GraphicsBackend = platform.default_graphics_backend();
        let mode: RenderMode = match config.get_mode() {
            RenderMode::Auto => {
                if capabilities.get_hardware_gpu() {
                    RenderMode::Hardware
                } else {
                    RenderMode::Software
                }
            }
            explicit => explicit,
        };
        let backend: GraphicsBackend = match mode {
            RenderMode::Software => match platform {
                PlatformKind::Web | PlatformKind::MiniApp | PlatformKind::QuickApp => {
                    GraphicsBackend::Canvas2d
                }
                _ => GraphicsBackend::SoftwareCpu,
            },
            RenderMode::Hardware | RenderMode::Hybrid => {
                config.preferred_backend_value().unwrap_or(default_gpu)
            }
            RenderMode::Auto => default_gpu,
        };
        (mode, backend)
    }

    /// Dynamically switches the active rendering mode at runtime, instantiating only the target backend and transferring the shared glyph atlas.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `PlatformKind` - Active platform kind.
    /// - `PlatformCapabilities` - Platform hardware capabilities.
    /// - `RenderMode` - Target render mode.
    pub fn switch_mode(
        &mut self,
        platform: PlatformKind,
        capabilities: PlatformCapabilities,
        mode: RenderMode,
    ) {
        let mut next_cfg: RenderConfig = self.get_config();
        next_cfg.set_mode(mode);
        let (resolved_mode, resolved_backend): (RenderMode, GraphicsBackend) =
            Self::resolve_mode_and_backend(platform, capabilities, next_cfg);
        self.set_config(next_cfg);
        self.set_active_mode(resolved_mode);
        self.set_active_backend(resolved_backend);
        let Self {
            active_backend_impl,
            fallback_software,
            font_service,
            surface_width,
            surface_height,
            telemetry_enabled,
            last_hashed_mode,
            ..
        } = self;
        *last_hashed_mode = None;
        let same_variant: bool = matches!(
            (&*active_backend_impl, resolved_mode),
            (ActiveRenderBackend::Software(_), RenderMode::Software)
                | (
                    ActiveRenderBackend::Hardware(_),
                    RenderMode::Hardware | RenderMode::Auto
                )
                | (ActiveRenderBackend::Hybrid(_), RenderMode::Hybrid)
        );
        if same_variant {
            match active_backend_impl {
                ActiveRenderBackend::Hardware(hw) => {
                    hw.get_mut_driver().switch_backend(resolved_backend);
                }
                ActiveRenderBackend::Hybrid(hy) => {
                    hy.get_mut_driver().switch_backend(resolved_backend);
                }
                ActiveRenderBackend::Software(_) => {}
            }
            return;
        }
        let mut carried_atlas: GlyphAtlas = take(font_service.get_mut_glyph_atlas());
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => {
                if !stroke_width.get_glyph_atlas().is_empty() {
                    carried_atlas = take(stroke_width.get_mut_glyph_atlas());
                }
            }
            ActiveRenderBackend::Hybrid(hy) => {
                if !hy.get_software().get_glyph_atlas().is_empty() {
                    carried_atlas = take(hy.get_mut_software().get_mut_glyph_atlas());
                }
            }
            ActiveRenderBackend::Hardware(hw) => {
                if !hw.get_readback().get_glyph_atlas().is_empty() {
                    carried_atlas = take(hw.get_mut_readback().get_mut_glyph_atlas());
                }
            }
        }
        let font_provider: NativeSystemFont = font_service.get_font_provider().clone();
        let next_backend: ActiveRenderBackend = match resolved_mode {
            RenderMode::Software => {
                let mut source_width: Box<SoftwareRenderer> = match fallback_software.take() {
                    Some(existing) => existing,
                    None => {
                        let mut sw_cfg: RenderConfig = next_cfg;
                        sw_cfg.set_direct_gpu_present(false);
                        Box::new(SoftwareRenderer::with_font_provider(
                            *surface_width,
                            *surface_height,
                            sw_cfg,
                            font_provider,
                        ))
                    }
                };
                if !carried_atlas.is_empty() {
                    source_width.set_glyph_atlas(carried_atlas);
                }
                source_width.set_telemetry_enabled(*telemetry_enabled);
                ActiveRenderBackend::Software(source_width)
            }
            RenderMode::Hybrid => {
                let mut hy_cfg: RenderConfig = next_cfg;
                hy_cfg.set_direct_gpu_present(false);
                let mut hy: HybridRenderer = HybridRenderer::with_backend_and_font(
                    resolved_backend,
                    *surface_width,
                    *surface_height,
                    hy_cfg,
                    font_provider,
                );
                if !carried_atlas.is_empty() {
                    hy.get_mut_software().set_glyph_atlas(carried_atlas);
                }
                hy.get_mut_software()
                    .set_telemetry_enabled(*telemetry_enabled);
                ActiveRenderBackend::Hybrid(Box::new(hy))
            }
            RenderMode::Hardware | RenderMode::Auto => {
                let readback_mirror: bool = !next_cfg.get_direct_gpu_present();
                let (hw_w, hw_h): (u32, u32) = if readback_mirror {
                    (*surface_width, *surface_height)
                } else {
                    (0, 0)
                };
                let mut hw: HardwareRenderer = HardwareRenderer::with_backend_and_font(
                    resolved_backend,
                    hw_w,
                    hw_h,
                    next_cfg,
                    readback_mirror,
                    font_provider,
                );
                if !carried_atlas.is_empty() {
                    hw.get_mut_readback().set_glyph_atlas(carried_atlas);
                }
                hw.get_mut_readback()
                    .set_telemetry_enabled(*telemetry_enabled);
                ActiveRenderBackend::Hardware(Box::new(hw))
            }
        };
        *active_backend_impl = next_backend;
    }

    /// Compiles `tree` into a `DisplayList`, executes the active render backend, and returns `FrameStats`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `Size` - Logical viewport dimensions.
    /// - `f32` - Active DPI scale factor.
    /// - `Color` - Surface clear color.
    /// - `LayoutStats` - Telemetry from the layout pass.
    /// - `DamageRegion` - Damaged screen region.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame performance and pixel-hash telemetry.
    pub fn render_frame(
        &mut self,
        tree: &SceneTree,
        viewport: Size,
        scale_factor: f32,
        clear_color: Color,
        layout_stats: LayoutStats,
        damage: DamageRegion,
    ) -> Result<FrameStats, PlatformError> {
        let mut params: FrameRenderParams =
            FrameRenderParams::new(viewport).with_scale(scale_factor);
        let _: &mut FrameRenderParams = params
            .set_clear_color(clear_color)
            .set_layout_stats(layout_stats)
            .set_damage(damage);
        self.render_frame_composite_aware(tree, &params, false)
    }

    /// Compiles `tree` into a `DisplayList`, honoring composite-only fast paths and non-degrading CPU reference fallback on unsupported GPU effects.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `&FrameRenderParams` - Viewport, DPI, clear color, layout stats, and damage bundle.
    /// - `bool` - Whether only composite/scroll properties changed with zero layout or paint mutations.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame performance, direct-draw, fallback, and pixel-hash telemetry.
    pub fn render_frame_composite_aware(
        &mut self,
        tree: &SceneTree,
        params: &FrameRenderParams,
        composite_only: bool,
    ) -> Result<FrameStats, PlatformError> {
        if let Some(skipped) = self.prepare_frame_surface_and_skip(params) {
            return Ok(skipped);
        }
        let viewport: Size = params.get_viewport();
        let scale: f32 = sanitize_render_scale(params.get_scale_factor());
        let clear_color: Color = params.get_clear_color();
        let layout_stats: LayoutStats = params.get_layout_stats();
        let layout_changed: bool = layout_stats.get_nodes_computed() > 0;
        let took_composite_fast_path: bool = composite_only && !layout_changed;
        {
            let Self {
                active_backend,
                active_platform,
                active_backend_impl,
                paint_pass,
                paint_fragment_cache,
                display_list,
                frame_index,
                composite_fast_path_frames,
                ..
            } = self;
            let _: &PaintPass = paint_pass;
            if took_composite_fast_path {
                *composite_fast_path_frames = composite_fast_path_frames.saturating_add(1);
            }
            let direct_scene_ok: bool = matches!(
                active_backend_impl,
                ActiveRenderBackend::Hardware(hw) if !hw.get_enable_readback()
            ) && active_platform
                .supports_direct_gpu_scene_pass(*active_backend);
            display_list.set_direct_gpu_scene_enabled(direct_scene_ok);
            {
                let DisplayList { gpu_scene_pass, .. } = display_list;
                recycle_gpu_scene_pass(gpu_scene_pass.take());
            }
            let use_native_metrics: bool = match active_backend_impl {
                ActiveRenderBackend::Software(sw) => {
                    !sw.get_font_provider().get_deterministic_only()
                }
                ActiveRenderBackend::Hybrid(hyb) => !hyb
                    .get_software()
                    .get_font_provider()
                    .get_deterministic_only(),
                ActiveRenderBackend::Hardware(hw) => !hw
                    .get_readback()
                    .get_font_provider()
                    .get_deterministic_only(),
            };
            with_native_text_metrics(use_native_metrics, scale, || {
                PaintPass::build_retained(
                    tree,
                    viewport,
                    scale,
                    clear_color,
                    layout_changed,
                    display_list,
                    paint_fragment_cache,
                );
            });
            if *frame_index == 0 && tree.has_scroll_nodes() {
                display_list.prewarm_scroll_string_pool(24);
            }
        }
        self.execute_current_display_list(params, took_composite_fast_path)
    }

    /// Compiles `tree` directly into the renderer's retained `DisplayList` without executing GPU or CPU pixel rasterization (used by Full-App `guest-wasm` modules emitting wire `DisplayList` frames).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `Size` - Logical viewport dimensions.
    /// - `f32` - Active DPI scale factor.
    /// - `Color` - Surface clear color.
    /// - `bool` - Whether layout bounds changed on this frame.
    ///
    /// # Returns
    ///
    /// - `&DisplayList` - Compiled backend-agnostic draw command stream.
    pub fn build_display_list_only(
        &mut self,
        tree: &SceneTree,
        viewport: Size,
        scale_factor: f32,
        clear_color: Color,
        layout_changed: bool,
    ) -> &DisplayList {
        let scale: f32 = sanitize_render_scale(scale_factor);
        let Self {
            active_backend_impl,
            paint_pass,
            paint_fragment_cache,
            display_list,
            frame_index,
            ..
        } = self;
        let _: &PaintPass = paint_pass;
        display_list.set_direct_gpu_scene_enabled(false);
        {
            let DisplayList { gpu_scene_pass, .. } = display_list;
            recycle_gpu_scene_pass(gpu_scene_pass.take());
        }
        let use_native_metrics: bool = match active_backend_impl {
            ActiveRenderBackend::Software(sw) => !sw.get_font_provider().get_deterministic_only(),
            ActiveRenderBackend::Hybrid(hyb) => !hyb
                .get_software()
                .get_font_provider()
                .get_deterministic_only(),
            ActiveRenderBackend::Hardware(hw) => !hw
                .get_readback()
                .get_font_provider()
                .get_deterministic_only(),
        };
        with_native_text_metrics(use_native_metrics, scale, || {
            PaintPass::build_retained(
                tree,
                viewport,
                scale,
                clear_color,
                layout_changed,
                display_list,
                paint_fragment_cache,
            );
        });
        if *frame_index == 0 && tree.has_scroll_nodes() {
            display_list.prewarm_scroll_string_pool(24);
        }
        *frame_index = frame_index.saturating_add(1);
        display_list
    }

    /// Renders an externally supplied `DisplayList` (such as a decoded Full-App WASM guest frame) directly through the active native GPU/Hybrid/Software backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `&DisplayList` - Pre-built backend-agnostic draw command stream.
    /// - `&FrameRenderParams` - Viewport, DPI, clear color, layout stats, and damage bundle.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame performance, direct-draw, fallback, and pixel-hash telemetry.
    pub fn render_display_list(
        &mut self,
        incoming: &DisplayList,
        params: &FrameRenderParams,
    ) -> Result<FrameStats, PlatformError> {
        {
            let Self { display_list, .. } = self;
            display_list.reset(incoming.get_viewport(), incoming.get_scale_factor());
            display_list.set_portal_split_index(incoming.get_portal_split_index());
            display_list.set_direct_gpu_scene_enabled(incoming.get_direct_gpu_scene_enabled());
            for cmd in incoming.get_commands().iter() {
                display_list.push(cmd.clone());
            }
        }
        self.render_current_display_list(params)
    }

    /// Renders the renderer's already-populated internal `display_list` directly through the active native GPU/Hybrid/Software backend with zero extra `DisplayList` cloning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `&FrameRenderParams` - Viewport, DPI, clear color, layout stats, and damage bundle.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame performance, direct-draw, fallback, and pixel-hash telemetry.
    pub fn render_current_display_list(
        &mut self,
        params: &FrameRenderParams,
    ) -> Result<FrameStats, PlatformError> {
        if let Some(skipped) = self.prepare_frame_surface_and_skip(params) {
            return Ok(skipped);
        }
        self.execute_current_display_list(params, false)
    }

    /// Updates physical surface dimensions, invalidates DPI/AA-sensitive caches when changed, and returns `Some(FrameStats)` when an empty-damage frame can be skipped.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `&FrameRenderParams` - Viewport, DPI, clear color, layout stats, and damage bundle.
    ///
    /// # Returns
    ///
    /// - `Option<FrameStats>` - Skipped-frame telemetry when no work is required, or `None` to proceed with rendering.
    fn prepare_frame_surface_and_skip(&mut self, params: &FrameRenderParams) -> Option<FrameStats> {
        let viewport: Size = params.get_viewport();
        let scale: f32 = sanitize_render_scale(params.get_scale_factor());
        let layout_stats: LayoutStats = params.get_layout_stats();
        let damage: DamageRegion = params.get_damage();
        let explicit_phys: Option<(u32, u32)> =
            if params.get_physical_width() > 0 && params.get_physical_height() > 0 {
                Some((params.get_physical_width(), params.get_physical_height()))
            } else {
                None
            };
        let (phys_w, phys_h): (u32, u32) = sanitize_physical_dims(explicit_phys, viewport, scale);
        let phys_dims: (u32, u32) = (phys_w, phys_h);
        let scale_bits: u32 = scale.to_bits();
        let Self {
            config,
            active_mode,
            active_backend,
            active_backend_impl,
            fallback_software,
            font_service,
            surface_width,
            surface_height,
            frame_index,
            last_hashed_mode,
            last_hashed_dims,
            last_stats,
            adaptive_router,
            last_adaptive_metrics,
            last_scale_bits,
            last_aa_mode,
            ..
        } = self;
        *surface_width = phys_w;
        *surface_height = phys_h;
        let aa_mode: AntialiasingMode = config.get_antialiasing();
        if *last_scale_bits != scale_bits || *last_aa_mode != Some(aa_mode) {
            let _: bool = font_service
                .get_mut_glyph_atlas()
                .invalidate_for_render_params(scale, aa_mode, 0);
            match active_backend_impl {
                ActiveRenderBackend::Software(sw) => {
                    if sw
                        .get_mut_glyph_atlas()
                        .invalidate_for_render_params(scale, aa_mode, 0)
                    {
                        sw.invalidate_resize_caches();
                    }
                }
                ActiveRenderBackend::Hybrid(hy) => {
                    if hy
                        .get_mut_software()
                        .get_mut_glyph_atlas()
                        .invalidate_for_render_params(scale, aa_mode, 0)
                    {
                        hy.get_mut_software().invalidate_resize_caches();
                    }
                    hy.get_mut_gpu_glyph_atlas().reset_shelves();
                }
                ActiveRenderBackend::Hardware(hw) => {
                    if hw
                        .get_mut_readback()
                        .get_mut_glyph_atlas()
                        .invalidate_for_render_params(scale, aa_mode, 0)
                    {
                        hw.get_mut_readback().invalidate_resize_caches();
                    }
                    hw.get_mut_gpu_glyph_atlas().reset_shelves();
                    hw.invalidate_gpu_surface_resources();
                }
            }
            if let Some(fb_sw) = fallback_software.as_mut()
                && fb_sw
                    .get_mut_glyph_atlas()
                    .invalidate_for_render_params(scale, aa_mode, 0)
            {
                fb_sw.invalidate_resize_caches();
            }
            *last_scale_bits = scale_bits;
            *last_aa_mode = Some(aa_mode);
        }
        let mode: RenderMode = *active_mode;
        let backend: GraphicsBackend = *active_backend;
        let hash_reusable: bool = *last_hashed_mode == Some(mode) && *last_hashed_dims == phys_dims;
        if !damage.get_full_damage() && damage.bounds_rect().is_none() && hash_reusable {
            *frame_index = frame_index.wrapping_add(1);
            let stats: FrameStats = FrameStats {
                frame_index: *frame_index,
                active_mode: mode,
                active_backend: backend,
                layout_nodes: layout_stats.get_nodes_computed(),
                layout_skipped: layout_stats.get_subtrees_skipped(),
                draw_commands: 0,
                draw_batches: 0,
                pixels_shaded: 0,
                frame_hash: last_stats.get_frame_hash(),
                composite_only: false,
                gpu_direct_draw: false,
                cpu_rgba_upload_bytes: 0,
                submit_outcome: FrameSubmitOutcome::SkippedNoDamage,
                wait_in_flight: false,
            };
            *last_stats = stats;
            let hz: f64 = adaptive_router.get_display_mode_hz();
            let mut skipped_metrics: AdaptiveFrameMetrics = AdaptiveFrameMetrics::with_context(
                ObservableMetric::Measured(hz),
                PresentTimingSource::Unobservable,
                adaptive_router.snapshot(),
            );
            skipped_metrics.set_present_outcome(SurfacePresentOutcome::SkippedUnchanged);
            skipped_metrics.set_upload_strategy(UploadStrategy::None);
            skipped_metrics.set_texture_upload_bytes(0);
            skipped_metrics.set_cpu_mirror_active(false);
            *last_adaptive_metrics = skipped_metrics;
            return Some(stats);
        }
        None
    }

    /// Executes the populated internal `display_list` across the active Software, Hybrid, or Hardware backend and updates frame telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `&FrameRenderParams` - Viewport, DPI, clear color, layout stats, and damage bundle.
    /// - `bool` - Whether the current frame took the composite-only fast path.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame performance, direct-draw, fallback, and pixel-hash telemetry.
    fn execute_current_display_list(
        &mut self,
        params: &FrameRenderParams,
        took_composite_fast_path: bool,
    ) -> Result<FrameStats, PlatformError> {
        let viewport: Size = params.get_viewport();
        let scale: f32 = sanitize_render_scale(params.get_scale_factor());
        let layout_stats: LayoutStats = params.get_layout_stats();
        let damage: DamageRegion = params.get_damage();
        let explicit_phys: Option<(u32, u32)> =
            if params.get_physical_width() > 0 && params.get_physical_height() > 0 {
                Some((params.get_physical_width(), params.get_physical_height()))
            } else {
                None
            };
        let (phys_w, phys_h): (u32, u32) = sanitize_physical_dims(explicit_phys, viewport, scale);
        let phys_dims: (u32, u32) = (phys_w, phys_h);
        let Self {
            config,
            active_mode,
            active_backend,
            active_backend_impl,
            fallback_software,
            font_service,
            display_list,
            frame_index,
            compute_pixel_hash,
            telemetry_enabled,
            last_hashed_mode,
            last_hashed_dims,
            last_stats,
            fallback_policy,
            cpu_fallback_frames,
            adaptive_router,
            last_adaptive_metrics,
            execution_router,
            ..
        } = self;
        let mode: RenderMode = *active_mode;
        let backend: GraphicsBackend = *active_backend;
        let do_pixel_hash: bool = *compute_pixel_hash;
        let hash_reusable: bool = *last_hashed_mode == Some(mode) && *last_hashed_dims == phys_dims;
        let cmd_count: usize = display_list.len();
        let mut gpu_direct_draw: bool = false;
        let cpu_mirror_active: bool;
        let upload_strategy: UploadStrategy;
        let cpu_rgba_upload_bytes: usize;
        let mut effective_mode: RenderMode = mode;
        let mut effective_backend: GraphicsBackend = backend;
        let (batches, pixels, hash): (usize, usize, u64) = match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => {
                let (blue_val, point_val): (usize, usize) =
                    stroke_width.render_with_physical_size(display_list, damage, Some(phys_dims));
                cpu_mirror_active = true;
                upload_strategy = UploadStrategy::FullFrame;
                cpu_rgba_upload_bytes = (phys_w as usize)
                    .saturating_mul(phys_h as usize)
                    .saturating_mul(4);
                let height_val: u64 = if point_val == 0 && hash_reusable {
                    last_stats.get_frame_hash()
                } else if do_pixel_hash {
                    stroke_width.incremental_framebuffer_hash()
                } else {
                    display_list.fast_hash()
                };
                (blue_val, point_val, height_val)
            }
            ActiveRenderBackend::Hybrid(hy) => {
                let (byte_val, palette_val): (usize, usize) =
                    hy.render_with_physical_size(display_list, damage, Some(phys_dims))?;
                cpu_rgba_upload_bytes = hy.get_last_cpu_upload_bytes();
                let sparse_active: bool = hy.get_last_cpu_tile_count() > 0;
                cpu_mirror_active = sparse_active;
                upload_strategy = if sparse_active {
                    UploadStrategy::MultiRect
                } else {
                    UploadStrategy::DirectGpu
                };
                let span_height: u64 = if palette_val == 0 && hash_reusable {
                    last_stats.get_frame_hash()
                } else if do_pixel_hash && sparse_active {
                    hy.get_mut_software().incremental_framebuffer_hash()
                } else {
                    display_list.fast_hash()
                };
                (byte_val, palette_val, span_height)
            }
            ActiveRenderBackend::Hardware(hw) => {
                match hw.render_with_physical_size(display_list, damage, Some(phys_dims)) {
                    Ok((bounds_val, pixel_slice)) => {
                        if hw.get_has_unsupported_effect() {
                            let _: FallbackAction = fallback_policy.evaluate_trigger(
                                FallbackTrigger::MissingGpuEffectPath { isolatable: false },
                                0,
                            );
                            *cpu_fallback_frames = cpu_fallback_frames.saturating_add(1);
                            let source_width: &mut SoftwareRenderer =
                                Self::ensure_fallback_software(
                                    fallback_software,
                                    font_service,
                                    (*config, phys_w, phys_h, *telemetry_enabled),
                                );
                            let fb_damage: DamageRegion = if *last_hashed_mode
                                == Some(RenderMode::Software)
                                && *last_hashed_dims == phys_dims
                            {
                                damage
                            } else {
                                DamageRegion::full()
                            };
                            let (sb, sp): (usize, usize) = source_width.render_with_physical_size(
                                display_list,
                                fb_damage,
                                Some(phys_dims),
                            );
                            effective_mode = RenderMode::Software;
                            effective_backend = GraphicsBackend::SoftwareCpu;
                            cpu_mirror_active = true;
                            upload_strategy = UploadStrategy::FullFrame;
                            cpu_rgba_upload_bytes = (phys_w as usize)
                                .saturating_mul(phys_h as usize)
                                .saturating_mul(4);
                            let half_extent: u64 = if do_pixel_hash {
                                source_width.incremental_framebuffer_hash()
                            } else {
                                display_list.fast_hash()
                            };
                            (sb, sp, half_extent)
                        } else {
                            gpu_direct_draw = !hw.get_enable_readback();
                            cpu_mirror_active = hw.get_enable_readback();
                            upload_strategy = if gpu_direct_draw {
                                UploadStrategy::DirectGpu
                            } else {
                                UploadStrategy::FullFrame
                            };
                            cpu_rgba_upload_bytes = hw.get_last_cpu_rgba_upload_bytes();
                            let height_val_primary: u64 = if pixel_slice == 0 && hash_reusable {
                                last_stats.get_frame_hash()
                            } else if hw.get_enable_readback() {
                                if do_pixel_hash {
                                    hw.get_mut_readback().incremental_framebuffer_hash()
                                } else {
                                    display_list.fast_hash()
                                }
                            } else {
                                hw.batch_hash()
                            };
                            (bounds_val, pixel_slice, height_val_primary)
                        }
                    }
                    Err(_) => {
                        let _: FallbackAction =
                            fallback_policy.evaluate_trigger(FallbackTrigger::DeviceLost, 0);
                        let _: AdaptiveDecision =
                            adaptive_router.handle_fault(FaultEventKind::DeviceLost, true, 0);
                        *cpu_fallback_frames = cpu_fallback_frames.saturating_add(1);
                        let span_width: &mut SoftwareRenderer = Self::ensure_fallback_software(
                            fallback_software,
                            font_service,
                            (*config, phys_w, phys_h, *telemetry_enabled),
                        );
                        let fb_damage: DamageRegion = if *last_hashed_mode
                            == Some(RenderMode::Software)
                            && *last_hashed_dims == phys_dims
                        {
                            damage
                        } else {
                            DamageRegion::full()
                        };
                        let (sb, sp): (usize, usize) = span_width.render_with_physical_size(
                            display_list,
                            fb_damage,
                            Some(phys_dims),
                        );
                        effective_mode = RenderMode::Software;
                        effective_backend = GraphicsBackend::SoftwareCpu;
                        cpu_mirror_active = true;
                        upload_strategy = UploadStrategy::FullFrame;
                        cpu_rgba_upload_bytes = (phys_w as usize)
                            .saturating_mul(phys_h as usize)
                            .saturating_mul(4);
                        let height_val_secondary: u64 = if do_pixel_hash {
                            span_width.incremental_framebuffer_hash()
                        } else {
                            display_list.fast_hash()
                        };
                        (sb, sp, height_val_secondary)
                    }
                }
            }
        };
        *last_hashed_mode = Some(effective_mode);
        *last_hashed_dims = phys_dims;
        *frame_index = frame_index.wrapping_add(1);
        let stats: FrameStats = FrameStats {
            frame_index: *frame_index,
            active_mode: effective_mode,
            active_backend: effective_backend,
            layout_nodes: layout_stats.get_nodes_computed(),
            layout_skipped: layout_stats.get_subtrees_skipped(),
            draw_commands: cmd_count,
            draw_batches: batches,
            pixels_shaded: pixels,
            frame_hash: hash,
            composite_only: took_composite_fast_path,
            gpu_direct_draw,
            cpu_rgba_upload_bytes,
            submit_outcome: FrameSubmitOutcome::Submitted,
            wait_in_flight: false,
        };
        *last_stats = stats;
        let hz: f64 = adaptive_router.get_display_mode_hz();
        let mut frame_metrics: AdaptiveFrameMetrics = AdaptiveFrameMetrics::with_context(
            ObservableMetric::Measured(hz),
            PresentTimingSource::SubmissionProxy,
            adaptive_router.snapshot(),
        );
        frame_metrics.set_frame_callback_count(*frame_index);
        frame_metrics.set_present_outcome(SurfacePresentOutcome::Submitted);
        frame_metrics.set_cpu_mirror_active(cpu_mirror_active);
        frame_metrics.set_texture_upload_bytes(cpu_rgba_upload_bytes as u64);
        frame_metrics.set_upload_strategy(upload_strategy);
        *last_adaptive_metrics = frame_metrics;
        let exec_workload: ExecutionWorkloadFeatures = ExecutionWorkloadFeatures {
            dirty_nodes: layout_stats.get_nodes_computed(),
            visible_nodes: cmd_count,
            tree_depth: 4,
            gpu_eligible_nodes: if gpu_direct_draw { cmd_count } else { 0 },
            cpu_chrome_nodes: if gpu_direct_draw { 0 } else { cmd_count },
            dirty_upload_bytes: cmd_count.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES),
            wrapping_text_ratio: 0.0,
            worker_threads: 1,
            gpu_compute_available: gpu_direct_draw,
            thermal_throttled: false,
        };
        let _: ExecutionRouterDecision = execution_router.evaluate(exec_workload, *frame_index);
        execution_router.observe_frame(
            0.0,
            last_gpu_compute_ns(),
            last_gpu_render_ns(),
            exec_workload,
            false,
            *frame_index,
        );
        Ok(stats)
    }

    /// Executes `callback` with a borrowed `GpuFrameSubmission` built via O(1) pointer swaps, eliminating per-frame `GpuBatch`, `DirectGpuScenePass`, and multi-MB atlas `Vec<u8>` clones while restoring all buffers intact immediately after presentation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `Color` - Surface clear color for the active frame.
    /// - `F` - Synchronous presentation closure borrowing `&GpuFrameSubmission`.
    ///
    /// # Returns
    ///
    /// - `Option<R>` - Presentation callback result when hardware or hybrid batches are ready.
    pub fn with_direct_gpu_submission<R, F>(&mut self, clear_color: Color, callback: F) -> Option<R>
    where
        F: FnOnce(&GpuFrameSubmission) -> R,
    {
        let width: u32 = self.get_surface_width().max(1);
        let height: u32 = self.get_surface_height().max(1);
        let scale_factor: f32 = self.get_display_list().get_scale_factor().clamp(0.25, 16.0);
        let Self {
            active_backend_impl,
            display_list,
            direct_submission_scratch,
            direct_batch_tail_pool,
            ..
        } = self;
        let DisplayList { gpu_scene_pass, .. } = display_list;
        match active_backend_impl {
            ActiveRenderBackend::Hardware(hw) => {
                let active_len: usize = hw.get_active_batches().min(hw.get_batches().len());
                direct_batch_tail_pool.clear();
                direct_batch_tail_pool.extend(hw.get_mut_batches().drain(active_len..));
                swap(&mut direct_submission_scratch.batches, hw.get_mut_batches());
                swap(
                    &mut direct_submission_scratch.blur_passes,
                    hw.get_mut_blur_passes(),
                );
                direct_submission_scratch.width = width;
                direct_submission_scratch.height = height;
                direct_submission_scratch.scale_factor = scale_factor;
                direct_submission_scratch.clear_color = clear_color;
                direct_submission_scratch.external_texture_handle =
                    hw.get_driver().get_external_texture_handle();
                direct_submission_scratch.gpu_scene_pass = gpu_scene_pass.take();
                Self::attach_glyph_atlas_payload(
                    direct_submission_scratch,
                    hw.get_mut_gpu_glyph_atlas(),
                    true,
                );
                Self::attach_image_atlas_payload(
                    direct_submission_scratch,
                    hw.get_mut_gpu_image_atlas(),
                    true,
                );
                let outcome: R = callback(direct_submission_scratch);
                if let Some(upload) = direct_submission_scratch.glyph_atlas_r8.take() {
                    hw.get_mut_gpu_glyph_atlas().set_pixels(upload.pixels);
                }
                direct_submission_scratch.glyph_dirty_rects.clear();
                if let Some(upload) = direct_submission_scratch.image_atlas_rgba8.take() {
                    hw.get_mut_gpu_image_atlas().set_pixels(upload.pixels);
                }
                direct_submission_scratch.image_dirty_rects.clear();
                *gpu_scene_pass = direct_submission_scratch.gpu_scene_pass.take();
                swap(
                    &mut direct_submission_scratch.blur_passes,
                    hw.get_mut_blur_passes(),
                );
                swap(&mut direct_submission_scratch.batches, hw.get_mut_batches());
                hw.get_mut_batches().append(direct_batch_tail_pool);
                Some(outcome)
            }
            ActiveRenderBackend::Hybrid(hy) => {
                swap(
                    &mut direct_submission_scratch.batches,
                    hy.get_mut_last_batches(),
                );
                direct_submission_scratch.blur_passes.clear();
                direct_submission_scratch.width = width;
                direct_submission_scratch.height = height;
                direct_submission_scratch.scale_factor = scale_factor;
                direct_submission_scratch.clear_color = clear_color;
                direct_submission_scratch.external_texture_handle =
                    hy.get_driver().get_external_texture_handle();
                direct_submission_scratch.gpu_scene_pass = gpu_scene_pass.take();
                Self::attach_glyph_atlas_payload(
                    direct_submission_scratch,
                    hy.get_mut_gpu_glyph_atlas(),
                    true,
                );
                Self::attach_image_atlas_payload(
                    direct_submission_scratch,
                    hy.get_mut_gpu_image_atlas(),
                    true,
                );
                let outcome: R = callback(direct_submission_scratch);
                if let Some(upload) = direct_submission_scratch.glyph_atlas_r8.take() {
                    hy.get_mut_gpu_glyph_atlas().set_pixels(upload.pixels);
                }
                direct_submission_scratch.glyph_dirty_rects.clear();
                if let Some(upload) = direct_submission_scratch.image_atlas_rgba8.take() {
                    hy.get_mut_gpu_image_atlas().set_pixels(upload.pixels);
                }
                direct_submission_scratch.image_dirty_rects.clear();
                *gpu_scene_pass = direct_submission_scratch.gpu_scene_pass.take();
                swap(
                    &mut direct_submission_scratch.batches,
                    hy.get_mut_last_batches(),
                );
                Some(outcome)
            }
            ActiveRenderBackend::Software(_) => None,
        }
    }

    /// Builds a direct-GPU `GpuFrameSubmission` payload from the active `HardwareRenderer` or `HybridRenderer` for `PlatformBackend::present_gpu_frame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `Color` - Surface clear color for the active frame.
    ///
    /// # Returns
    ///
    /// - `Option<GpuFrameSubmission>` - Direct-GPU frame submission when hardware or hybrid batches are ready.
    #[must_use]
    pub fn build_direct_gpu_submission(
        &mut self,
        clear_color: Color,
    ) -> Option<GpuFrameSubmission> {
        let width: u32 = self.get_surface_width().max(1);
        let height: u32 = self.get_surface_height().max(1);
        let scale_factor: f32 = self.get_display_list().get_scale_factor().clamp(0.25, 16.0);
        let gpu_scene_pass: Option<DirectGpuScenePass> =
            self.get_display_list().gpu_scene_pass_clone();
        let Self {
            active_backend_impl,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Hardware(hw) => {
                let batches: Vec<GpuBatch> = hw.active_batches_slice().to_vec();
                let blur_passes: Vec<GpuBackdropBlurPass> = hw.get_blur_passes().clone();
                let external_tex: usize = hw.get_driver().get_external_texture_handle();
                let mut submission: GpuFrameSubmission = GpuFrameSubmission {
                    width,
                    height,
                    scale_factor,
                    clear_color,
                    batches,
                    blur_passes,
                    external_texture_handle: external_tex,
                    gpu_scene_pass,
                    glyph_atlas_r8: None,
                    glyph_dirty_rects: Vec::new(),
                    image_atlas_rgba8: None,
                    image_dirty_rects: Vec::new(),
                };
                Self::attach_glyph_atlas_payload(
                    &mut submission,
                    hw.get_mut_gpu_glyph_atlas(),
                    false,
                );
                Self::attach_image_atlas_payload(
                    &mut submission,
                    hw.get_mut_gpu_image_atlas(),
                    false,
                );
                Some(submission)
            }
            ActiveRenderBackend::Hybrid(hy) => {
                let batches: Vec<GpuBatch> = hy.get_last_batches().clone();
                let external_tex: usize = hy.get_driver().get_external_texture_handle();
                let mut submission: GpuFrameSubmission = GpuFrameSubmission {
                    width,
                    height,
                    scale_factor,
                    clear_color,
                    batches,
                    blur_passes: Vec::new(),
                    external_texture_handle: external_tex,
                    gpu_scene_pass,
                    glyph_atlas_r8: None,
                    glyph_dirty_rects: Vec::new(),
                    image_atlas_rgba8: None,
                    image_dirty_rects: Vec::new(),
                };
                Self::attach_glyph_atlas_payload(
                    &mut submission,
                    hy.get_mut_gpu_glyph_atlas(),
                    false,
                );
                Self::attach_image_atlas_payload(
                    &mut submission,
                    hy.get_mut_gpu_image_atlas(),
                    false,
                );
                Some(submission)
            }
            ActiveRenderBackend::Software(_) => None,
        }
    }

    /// Populates `submission`'s dirty R8 glyph atlas upload payload by moving or cloning pixel storage.
    ///
    /// # Arguments
    ///
    /// - `&mut GpuFrameSubmission` - Destination direct-GPU submission.
    /// - `&mut IncrementalGpuGlyphAtlas` - Source incremental glyph atlas.
    /// - `bool` - Moves pixel buffer without cloning when `true`; clones when `false`.
    fn attach_glyph_atlas_payload(
        submission: &mut GpuFrameSubmission,
        atlas: &mut IncrementalGpuGlyphAtlas,
        take_pixels: bool,
    ) {
        let mut dirty_rects: Vec<PixelDirtyRect> = atlas.take_submission_dirty_rects();
        dirty_rects.retain(|rect: &PixelDirtyRect| rect.get_width() > 0 && rect.get_height() > 0);
        if dirty_rects.is_empty() {
            submission.set_glyph_atlas_payload(None, Vec::new());
            return;
        }
        let width: u32 = atlas.get_width();
        let height: u32 = atlas.get_height();
        let revision: u64 = atlas.get_synced_revision();
        let pixels: Vec<u8> = if take_pixels {
            take(atlas.get_mut_pixels())
        } else {
            atlas.get_pixels().clone()
        };
        submission.set_glyph_atlas_payload(
            Some(DirectGpuAtlasUpload {
                width,
                height,
                revision,
                pixels,
            }),
            dirty_rects,
        );
    }

    /// Populates `submission`'s dirty RGBA8 image atlas upload payload by moving or cloning pixel storage.
    ///
    /// # Arguments
    ///
    /// - `&mut GpuFrameSubmission` - Destination direct-GPU submission.
    /// - `&mut IncrementalGpuImageAtlas` - Source incremental image atlas.
    /// - `bool` - Moves pixel buffer without cloning when `true`; clones when `false`.
    fn attach_image_atlas_payload(
        submission: &mut GpuFrameSubmission,
        atlas: &mut IncrementalGpuImageAtlas,
        take_pixels: bool,
    ) {
        let mut dirty_rects: Vec<PixelDirtyRect> = atlas.take_submission_dirty_rects();
        dirty_rects.retain(|rect: &PixelDirtyRect| rect.get_width() > 0 && rect.get_height() > 0);
        if dirty_rects.is_empty() {
            submission.set_image_atlas_payload(None, Vec::new());
            return;
        }
        let width: u32 = atlas.get_width();
        let height: u32 = atlas.get_height();
        let revision: u64 = atlas.get_revision();
        let pixels: Vec<u8> = if take_pixels {
            take(atlas.get_mut_pixels())
        } else {
            atlas.get_pixels().clone()
        };
        submission.set_image_atlas_payload(
            Some(DirectGpuAtlasUpload {
                width,
                height,
                revision,
                pixels,
            }),
            dirty_rects,
        );
    }

    /// Handles a GPU presentation `DeviceLost` or `SurfaceError` by invoking `FallbackPolicyEngine`, `AdaptiveExecutionRouter` fault failover, and rendering a non-degrading CPU software fallback framebuffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer reference.
    /// - `DamageRegion` - Frame damage region for software fallback recovery.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the CPU software fallback framebuffer is ready for immediate presentation.
    pub fn recover_gpu_present_fault(&mut self, damage: DamageRegion) -> bool {
        self.invalidate_gpu_surface_resources();
        let phys_w: u32 = self.get_surface_width().max(1);
        let phys_h: u32 = self.get_surface_height().max(1);
        let Self {
            config,
            fallback_software,
            font_service,
            display_list,
            telemetry_enabled,
            fallback_policy,
            cpu_fallback_frames,
            adaptive_router,
            execution_router,
            frame_index,
            last_stats,
            ..
        } = self;
        let _: FallbackAction = fallback_policy.evaluate_trigger(FallbackTrigger::DeviceLost, 0);
        let _: AdaptiveDecision = adaptive_router.handle_fault(FaultEventKind::DeviceLost, true, 0);
        let _: ExecutionLane = execution_router.trigger_gpu_fault_failover(1, *frame_index);
        *cpu_fallback_frames = cpu_fallback_frames.saturating_add(1);
        let sw: &mut SoftwareRenderer = Self::ensure_fallback_software(
            fallback_software,
            font_service,
            (*config, phys_w, phys_h, *telemetry_enabled),
        );
        let _: (usize, usize) =
            sw.render_with_physical_size(display_list, damage, Some((phys_w, phys_h)));
        last_stats.set_active_mode(RenderMode::Software);
        last_stats.set_gpu_direct_draw(false);
        true
    }

    /// Renders `tree` using a compact `FrameRenderParams` descriptor and returns `FrameStats`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `&FrameRenderParams` - Viewport, DPI, clear color, layout stats, and damage bundle.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, PlatformError>` - Frame performance and pixel-hash telemetry.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn render_with(
        &mut self,
        tree: &SceneTree,
        params: &FrameRenderParams,
    ) -> Result<FrameStats, PlatformError> {
        self.render_frame_composite_aware(tree, params, false)
    }

    /// Advances the frame counter for an undamaged idle frame without rasterizing or hashing pixels and drops worker spin to `0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer.
    ///
    /// # Returns
    ///
    /// - `FrameStats` - Lightweight telemetry preserving the last rendered `frame_hash` with zero shaded pixels.
    pub fn record_skipped_frame(&mut self) -> FrameStats {
        self.set_high_frequency_active(false);
        let next_idx: u64 = self.get_frame_index().wrapping_add(1);
        self.set_frame_index(next_idx);
        let mut stats: FrameStats = self.get_last_stats();
        stats.set_frame_index(next_idx);
        stats.set_layout_nodes(0);
        stats.set_draw_commands(0);
        stats.set_draw_batches(0);
        stats.set_pixels_shaded(0);
        stats.set_composite_only(false);
        stats.set_gpu_direct_draw(false);
        stats.set_cpu_rgba_upload_bytes(0);
        stats.record_present_outcome(PresentOutcome::SkippedNoDamage);
        self.set_last_stats(stats);
        stats
    }

    /// Returns cumulative cross-frame `PaintFragmentCache` telemetry `(whole_list_hits, fragment_hits, fragment_misses, fragment_evictions)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, u64, u64)` - Tuple of whole-list hits, fragment hits, misses, and evictions.
    #[must_use]
    pub fn paint_fragment_cache_stats(&self) -> (u64, u64, u64, u64) {
        self.get_paint_fragment_cache().stats()
    }

    /// Returns a reference to the latest CPU-accessible `Framebuffer` for software/hybrid/readback presentation (`None` when GPU direct-draw is active with 0 CPU FB bytes).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Renderer reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Framebuffer>` - Active RGBA8 framebuffer if resident in host memory.
    #[must_use]
    pub fn framebuffer(&self) -> Option<&Framebuffer> {
        let Self {
            active_backend_impl,
            fallback_software,
            last_stats,
            ..
        } = self;
        match active_backend_impl {
            ActiveRenderBackend::Software(stroke_width) => stroke_width.framebuffer_opt(),
            ActiveRenderBackend::Hybrid(hy) => hy.get_software().framebuffer_opt(),
            ActiveRenderBackend::Hardware(hw) => {
                if last_stats.get_active_mode() == RenderMode::Software {
                    fallback_software
                        .as_deref()
                        .and_then(SoftwareRenderer::framebuffer_opt)
                } else if hw.get_enable_readback() {
                    hw.get_readback().framebuffer_opt()
                } else {
                    None
                }
            }
        }
    }

    /// Trims regeneratable glyph atlas, text shaping, paint fragment, and fallback framebuffer caches under OS memory pressure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable renderer facade.
    /// - `MemoryPressure` - OS memory pressure severity (`Normal`, `Warning`, or `Critical`).
    ///
    /// # Returns
    ///
    /// - `(u64, usize, bool)` - `(glyph_evictions, shaping_entries_cleared, fragment_cache_cleared)`.
    pub fn trim_caches(&mut self, pressure: MemoryPressure) -> (u64, usize, bool) {
        if pressure == MemoryPressure::Normal {
            return (0, 0, false);
        }
        let Self {
            font_service,
            paint_fragment_cache,
            fallback_software,
            ..
        } = self;
        let glyph_delta: u64 = {
            let glyph_atlas: &mut GlyphAtlas = font_service.get_mut_glyph_atlas();
            match pressure {
                MemoryPressure::Normal => 0,
                MemoryPressure::Warning => {
                    let before_ev: u64 = glyph_atlas.get_evictions();
                    let orig_budget: usize = glyph_atlas.get_budget_bytes();
                    let effective_budget: usize = if orig_budget == 0 {
                        GLYPH_ATLAS_DEFAULT_BUDGET_BYTES
                    } else {
                        orig_budget
                    };
                    glyph_atlas.set_memory_budget(effective_budget / 2);
                    glyph_atlas.set_memory_budget(effective_budget);
                    glyph_atlas.get_evictions().saturating_sub(before_ev)
                }
                MemoryPressure::Critical => {
                    let resident: u64 = glyph_atlas.len() as u64;
                    glyph_atlas.clear();
                    resident
                }
            }
        };
        let shaping_cleared: usize = {
            let shaping_cache: &mut TextShapingCache = font_service.get_mut_text_shaping_cache();
            let shaping_before: usize = shaping_cache.total_entries();
            match pressure {
                MemoryPressure::Normal => 0,
                MemoryPressure::Warning => {
                    let orig_budget: usize = shaping_cache.get_budget_bytes();
                    shaping_cache.set_memory_budget(orig_budget / 2);
                    shaping_cache.set_memory_budget(orig_budget);
                    shaping_before.saturating_sub(shaping_cache.total_entries())
                }
                MemoryPressure::Critical => {
                    let next_rev: u64 = shaping_cache.get_font_chain_revision().wrapping_add(1);
                    let _: bool = shaping_cache.invalidate_font_chain(next_rev);
                    shaping_before.saturating_sub(shaping_cache.total_entries())
                }
            }
        };
        paint_fragment_cache.clear();
        if pressure == MemoryPressure::Critical {
            *fallback_software = None;
        }
        (glyph_delta, shaping_cleared, true)
    }
}
