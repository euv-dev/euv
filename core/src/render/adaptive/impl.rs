use super::*;

/// Wire-label and mode conversion helpers for `RenderBackendCandidate`.
impl RenderBackendCandidate {
    /// Returns the canonical snake_case wire label for this candidate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical candidate label.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::GpuDirect => CANDIDATE_LABEL_GPU_DIRECT,
            Self::GpuUpload => CANDIDATE_LABEL_GPU_UPLOAD,
            Self::Hybrid => CANDIDATE_LABEL_HYBRID,
            Self::Software => CANDIDATE_LABEL_SOFTWARE,
            Self::Terminal => CANDIDATE_LABEL_TERMINAL,
        }
    }

    /// Maps this adaptive candidate to the corresponding concrete `RenderMode`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate reference.
    ///
    /// # Returns
    ///
    /// - `RenderMode` - Concrete render mode.
    #[must_use]
    pub const fn to_render_mode(&self) -> RenderMode {
        match *self {
            Self::GpuDirect | Self::GpuUpload => RenderMode::Hardware,
            Self::Hybrid => RenderMode::Hybrid,
            Self::Software | Self::Terminal => RenderMode::Software,
        }
    }

    /// Returns `true` when this candidate executes direct GPU rendering with zero CPU mirror.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only for `GpuDirect`.
    #[must_use]
    pub const fn is_direct_gpu(&self) -> bool {
        matches!(*self, Self::GpuDirect)
    }
}

/// Wire-label helpers for `AdaptiveSwitchMode`.
impl AdaptiveSwitchMode {
    /// Returns the canonical snake_case wire label for this rollout switch mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Switch mode reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical switch mode label.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::RecommendOnly => SWITCH_MODE_RECOMMEND_ONLY,
            Self::AutoSwitch => SWITCH_MODE_AUTO_SWITCH,
        }
    }
}

/// Wire-label helpers for `FaultEventKind`.
impl FaultEventKind {
    /// Returns the canonical snake_case wire label for this fault kind.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Fault kind reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical fault label.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::DeviceLost => FAULT_LABEL_DEVICE_LOST,
            Self::SurfaceDestroyed => FAULT_LABEL_SURFACE_DESTROYED,
            Self::DriverSuspended => FAULT_LABEL_DRIVER_SUSPENDED,
            Self::ThermalThrottled => FAULT_LABEL_THERMAL_THROTTLED,
        }
    }
}

/// Default strict baseline requiring full visual equivalence across every quality invariant.
impl Default for VisualEquivalenceContract {
    /// Creates the canonical strict visual-equivalence contract with all invariants enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Strict visual-equivalence baseline.
    fn default() -> Self {
        Self::strict()
    }
}

/// Strict contract constructors and equivalence checks for `VisualEquivalenceContract`.
impl VisualEquivalenceContract {
    /// Creates a visual-equivalence contract where fonts, layout, color, AA, shadow, blur, visible tiles, and media quality are all invariant.
    ///
    /// # Returns
    ///
    /// - `Self` - Strict visual-equivalence contract.
    #[must_use]
    pub const fn strict() -> Self {
        Self {
            fonts_identical: true,
            layout_identical: true,
            color_identical: true,
            antialiasing_identical: true,
            shadows_identical: true,
            blur_identical: true,
            visible_tiles_identical: true,
            media_quality_identical: true,
        }
    }

    /// Validates that `candidate` satisfies every invariant required by `self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Required baseline contract.
    /// - `&Self` - Candidate visual contract.
    ///
    /// # Returns
    ///
    /// - `Result<(), VisualEquivalenceFailure>` - `Ok(())` when visually equivalent, or the first violated invariant.
    pub const fn check_equivalence(
        &self,
        candidate: &Self,
    ) -> Result<(), VisualEquivalenceFailure> {
        let Self {
            fonts_identical,
            layout_identical,
            color_identical,
            antialiasing_identical,
            shadows_identical,
            blur_identical,
            visible_tiles_identical,
            media_quality_identical,
        } = *self;
        if fonts_identical && !candidate.fonts_identical {
            return Err(VisualEquivalenceFailure::FontMismatch);
        }
        if layout_identical && !candidate.layout_identical {
            return Err(VisualEquivalenceFailure::LayoutMismatch);
        }
        if color_identical && !candidate.color_identical {
            return Err(VisualEquivalenceFailure::ColorSpaceMismatch);
        }
        if antialiasing_identical && !candidate.antialiasing_identical {
            return Err(VisualEquivalenceFailure::AntialiasingMismatch);
        }
        if shadows_identical && !candidate.shadows_identical {
            return Err(VisualEquivalenceFailure::ShadowMismatch);
        }
        if blur_identical && !candidate.blur_identical {
            return Err(VisualEquivalenceFailure::BackdropBlurMismatch);
        }
        if visible_tiles_identical && !candidate.visible_tiles_identical {
            return Err(VisualEquivalenceFailure::VisibleTileMismatch);
        }
        if media_quality_identical && !candidate.media_quality_identical {
            return Err(VisualEquivalenceFailure::MediaQualityMismatch);
        }
        Ok(())
    }

    /// Returns `true` when `candidate` satisfies all required visual invariants.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Required baseline contract.
    /// - `&Self` - Candidate visual contract.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when visually equivalent.
    #[must_use]
    pub const fn is_equivalent(&self, candidate: &Self) -> bool {
        self.check_equivalence(candidate).is_ok()
    }
}

/// Constructors and gate checks for `CandidateCapabilities`.
impl CandidateCapabilities {
    /// Creates a supported visually-equivalent candidate capability declaration.
    ///
    /// # Arguments
    ///
    /// - `RenderBackendCandidate` - Candidate kind.
    /// - `GraphicsBackend` - Underlying graphics backend.
    /// - `bool` - Whether warmup work must execute on UI/render thread.
    ///
    /// # Returns
    ///
    /// - `Self` - Verified visually-equivalent candidate capabilities.
    #[must_use]
    pub const fn supported_equivalent(
        candidate: RenderBackendCandidate,
        graphics_backend: GraphicsBackend,
        requires_ui_thread_warmup: bool,
    ) -> Self {
        Self {
            candidate,
            supported: true,
            visual_contract: VisualEquivalenceContract::strict(),
            requires_ui_thread_warmup,
            is_simulated_profile: false,
            direct_gpu_verified_on_device: matches!(candidate, RenderBackendCandidate::GpuDirect),
            graphics_backend,
        }
    }

    /// Evaluates whether this candidate passes platform support, device honesty, and visual-equivalence gates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate capability record.
    /// - `&VisualEquivalenceContract` - Required baseline contract.
    ///
    /// # Returns
    ///
    /// - `Result<(), VisualEquivalenceFailure>` - `Ok(())` when eligible, or exact disqualification reason.
    pub fn passes_gate(
        &self,
        baseline: &VisualEquivalenceContract,
    ) -> Result<(), VisualEquivalenceFailure> {
        if !self.get_supported() {
            return Err(VisualEquivalenceFailure::BackendUnsupported);
        }
        if self.get_candidate() == RenderBackendCandidate::GpuDirect
            && self.get_is_simulated_profile()
            && !self.get_direct_gpu_verified_on_device()
        {
            return Err(VisualEquivalenceFailure::UnverifiedSimulatedGpu);
        }
        let contract: VisualEquivalenceContract = self.get_visual_contract();
        baseline.check_equivalence(&contract)
    }
}

/// Default host capability profile for headless software execution.
impl Default for HostCapabilityProfile {
    /// Creates a deterministic single-channel software host profile.
    ///
    /// # Returns
    ///
    /// - `Self` - Default headless host profile.
    fn default() -> Self {
        Self::from_platform(
            PlatformKind::Headless,
            PlatformCapabilities::for_platform(PlatformKind::Headless),
        )
    }
}

/// Platform capability synthesis and gate helpers for `HostCapabilityProfile`.
impl HostCapabilityProfile {
    /// Builds a truthful `HostCapabilityProfile` from `platform` and `capabilities`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    /// - `PlatformCapabilities` - Reported hardware capabilities.
    ///
    /// # Returns
    ///
    /// - `Self` - Host capability profile with visual-equivalence baseline.
    #[must_use]
    pub fn from_platform(platform: PlatformKind, capabilities: PlatformCapabilities) -> Self {
        let baseline_contract: VisualEquivalenceContract = VisualEquivalenceContract::strict();
        if matches!(
            platform,
            PlatformKind::Terminal
                | PlatformKind::TerminalCli
                | PlatformKind::MiniApp
                | PlatformKind::QuickApp
        ) {
            let (cand, backend): (RenderBackendCandidate, GraphicsBackend) =
                if matches!(platform, PlatformKind::Terminal | PlatformKind::TerminalCli) {
                    (RenderBackendCandidate::Terminal, GraphicsBackend::Headless)
                } else {
                    (RenderBackendCandidate::Software, GraphicsBackend::Canvas2d)
                };
            return Self {
                platform,
                candidates: vec![CandidateCapabilities::supported_equivalent(
                    cand, backend, true,
                )],
                single_channel_only: true,
                baseline_contract,
            };
        }
        let default_gpu: GraphicsBackend = platform.default_graphics_backend();
        let sw_backend: GraphicsBackend = if platform == PlatformKind::Web {
            GraphicsBackend::Canvas2d
        } else {
            GraphicsBackend::SoftwareCpu
        };
        let mut candidates: Vec<CandidateCapabilities> = Vec::new();
        if capabilities.get_hardware_gpu() {
            let ui_thread_req: bool = matches!(
                platform,
                PlatformKind::Web | PlatformKind::MacOs | PlatformKind::Ios | PlatformKind::IpadOs
            );
            candidates.push(CandidateCapabilities::supported_equivalent(
                RenderBackendCandidate::GpuDirect,
                default_gpu,
                ui_thread_req,
            ));
            candidates.push(CandidateCapabilities::supported_equivalent(
                RenderBackendCandidate::GpuUpload,
                default_gpu,
                ui_thread_req,
            ));
            candidates.push(CandidateCapabilities::supported_equivalent(
                RenderBackendCandidate::Hybrid,
                default_gpu,
                ui_thread_req,
            ));
        }
        candidates.push(CandidateCapabilities::supported_equivalent(
            RenderBackendCandidate::Software,
            sw_backend,
            false,
        ));
        let single_channel_only: bool = candidates.len() <= 1;
        Self {
            platform,
            candidates,
            single_channel_only,
            baseline_contract,
        }
    }

    /// Creates a single-channel host profile locked strictly to `candidate` with probing permanently disabled.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target platform.
    /// - `RenderBackendCandidate` - Sole supported channel.
    /// - `GraphicsBackend` - Graphics backend bound to that channel.
    ///
    /// # Returns
    ///
    /// - `Self` - Single-channel locked profile.
    #[must_use]
    pub fn single_channel(
        platform: PlatformKind,
        candidate: RenderBackendCandidate,
        backend: GraphicsBackend,
    ) -> Self {
        Self {
            platform,
            candidates: vec![CandidateCapabilities::supported_equivalent(
                candidate, backend, true,
            )],
            single_channel_only: true,
            baseline_contract: VisualEquivalenceContract::strict(),
        }
    }

    /// Converts host-declared `HostChannelCapabilities` (HarmonyOS, Wearables, MiniApps, QuickApps) into a unified `HostCapabilityProfile` enforcing single-channel locking and simulated-profile honesty.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    /// - `&HostChannelCapabilities` - Host-declared channel capability matrix.
    ///
    /// # Returns
    ///
    /// - `Self` - Unified capability profile ready for `AdaptiveRenderRouter`.
    #[must_use]
    pub fn from_host_channel_capabilities(
        platform: PlatformKind,
        caps: &HostChannelCapabilities,
    ) -> Self {
        let gate: HostVisualEquivalenceGate = caps.get_visual_equivalence();
        let visual_contract: VisualEquivalenceContract = VisualEquivalenceContract {
            fonts_identical: gate.get_fonts_equivalent(),
            layout_identical: gate.get_layout_equivalent(),
            color_identical: gate.get_color_equivalent(),
            antialiasing_identical: gate.get_aa_equivalent(),
            shadows_identical: gate.get_shadow_equivalent(),
            blur_identical: gate.get_blur_equivalent(),
            visible_tiles_identical: gate.get_visible_tiles_equivalent(),
            media_quality_identical: gate.get_media_quality_equivalent(),
        };
        let is_sim: bool = caps.get_simulated_profile();
        let verified_gpu: bool = !is_sim && caps.get_direct_gpu_verified_on_device();
        let default_gpu: GraphicsBackend = platform.default_graphics_backend();
        let mut candidates: Vec<CandidateCapabilities> = Vec::new();
        for channel in caps.get_supported_channels() {
            let (candidate, graphics_backend): (RenderBackendCandidate, GraphicsBackend) =
                match *channel {
                    HostRenderChannel::GpuDirect => {
                        (RenderBackendCandidate::GpuDirect, default_gpu)
                    }
                    HostRenderChannel::GpuUpload => {
                        (RenderBackendCandidate::GpuUpload, default_gpu)
                    }
                    HostRenderChannel::SoftwareBuffer => (
                        RenderBackendCandidate::Software,
                        GraphicsBackend::SoftwareCpu,
                    ),
                    HostRenderChannel::Canvas2d => {
                        (RenderBackendCandidate::Software, GraphicsBackend::Canvas2d)
                    }
                    HostRenderChannel::WebGl | HostRenderChannel::WebGl2 => {
                        (RenderBackendCandidate::GpuUpload, GraphicsBackend::WebGl2)
                    }
                };
            let direct_verified: bool =
                candidate == RenderBackendCandidate::GpuDirect && verified_gpu;
            candidates.push(CandidateCapabilities {
                candidate,
                supported: true,
                visual_contract,
                requires_ui_thread_warmup: true,
                is_simulated_profile: is_sim,
                direct_gpu_verified_on_device: direct_verified,
                graphics_backend,
            });
        }
        let single_channel_only: bool = caps.get_supported_channels().len() <= 1;
        Self {
            platform,
            candidates,
            single_channel_only,
            baseline_contract: VisualEquivalenceContract::strict(),
        }
    }

    /// Returns `true` when this host exposes at most one eligible rendering channel and MUST NOT probe others.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Host profile reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for single-channel hosts.
    #[must_use]
    pub fn is_single_channel(&self) -> bool {
        if self.get_single_channel_only() {
            return true;
        }
        let eligible: usize = self
            .get_candidates()
            .iter()
            .filter(|cap: &&CandidateCapabilities| {
                cap.passes_gate(&self.get_baseline_contract()).is_ok()
            })
            .count();
        eligible <= 1
    }

    /// Evaluates whether `candidate` passes this host's capability and visual-equivalence gate.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Host profile reference.
    /// - `RenderBackendCandidate` - Candidate to verify.
    ///
    /// # Returns
    ///
    /// - `Result<(), VisualEquivalenceFailure>` - `Ok(())` if eligible, or exact failure reason.
    pub fn candidate_passes_gate(
        &self,
        candidate: RenderBackendCandidate,
    ) -> Result<(), VisualEquivalenceFailure> {
        let baseline: VisualEquivalenceContract = self.get_baseline_contract();
        let found: Option<&CandidateCapabilities> = self
            .get_candidates()
            .iter()
            .find(|cap: &&CandidateCapabilities| cap.get_candidate() == candidate);
        match found {
            Some(cap) => cap.passes_gate(&baseline),
            None => Err(VisualEquivalenceFailure::BackendUnsupported),
        }
    }

    /// Returns the first eligible visually-equivalent candidate matching priority order (`GpuDirect` first, excluding `exclude`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Host profile reference.
    /// - `Option<RenderBackendCandidate>` - Optional candidate to skip (e.g., a failed startup or faulted backend).
    ///
    /// # Returns
    ///
    /// - `RenderBackendCandidate` - Highest-priority eligible fallback candidate.
    #[must_use]
    pub fn best_available_candidate(
        &self,
        exclude: Option<RenderBackendCandidate>,
    ) -> RenderBackendCandidate {
        let priority: [RenderBackendCandidate; 5] = [
            RenderBackendCandidate::GpuDirect,
            RenderBackendCandidate::GpuUpload,
            RenderBackendCandidate::Software,
            RenderBackendCandidate::Hybrid,
            RenderBackendCandidate::Terminal,
        ];
        for cand in priority {
            if Some(cand) == exclude {
                continue;
            }
            if self.candidate_passes_gate(cand).is_ok() {
                return cand;
            }
        }
        if self.get_platform() == PlatformKind::Terminal {
            RenderBackendCandidate::Terminal
        } else {
            RenderBackendCandidate::Software
        }
    }

    /// Resolves the concrete `GraphicsBackend` declared for `candidate` on this host.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Host profile reference.
    /// - `RenderBackendCandidate` - Target candidate.
    ///
    /// # Returns
    ///
    /// - `GraphicsBackend` - Declared graphics backend.
    #[must_use]
    pub fn graphics_backend_for(&self, candidate: RenderBackendCandidate) -> GraphicsBackend {
        if let Some(cap) = self
            .get_candidates()
            .iter()
            .find(|cap: &&CandidateCapabilities| cap.get_candidate() == candidate)
        {
            return cap.get_graphics_backend();
        }
        match candidate {
            RenderBackendCandidate::Software => GraphicsBackend::SoftwareCpu,
            RenderBackendCandidate::Terminal => GraphicsBackend::Headless,
            RenderBackendCandidate::GpuDirect
            | RenderBackendCandidate::GpuUpload
            | RenderBackendCandidate::Hybrid => self.get_platform().default_graphics_backend(),
        }
    }
}

/// Default bounded `WinnerCache`.
impl Default for WinnerCache {
    /// Creates an empty `WinnerCache` with `DEFAULT_WINNER_CACHE_CAPACITY`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty bounded winner cache.
    fn default() -> Self {
        Self::with_capacity(DEFAULT_WINNER_CACHE_CAPACITY)
    }
}

/// Lookup, recording, and environment invalidation helpers for `WinnerCache`.
impl WinnerCache {
    /// Creates an empty `WinnerCache` retaining up to `max_entries` verified records.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum entry capacity (clamped to `>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Empty bounded winner cache.
    #[must_use]
    pub fn with_capacity(max_entries: usize) -> Self {
        let cap: usize = max_entries.max(1);
        Self {
            entries: HashMap::with_capacity(cap),
            max_entries: cap,
        }
    }

    /// Looks up a previously verified startup winner matching exact `(device_id, driver_version, display_mode_hz, build_id, scene_profile)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    /// - `&WinnerCacheKey` - Composite environment and scene key.
    ///
    /// # Returns
    ///
    /// - `Option<WinnerCacheEntry>` - Cached verified winner if present.
    #[must_use]
    pub fn lookup(&self, key: &WinnerCacheKey) -> Option<WinnerCacheEntry> {
        self.get_entries().get(key).copied()
    }

    /// Stores a verified winner entry, evicting the oldest record if the cache is full.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `WinnerCacheKey` - Composite environment and scene key.
    /// - `WinnerCacheEntry` - Verified winner metrics.
    pub fn record(&mut self, key: WinnerCacheKey, entry: WinnerCacheEntry) {
        let limit: usize = self.get_max_entries();
        if !self.get_entries().contains_key(&key) && self.get_entries().len() >= limit {
            let oldest_key: Option<WinnerCacheKey> = self
                .get_entries()
                .iter()
                .min_by_key(|(_, val): &(&WinnerCacheKey, &WinnerCacheEntry)| {
                    val.get_verified_at_ms()
                })
                .map(|(entry_index, _): (&WinnerCacheKey, &WinnerCacheEntry)| entry_index.clone());
            if let Some(evict) = oldest_key {
                let _: Option<WinnerCacheEntry> = self.get_mut_entries().remove(&evict);
            }
        }
        let _: Option<WinnerCacheEntry> = self.get_mut_entries().insert(key, entry);
    }

    /// Invalidates every cached entry for `device_id` whose driver version, display mode, or build ID no longer matches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `&str` - Active device identifier.
    /// - `&str` - Current graphics driver version.
    /// - `u32` - Current display mode in millihertz.
    /// - `&str` - Current build identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of invalidated stale entries removed.
    pub fn invalidate_stale_environment(
        &mut self,
        device_id: &str,
        driver_version: &str,
        display_mode_hz_millihz: u32,
        build_id: &str,
    ) -> usize {
        let before: usize = self.get_entries().len();
        self.get_mut_entries()
            .retain(|entry_index: &WinnerCacheKey, _: &mut WinnerCacheEntry| {
                if entry_index.get_device_id().as_str() != device_id {
                    return true;
                }
                entry_index.get_driver_version().as_str() == driver_version
                    && entry_index.get_display_mode_hz_millihz() == display_mode_hz_millihz
                    && entry_index.get_build_id().as_str() == build_id
            });
        before.saturating_sub(self.get_entries().len())
    }

    /// Returns the number of cached verified winner entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Entry count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_entries().len()
    }

    /// Returns `true` when no verified winners are cached.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_entries().is_empty()
    }
}

/// Default pre-allocated `BoundedTelemetryQueue`.
impl Default for BoundedTelemetryQueue {
    /// Creates a pre-allocated ring queue with `DEFAULT_TELEMETRY_QUEUE_CAPACITY` slots.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated telemetry queue.
    fn default() -> Self {
        Self::with_capacity(DEFAULT_TELEMETRY_QUEUE_CAPACITY)
    }
}

/// Zero-allocation hot-path push and low-frequency aggregation helpers for `BoundedTelemetryQueue`.
impl BoundedTelemetryQueue {
    /// Pre-allocates a fixed-capacity ring buffer (`>= 1`) so subsequent `push` calls perform zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `usize` - Fixed slot capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready ring queue.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap: usize = capacity.max(1);
        let slots: Vec<TelemetrySample> = vec![TelemetrySample::default(); cap];
        Self {
            slots,
            head: 0,
            len: 0,
            capacity: cap,
            dropped_oldest_count: 0,
        }
    }

    /// Pushes `sample` without blocking or heap allocation, overwriting the oldest sample when full.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable telemetry queue.
    /// - `TelemetrySample` - Sample capturing reused callback/present timestamps.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when stored without dropping; `false` when the oldest sample was evicted.
    pub fn push(&mut self, sample: TelemetrySample) -> bool {
        let cap: usize = self.get_capacity();
        let len: usize = self.get_len();
        let head: usize = self.get_head();
        if len < cap {
            let tail: usize = (head + len) % cap;
            self.get_mut_slots()[tail] = sample;
            self.set_len(len + 1);
            true
        } else {
            self.get_mut_slots()[head] = sample;
            self.set_head((head + 1) % cap);
            let next_drops: u64 = self.get_dropped_oldest_count().saturating_add(1);
            self.set_dropped_oldest_count(next_drops);
            false
        }
    }

    /// Drains all currently queued samples in FIFO order into `out` and resets the ring cursor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable telemetry queue.
    /// - `&mut Vec<TelemetrySample>` - Destination vector.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of samples drained.
    pub fn drain_into(&mut self, out: &mut Vec<TelemetrySample>) -> usize {
        let count: usize = self.get_len();
        let head: usize = self.get_head();
        let cap: usize = self.get_capacity();
        for offset in 0..count {
            let idx: usize = (head + offset) % cap;
            out.push(self.get_slots()[idx]);
        }
        self.set_head(0);
        self.set_len(0);
        count
    }

    /// Aggregates all queued samples in a single low-frequency batch without pixel readback or GPU wait.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable telemetry queue.
    ///
    /// # Returns
    ///
    /// - `AggregatedTelemetryWindow` - Aggregated presentation interval and latency percentiles.
    pub fn aggregate_and_drain(&mut self) -> AggregatedTelemetryWindow {
        let mut drained: Vec<TelemetrySample> = Vec::with_capacity(self.get_len());
        let count: usize = self.drain_into(&mut drained);
        if count == 0 {
            return AggregatedTelemetryWindow::default();
        }
        let mut present_intervals: Vec<f64> = Vec::with_capacity(count);
        let mut input_latencies: Vec<f64> = Vec::new();
        let mut presented: u64 = 0;
        let mut skipped: u64 = 0;
        let mut failed: u64 = 0;
        let mut missed: u64 = 0;
        let mut compositor_hits: u64 = 0;
        let last_sample: TelemetrySample = drained[count - 1];
        for sample in drained.iter() {
            match sample.get_present_outcome() {
                SurfacePresentOutcome::Submitted => {
                    presented = presented.saturating_add(1);
                    if sample.get_missed_deadline() {
                        missed = missed.saturating_add(1);
                    }
                    if sample.get_present_interval_ms() > 0.0 {
                        present_intervals.push(sample.get_present_interval_ms());
                    }
                    if sample.get_present_timing_source() == PresentTimingSource::CompositorMeasured
                    {
                        compositor_hits = compositor_hits.saturating_add(1);
                    }
                }
                SurfacePresentOutcome::SkippedUnchanged => {
                    skipped = skipped.saturating_add(1);
                }
                SurfacePresentOutcome::Failed => {
                    failed = failed.saturating_add(1);
                }
            }
            if sample.get_input_latency_measured() {
                input_latencies.push(sample.get_input_to_present_ms());
            }
        }
        present_intervals.sort_by(|alpha_val: &f64, blue_val: &f64| alpha_val.total_cmp(blue_val));
        input_latencies.sort_by(|first_val: &f64, byte_val: &f64| first_val.total_cmp(byte_val));
        AggregatedTelemetryWindow {
            sample_count: count as u64,
            presented_frames: presented,
            skipped_unchanged_frames: skipped,
            failed_frames: failed,
            missed_deadline_frames: missed,
            present_p50_ms: sorted_percentile_f64(&present_intervals, 0.50),
            present_p95_ms: sorted_percentile_f64(&present_intervals, 0.95),
            present_p99_ms: sorted_percentile_f64(&present_intervals, 0.99),
            input_to_present_p95_ms: sorted_percentile_f64(&input_latencies, 0.95),
            has_input_latency: !input_latencies.is_empty(),
            has_compositor_timing: compositor_hits > 0 && compositor_hits == presented,
            scene_profile: last_sample.get_scene_profile(),
            display_mode_hz: last_sample.get_display_mode_hz(),
            candidate: last_sample.get_candidate(),
        }
    }
}

/// Constructors and builders for `CandidateScore`.
impl CandidateScore {
    /// Creates a comparable `CandidateScore` for `(candidate, scene_profile, display_mode_hz_millihz)` and latency metrics `(missed_ratio, p95_ms, p99_ms, input_to_present_ms)`.
    ///
    /// # Arguments
    ///
    /// - `RenderBackendCandidate` - Candidate backend being scored.
    /// - `SceneProfile` - Active workload scene profile.
    /// - `u32` - Display refresh mode in millihertz.
    /// - `(f64, f64, f64, f64)` - Tuple `(missed_frame_ratio, p95_frame_ms, p99_frame_ms, input_to_present_ms)`.
    /// - `u64` - Number of real presented frames backing this score.
    ///
    /// # Returns
    ///
    /// - `Self` - Comparable candidate score (`hybrid_net_gain_ms` defaults to `0.0`).
    #[must_use]
    pub const fn from_metrics(
        candidate: RenderBackendCandidate,
        scene_profile: SceneProfile,
        display_mode_hz_millihz: u32,
        latency: (f64, f64, f64, f64),
        sample_count: u64,
    ) -> Self {
        let (missed_frame_ratio, p95_frame_ms, p99_frame_ms, input_to_present_ms): (
            f64,
            f64,
            f64,
            f64,
        ) = latency;
        Self {
            candidate,
            scene_profile,
            display_mode_hz_millihz,
            missed_frame_ratio,
            p95_frame_ms,
            p99_frame_ms,
            input_to_present_ms,
            hybrid_net_gain_ms: 0.0,
            sample_count,
        }
    }

    /// Attaches the measured sparse-effect `Hybrid` net gain in milliseconds over pure GPU and pure CPU.
    ///
    /// # Arguments
    ///
    /// - `Self` - Base candidate score.
    /// - `f64` - Net gain in milliseconds (`<= 0.0` disqualifies `Hybrid`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated candidate score.
    #[must_use]
    pub fn with_hybrid_net_gain_ms(mut self, net_gain_ms: f64) -> Self {
        self.set_hybrid_net_gain_ms(net_gain_ms);
        self
    }
}

/// Default budget-sliced warmup and deferred-release settings for `HandoffBudgetConfig`.
impl Default for HandoffBudgetConfig {
    /// Creates the default handoff budget configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `HandoffBudgetConfig`.
    fn default() -> Self {
        Self {
            warmup_steps_required: DEFAULT_HANDOFF_WARMUP_STEPS,
            per_frame_budget_ms: DEFAULT_HANDOFF_PER_FRAME_BUDGET_MS,
            max_warmup_timeout_ms: DEFAULT_HANDOFF_TIMEOUT_MS,
            post_commit_fence_frames: DEFAULT_POST_COMMIT_FENCE_FRAMES,
        }
    }
}

/// Invariance checks for `RuntimeStateSnapshot`.
impl RuntimeStateSnapshot {
    /// Verifies that scroll, gesture, focus, page state, animation timeline, and target refresh rate are completely preserved.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pre-switch runtime state snapshot.
    /// - `&Self` - Post-switch runtime state snapshot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when zero user/animation state was reset and target refresh rate did not drop.
    #[must_use]
    pub fn is_preserved_by(&self, after: &Self) -> bool {
        self.get_scroll_offset_x().to_bits() == after.get_scroll_offset_x().to_bits()
            && self.get_scroll_offset_y().to_bits() == after.get_scroll_offset_y().to_bits()
            && self.get_active_gesture_id() == after.get_active_gesture_id()
            && self.get_focused_node_id() == after.get_focused_node_id()
            && self.get_page_state_revision() == after.get_page_state_revision()
            && self.get_animation_timeline_ns() == after.get_animation_timeline_ns()
            && after.get_target_refresh_hz() >= self.get_target_refresh_hz()
    }
}

/// Default idle state for `HandoffCoordinator`.
impl Default for HandoffCoordinator {
    /// Creates an idle `HandoffCoordinator`.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle handoff coordinator.
    fn default() -> Self {
        Self {
            stage: HandoffStage::Idle,
            old_candidate: RenderBackendCandidate::Software,
            target_candidate: RenderBackendCandidate::Software,
            target_width: 0,
            target_height: 0,
            target_scale_factor: 1.0,
            target_scene_version: 0,
            started_at_ms: 0,
            warmup_steps_completed: 0,
            budget_config: HandoffBudgetConfig::default(),
            old_resources_retained: false,
            commit_fence_id: 0,
            completed_fence_id: 0,
            post_handoff_present_confirmed: false,
            last_abort_reason: None,
            seamless_success_count: 0,
            abort_count: 0,
            preserved_state: RuntimeStateSnapshot::default(),
        }
    }
}

/// Frame-boundary handoff lifecycle methods for `HandoffCoordinator`.
impl HandoffCoordinator {
    /// Returns the most recent abort reason, if any handoff aborted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Coordinator reference.
    ///
    /// # Returns
    ///
    /// - `Option<HandoffAbortReason>` - Last abort reason.
    #[must_use]
    pub fn last_abort_reason_value(&self) -> Option<HandoffAbortReason> {
        let Self {
            last_abort_reason, ..
        } = *self;
        last_abort_reason
    }

    /// Returns `true` when a handoff is warming up, boundary-ready, or awaiting post-handoff present confirmation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Coordinator reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when in flight.
    #[must_use]
    pub fn is_in_flight(&self) -> bool {
        matches!(
            self.get_stage(),
            HandoffStage::WarmingUp
                | HandoffStage::ReadyForBoundary
                | HandoffStage::AwaitingPresentConfirmation
        )
    }

    /// Starts warming up `target` on exact `(width, height, scale_factor, scene_version)` while `old` continues presenting uninterrupted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable handoff coordinator.
    /// - `RenderBackendCandidate` - Currently presenting backend that remains active during warmup.
    /// - `RenderBackendCandidate` - Candidate backend to warm up.
    /// - `(u32, u32, f32, u64)` - Tuple `(width, height, scale_factor, scene_version)`.
    /// - `u64` - Monotonic start timestamp in milliseconds.
    /// - `RuntimeStateSnapshot` - Interactive state snapshot that MUST remain invariant across takeover.
    pub fn begin_handoff(
        &mut self,
        old: RenderBackendCandidate,
        target: RenderBackendCandidate,
        frame_identity: (u32, u32, f32, u64),
        now_ms: u64,
        state: RuntimeStateSnapshot,
    ) {
        let (width, height, scale_factor, scene_version): (u32, u32, f32, u64) = frame_identity;
        self.set_stage(HandoffStage::WarmingUp);
        self.set_old_candidate(old);
        self.set_target_candidate(target);
        self.set_target_width(width);
        self.set_target_height(height);
        self.set_target_scale_factor(scale_factor);
        self.set_target_scene_version(scene_version);
        self.set_started_at_ms(now_ms);
        self.set_warmup_steps_completed(0);
        self.set_old_resources_retained(true);
        self.set_commit_fence_id(0);
        self.set_completed_fence_id(0);
        self.set_post_handoff_present_confirmed(false);
        self.set_last_abort_reason(None);
        self.set_preserved_state(state);
    }

    /// Executes one budget-sliced UI/render-thread warmup step, aborting cleanly if warmup times out or init fails.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable handoff coordinator.
    /// - `f64` - Elapsed work slice duration in milliseconds for this frame.
    /// - `bool` - `true` if this warmup step succeeded without error.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<HandoffStage, HandoffAbortReason>` - Updated handoff stage or clean abort reason.
    pub fn step_warmup(
        &mut self,
        step_elapsed_ms: f64,
        step_ok: bool,
        now_ms: u64,
    ) -> Result<HandoffStage, HandoffAbortReason> {
        if self.get_stage() != HandoffStage::WarmingUp {
            return Ok(self.get_stage());
        }
        let budget: HandoffBudgetConfig = self.get_budget_config();
        let elapsed_total_ms: u64 = now_ms.saturating_sub(self.get_started_at_ms());
        if elapsed_total_ms > budget.get_max_warmup_timeout_ms() {
            self.abort_internal(HandoffAbortReason::TimedOut);
            return Err(HandoffAbortReason::TimedOut);
        }
        if !step_ok {
            self.abort_internal(HandoffAbortReason::InitFailed);
            return Err(HandoffAbortReason::InitFailed);
        }
        if step_elapsed_ms <= budget.get_per_frame_budget_ms()
            || self.get_warmup_steps_completed() == 0
        {
            let next_steps: u32 = self.get_warmup_steps_completed().saturating_add(1);
            self.set_warmup_steps_completed(next_steps);
        }
        if self.get_warmup_steps_completed() >= budget.get_warmup_steps_required().max(1) {
            self.set_stage(HandoffStage::ReadyForBoundary);
        }
        Ok(self.get_stage())
    }

    /// Attempts atomic takeover at a frame boundary ONLY when candidate first frame matches `(width, height, scale_factor, scene_version)` and meets deadline.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable handoff coordinator.
    /// - `HandoffFrameDescriptor` - Candidate's verified first frame descriptor.
    /// - `(u32, u32, f32, u64)` - Current live `(width, height, scale_factor, scene_version)` at the frame boundary.
    /// - `u64` - Sync fence ID associated with the takeover frame.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<RenderBackendCandidate, HandoffAbortReason>` - New active candidate on boundary commit, or abort reason keeping old backend active.
    pub fn try_commit_at_frame_boundary(
        &mut self,
        first_frame: HandoffFrameDescriptor,
        current_frame: (u32, u32, f32, u64),
        commit_fence_id: u64,
        now_ms: u64,
    ) -> Result<RenderBackendCandidate, HandoffAbortReason> {
        let (cur_w, cur_h, cur_scale, cur_scene_ver): (u32, u32, f32, u64) = current_frame;
        let budget: HandoffBudgetConfig = self.get_budget_config();
        if now_ms.saturating_sub(self.get_started_at_ms()) > budget.get_max_warmup_timeout_ms() {
            self.abort_internal(HandoffAbortReason::TimedOut);
            return Err(HandoffAbortReason::TimedOut);
        }
        if !first_frame.get_first_frame_ok() {
            self.abort_internal(HandoffAbortReason::FirstFrameFailed);
            return Err(HandoffAbortReason::FirstFrameFailed);
        }
        if first_frame.get_width() != cur_w
            || first_frame.get_height() != cur_h
            || first_frame.get_width() != self.get_target_width()
            || first_frame.get_height() != self.get_target_height()
        {
            self.abort_internal(HandoffAbortReason::DimensionMismatch);
            return Err(HandoffAbortReason::DimensionMismatch);
        }
        if (first_frame.get_scale_factor() - cur_scale).abs() > 0.001
            || (first_frame.get_scale_factor() - self.get_target_scale_factor()).abs() > 0.001
        {
            self.abort_internal(HandoffAbortReason::ScaleFactorMismatch);
            return Err(HandoffAbortReason::ScaleFactorMismatch);
        }
        if first_frame.get_scene_version() != cur_scene_ver
            || first_frame.get_scene_version() != self.get_target_scene_version()
        {
            self.abort_internal(HandoffAbortReason::StaleSceneVersion);
            return Err(HandoffAbortReason::StaleSceneVersion);
        }
        if first_frame.get_frame_time_ms() > first_frame.get_deadline_ms() {
            self.abort_internal(HandoffAbortReason::MissedDeadline);
            return Err(HandoffAbortReason::MissedDeadline);
        }
        self.set_stage(HandoffStage::AwaitingPresentConfirmation);
        self.set_commit_fence_id(commit_fence_id.max(1));
        self.set_old_resources_retained(true);
        self.set_post_handoff_present_confirmed(false);
        Ok(self.get_target_candidate())
    }

    /// Confirms post-handoff presentation and sync fence completion, releasing old backend resources ONLY once both succeed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable handoff coordinator.
    /// - `bool` - `true` when the post-handoff frame was confirmed presented on the new backend.
    /// - `u64` - Highest completed GPU/surface sync fence identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when old backend resources are now safe to release and the handoff is finalized as a seamless success.
    pub fn confirm_post_handoff_present(
        &mut self,
        present_confirmed: bool,
        completed_fence_id: u64,
    ) -> bool {
        if self.get_stage() != HandoffStage::AwaitingPresentConfirmation {
            return false;
        }
        if present_confirmed {
            self.set_post_handoff_present_confirmed(true);
        }
        let latest_fence: u64 = self.get_completed_fence_id().max(completed_fence_id);
        self.set_completed_fence_id(latest_fence);
        if self.get_post_handoff_present_confirmed() && latest_fence >= self.get_commit_fence_id() {
            self.set_old_resources_retained(false);
            self.set_stage(HandoffStage::Committed);
            let next_ok: u64 = self.get_seamless_success_count().saturating_add(1);
            self.set_seamless_success_count(next_ok);
            true
        } else {
            false
        }
    }

    /// Aborts any in-flight handoff because of an external fault without crediting `seamless_success_count`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable handoff coordinator.
    pub fn abort_for_fault(&mut self) {
        if self.is_in_flight() {
            self.abort_internal(HandoffAbortReason::FaultInterrupted);
        }
    }

    /// Marks the handoff aborted while preserving the old backend and incrementing `abort_count`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable handoff coordinator.
    /// - `HandoffAbortReason` - Structured abort cause.
    fn abort_internal(&mut self, reason: HandoffAbortReason) {
        self.set_stage(HandoffStage::Aborted);
        self.set_last_abort_reason(Some(reason));
        self.set_old_resources_retained(true);
        let next_aborts: u64 = self.get_abort_count().saturating_add(1);
        self.set_abort_count(next_aborts);
    }
}

/// Default shadow-first adaptive router policy (`RecommendOnly`).
impl Default for AdaptiveRouterConfig {
    /// Creates the conservative default `AdaptiveRouterConfig` starting in `RecommendOnly` shadow mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Default router config.
    fn default() -> Self {
        Self {
            switch_mode: AdaptiveSwitchMode::RecommendOnly,
            sustained_miss_threshold: DEFAULT_SUSTAINED_MISS_THRESHOLD,
            input_latency_degrade_ratio: DEFAULT_INPUT_LATENCY_DEGRADE_RATIO,
            consecutive_wins_required: DEFAULT_CONSECUTIVE_WINS_REQUIRED,
            switch_cost_ms: DEFAULT_SWITCH_COST_MS,
            min_dwell_ms: DEFAULT_MIN_DWELL_MS,
            cooldown_ms: DEFAULT_COOLDOWN_MS,
            probe_min_headroom_ratio: DEFAULT_PROBE_MIN_HEADROOM_RATIO,
            telemetry_queue_capacity: DEFAULT_TELEMETRY_QUEUE_CAPACITY,
        }
    }
}

/// Fault-tag inspection helper for `AdaptiveDecision`.
impl AdaptiveDecision {
    /// Returns the optional explicit fault classification attached to this decision.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Decision reference.
    ///
    /// # Returns
    ///
    /// - `Option<FaultEventKind>` - Fault tag when this decision originated from a fault.
    #[must_use]
    pub fn fault_tag_value(&self) -> Option<FaultEventKind> {
        let Self { fault_tag, .. } = *self;
        fault_tag
    }
}

/// Default adaptive router initialized for a headless software host in shadow `RecommendOnly` mode.
impl Default for AdaptiveRenderRouter {
    /// Creates a default headless `AdaptiveRenderRouter`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default adaptive render router.
    fn default() -> Self {
        Self::new(
            AdaptiveRouterConfig::default(),
            HostCapabilityProfile::default(),
            60.0,
        )
    }
}

/// Unified 5-stage routing, probing, selection, handoff, and fault handling implementation for `AdaptiveRenderRouter`.
impl AdaptiveRenderRouter {
    /// Creates a new 5-stage `AdaptiveRenderRouter` bound to `config`, `host_profile`, and `display_mode_hz`.
    ///
    /// # Arguments
    ///
    /// - `AdaptiveRouterConfig` - Policy thresholds and rollout switch mode.
    /// - `HostCapabilityProfile` - Host channel capabilities and visual-equivalence baseline.
    /// - `f64` - Initial display mode refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized adaptive render router.
    #[must_use]
    pub fn new(
        config: AdaptiveRouterConfig,
        host_profile: HostCapabilityProfile,
        display_mode_hz: f64,
    ) -> Self {
        let initial_candidate: RenderBackendCandidate = host_profile.best_available_candidate(None);
        let queue_cap: usize = config.get_telemetry_queue_capacity();
        Self {
            config,
            host_profile,
            winner_cache: WinnerCache::default(),
            telemetry_queue: BoundedTelemetryQueue::with_capacity(queue_cap),
            handoff: HandoffCoordinator::default(),
            active_candidate: initial_candidate,
            recommended_candidate: initial_candidate,
            active_scene_profile: SceneProfile::StaticUi,
            display_mode_hz: if display_mode_hz.is_finite() && display_mode_hz > 0.0 {
                display_mode_hz
            } else {
                60.0
            },
            device_id: DEFAULT_DEVICE_ID.to_string(),
            driver_version: DEFAULT_DRIVER_VERSION.to_string(),
            build_id: DEFAULT_BUILD_ID.to_string(),
            last_switch_ms: 0,
            has_switched_once: false,
            cooldown_until_ms: 0,
            sustained_miss_streak: 0,
            input_latency_degraded: false,
            streak_candidate: None,
            streak_wins: 0,
            last_valid_frame_retained: false,
            fault_failover_count: 0,
            tagged_fault_events: Vec::new(),
            probe_runs: 0,
            probe_skips_no_headroom: 0,
            cache_hits: 0,
            recommendations_logged: 0,
            last_decision_reason: REASON_KEEP_CURRENT,
        }
    }

    /// Updates environment identity `(device_id, driver_version, display_mode_hz, build_id)` and invalidates stale cached winners.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `&str` - Device identifier.
    /// - `&str` - Graphics driver version.
    /// - `f64` - Display mode refresh rate in Hertz.
    /// - `&str` - Build identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stale winner cache entries invalidated.
    pub fn update_environment(
        &mut self,
        device_id: &str,
        driver_version: &str,
        display_mode_hz: f64,
        build_id: &str,
    ) -> usize {
        self.set_device_id(device_id.to_string());
        self.set_driver_version(driver_version.to_string());
        if display_mode_hz.is_finite() && display_mode_hz > 0.0 {
            self.set_display_mode_hz(display_mode_hz);
        }
        self.set_build_id(build_id.to_string());
        let millihz: u32 = hz_to_millihz(self.get_display_mode_hz());
        self.get_mut_winner_cache().invalidate_stale_environment(
            device_id,
            driver_version,
            millihz,
            build_id,
        )
    }

    /// Builds the current `WinnerCacheKey` for `scene_profile` using active device, driver, display mode, and build identity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `SceneProfile` - Target scene profile.
    ///
    /// # Returns
    ///
    /// - `WinnerCacheKey` - Exact composite cache key.
    #[must_use]
    pub fn cache_key_for(&self, scene_profile: SceneProfile) -> WinnerCacheKey {
        WinnerCacheKey::new(
            self.get_device_id().clone(),
            self.get_driver_version().clone(),
            hz_to_millihz(self.get_display_mode_hz()),
            self.get_build_id().clone(),
            scene_profile,
        )
    }

    /// Stage 1 (Startup): selects a verified cached winner if valid, otherwise tries visually-equivalent `GpuDirect` first (locking single-channel hosts).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `SceneProfile` - Initial scene workload profile.
    ///
    /// # Returns
    ///
    /// - `AdaptiveDecision` - Startup backend selection decision.
    pub fn select_startup_candidate(&mut self, scene_profile: SceneProfile) -> AdaptiveDecision {
        self.set_active_scene_profile(scene_profile);
        if self.get_host_profile().is_single_channel() {
            let sole: RenderBackendCandidate =
                self.get_host_profile().best_available_candidate(None);
            self.set_active_candidate(sole);
            self.set_recommended_candidate(sole);
            self.set_last_decision_reason(REASON_SINGLE_CHANNEL_LOCKED);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::LockedSingleChannel,
                active_candidate: sole,
                recommended_candidate: sole,
                applied: true,
                reason: REASON_SINGLE_CHANNEL_LOCKED,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        let key: WinnerCacheKey = self.cache_key_for(scene_profile);
        if let Some(entry) = self.get_winner_cache().lookup(&key)
            && self
                .get_host_profile()
                .candidate_passes_gate(entry.get_winner())
                .is_ok()
        {
            let winner: RenderBackendCandidate = entry.get_winner();
            let next_hits: u64 = self.get_cache_hits().saturating_add(1);
            self.set_cache_hits(next_hits);
            self.set_active_candidate(winner);
            self.set_recommended_candidate(winner);
            self.set_last_decision_reason(REASON_CACHE_HIT_VERIFIED);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::UseCachedWinner,
                active_candidate: winner,
                recommended_candidate: winner,
                applied: true,
                reason: REASON_CACHE_HIT_VERIFIED,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        if self
            .get_host_profile()
            .candidate_passes_gate(RenderBackendCandidate::GpuDirect)
            .is_ok()
        {
            self.set_active_candidate(RenderBackendCandidate::GpuDirect);
            self.set_recommended_candidate(RenderBackendCandidate::GpuDirect);
            self.set_last_decision_reason(REASON_STARTUP_GPU_DIRECT);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::StartupGpuDirect,
                active_candidate: RenderBackendCandidate::GpuDirect,
                recommended_candidate: RenderBackendCandidate::GpuDirect,
                applied: true,
                reason: REASON_STARTUP_GPU_DIRECT,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        let fallback: RenderBackendCandidate =
            self.get_host_profile().best_available_candidate(None);
        self.set_active_candidate(fallback);
        self.set_recommended_candidate(fallback);
        self.set_last_decision_reason(REASON_STARTUP_FALLBACK_READY);
        AdaptiveDecision {
            kind: AdaptiveDecisionKind::KeepCurrent,
            active_candidate: fallback,
            recommended_candidate: fallback,
            applied: true,
            reason: REASON_STARTUP_FALLBACK_READY,
            preserve_last_valid_frame: false,
            fault_tag: None,
        }
    }

    /// Stage 1 (Startup failover): immediately switches from a failed startup candidate to a known-working visually-equivalent path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `RenderBackendCandidate` - Candidate that failed initialization or first-frame submission.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `AdaptiveDecision` - Immediate failover decision.
    pub fn on_startup_candidate_failed(
        &mut self,
        failed: RenderBackendCandidate,
        now_ms: u64,
    ) -> AdaptiveDecision {
        let next: RenderBackendCandidate = self
            .get_host_profile()
            .best_available_candidate(Some(failed));
        self.set_active_candidate(next);
        self.set_recommended_candidate(next);
        self.set_last_switch_ms(now_ms);
        self.set_has_switched_once(true);
        let cooldown_end: u64 = now_ms.saturating_add(self.get_config().get_cooldown_ms());
        self.set_cooldown_until_ms(cooldown_end);
        self.set_last_decision_reason(REASON_STARTUP_FAILOVER);
        AdaptiveDecision {
            kind: AdaptiveDecisionKind::StartupFailover,
            active_candidate: next,
            recommended_candidate: next,
            applied: true,
            reason: REASON_STARTUP_FAILOVER,
            preserve_last_valid_frame: false,
            fault_tag: None,
        }
    }

    /// Stage 2 (Runtime): records a zero-allocation hot-path telemetry sample into `BoundedTelemetryQueue` and updates degradation triggers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `TelemetrySample` - Frame sample reusing existing callback/present timestamps.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when enqueued without overwriting an unread sample; `false` when drop-oldest triggered.
    pub fn record_runtime_sample(&mut self, sample: TelemetrySample) -> bool {
        let target_ms: f64 =
            AdaptiveFrameMetrics::target_frame_interval_ms_for_hz(sample.get_display_mode_hz());
        if sample.get_present_outcome() == SurfacePresentOutcome::Submitted {
            if sample.get_missed_deadline() {
                let next_streak: u32 = self.get_sustained_miss_streak().saturating_add(1);
                self.set_sustained_miss_streak(next_streak);
            } else {
                self.set_sustained_miss_streak(0);
            }
        }
        if sample.get_input_latency_measured() {
            let degrade_limit: f64 =
                target_ms * self.get_config().get_input_latency_degrade_ratio();
            self.set_input_latency_degraded(sample.get_input_to_present_ms() > degrade_limit);
        }
        self.get_mut_telemetry_queue().push(sample)
    }

    /// Returns `true` ONLY when the runtime is idle OR explicit frame headroom exceeds the configured threshold.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `bool` - `true` when the app is currently idle.
    /// - `f64` - Recent active frame duration in milliseconds.
    /// - `f64` - Target frame interval in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when probing has sufficient headroom.
    #[must_use]
    pub fn has_probe_headroom(
        &self,
        is_idle: bool,
        recent_frame_ms: f64,
        target_interval_ms: f64,
    ) -> bool {
        if is_idle {
            return true;
        }
        if !target_interval_ms.is_finite() || target_interval_ms <= 0.0 {
            return false;
        }
        let remaining_ms: f64 = target_interval_ms - recent_frame_ms.max(0.0);
        let required_ms: f64 = target_interval_ms
            * self
                .get_config()
                .get_probe_min_headroom_ratio()
                .clamp(0.0, 1.0);
        remaining_ms >= required_ms
    }

    /// Stage 2 (Runtime): gates short candidate probing strictly on sustained degradation AND idle/explicit headroom (never probing single-channel hosts).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `bool` - `true` when the UI/render loop is currently idle.
    /// - `f64` - Recent active frame time in milliseconds.
    /// - `f64` - Target frame interval in milliseconds.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<ProbeTriggerReason, &'static str>` - `Ok(reason)` when a short probe is authorized, or static suppression reason.
    pub fn should_trigger_probe(
        &mut self,
        is_idle: bool,
        recent_frame_ms: f64,
        target_interval_ms: f64,
        now_ms: u64,
    ) -> Result<ProbeTriggerReason, &'static str> {
        if self.get_host_profile().is_single_channel() {
            self.set_last_decision_reason(REASON_SINGLE_CHANNEL_LOCKED);
            return Err(REASON_SINGLE_CHANNEL_LOCKED);
        }
        if now_ms < self.get_cooldown_until_ms() {
            self.set_last_decision_reason(REASON_PROBE_COOLDOWN);
            return Err(REASON_PROBE_COOLDOWN);
        }
        if self.get_handoff().is_in_flight() {
            self.set_last_decision_reason(REASON_PROBE_HANDOFF_ACTIVE);
            return Err(REASON_PROBE_HANDOFF_ACTIVE);
        }
        let trigger: Option<ProbeTriggerReason> = if self.get_sustained_miss_streak()
            >= self.get_config().get_sustained_miss_threshold()
        {
            Some(ProbeTriggerReason::SustainedDeadlineMiss)
        } else if self.get_input_latency_degraded() {
            Some(ProbeTriggerReason::InputLatencyDegraded)
        } else {
            None
        };
        let Some(reason) = trigger else {
            self.set_last_decision_reason(REASON_PROBE_NO_TRIGGER);
            return Err(REASON_PROBE_NO_TRIGGER);
        };
        if !self.has_probe_headroom(is_idle, recent_frame_ms, target_interval_ms) {
            let next_skips: u64 = self.get_probe_skips_no_headroom().saturating_add(1);
            self.set_probe_skips_no_headroom(next_skips);
            self.set_last_decision_reason(REASON_PROBE_NO_HEADROOM);
            return Err(REASON_PROBE_NO_HEADROOM);
        }
        let next_probes: u64 = self.get_probe_runs().saturating_add(1);
        self.set_probe_runs(next_probes);
        self.set_last_decision_reason(REASON_PROBE_STARTED);
        Ok(reason)
    }

    /// Stage 3 (Selection): compares `current` and `candidate` under identical scene profile and refresh rate after quality, capability, and Hybrid net-gain gates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `CandidateScore` - Measured score of the currently active backend.
    /// - `CandidateScore` - Measured score of the probed candidate backend.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `AdaptiveDecision` - Selection outcome respecting `RecommendOnly` vs `AutoSwitch`, consecutive wins, dwell time, and cooldown.
    pub fn evaluate_candidates(
        &mut self,
        current: CandidateScore,
        candidate: CandidateScore,
        now_ms: u64,
    ) -> AdaptiveDecision {
        let active: RenderBackendCandidate = self.get_active_candidate();
        if self.get_host_profile().is_single_channel() {
            self.set_last_decision_reason(REASON_SINGLE_CHANNEL_LOCKED);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::LockedSingleChannel,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_SINGLE_CHANNEL_LOCKED,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        if candidate.get_candidate() == active {
            self.set_streak_candidate(None);
            self.set_streak_wins(0);
            self.set_last_decision_reason(REASON_KEEP_CURRENT);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_KEEP_CURRENT,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        if self
            .get_host_profile()
            .candidate_passes_gate(candidate.get_candidate())
            .is_err()
        {
            self.set_streak_candidate(None);
            self.set_streak_wins(0);
            self.set_last_decision_reason(REASON_VISUAL_GATE_FAILED);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_VISUAL_GATE_FAILED,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        if current.get_scene_profile() != candidate.get_scene_profile()
            || current.get_display_mode_hz_millihz() != candidate.get_display_mode_hz_millihz()
        {
            self.set_last_decision_reason(REASON_CONTEXT_MISMATCH);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_CONTEXT_MISMATCH,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        if candidate.get_candidate() == RenderBackendCandidate::Hybrid
            && candidate.get_hybrid_net_gain_ms() <= 0.0
        {
            self.set_streak_candidate(None);
            self.set_streak_wins(0);
            self.set_last_decision_reason(REASON_HYBRID_NO_NET_GAIN);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_HYBRID_NO_NET_GAIN,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        let current_cost: f64 = compute_candidate_composite_cost_ms(&current);
        let candidate_cost: f64 = compute_candidate_composite_cost_ms(&candidate);
        let gain_ms: f64 = current_cost - candidate_cost;
        let is_tie: bool = gain_ms.abs() <= SCORE_TIE_EPSILON_MS;
        let prefer_gpu_on_tie: bool = is_tie
            && candidate.get_candidate() == RenderBackendCandidate::GpuDirect
            && active != RenderBackendCandidate::GpuDirect;
        let gpu_wins_tie_stay: bool = is_tie && active == RenderBackendCandidate::GpuDirect;
        if gpu_wins_tie_stay {
            self.set_streak_candidate(None);
            self.set_streak_wins(0);
            self.set_last_decision_reason(REASON_TIE_PREFER_GPU_DIRECT);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_TIE_PREFER_GPU_DIRECT,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        let config_spec: AdaptiveRouterConfig = self.get_config();
        let beats_switch_cost: bool =
            prefer_gpu_on_tie || gain_ms > config_spec.get_switch_cost_ms();
        if !beats_switch_cost {
            self.set_streak_candidate(None);
            self.set_streak_wins(0);
            self.set_last_decision_reason(REASON_BELOW_SWITCH_COST);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_BELOW_SWITCH_COST,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        let prev_cand: Option<RenderBackendCandidate> = self.streak_candidate_value();
        let next_wins: u32 = if prev_cand == Some(candidate.get_candidate()) {
            self.get_streak_wins().saturating_add(1)
        } else {
            1
        };
        self.set_streak_candidate(Some(candidate.get_candidate()));
        self.set_streak_wins(next_wins);
        if next_wins < config_spec.get_consecutive_wins_required().max(1) {
            self.set_last_decision_reason(REASON_AWAITING_CONSECUTIVE_WINS);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: active,
                applied: false,
                reason: REASON_AWAITING_CONSECUTIVE_WINS,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        let dwell_blocked: bool = self.get_has_switched_once()
            && now_ms.saturating_sub(self.get_last_switch_ms()) < config_spec.get_min_dwell_ms();
        let cooldown_blocked: bool = now_ms < self.get_cooldown_until_ms();
        if dwell_blocked || cooldown_blocked {
            self.set_last_decision_reason(REASON_DWELL_OR_COOLDOWN_ACTIVE);
            return AdaptiveDecision {
                kind: AdaptiveDecisionKind::KeepCurrent,
                active_candidate: active,
                recommended_candidate: candidate.get_candidate(),
                applied: false,
                reason: REASON_DWELL_OR_COOLDOWN_ACTIVE,
                preserve_last_valid_frame: false,
                fault_tag: None,
            };
        }
        self.set_recommended_candidate(candidate.get_candidate());
        match config_spec.get_switch_mode() {
            AdaptiveSwitchMode::RecommendOnly => {
                let next_recs: u64 = self.get_recommendations_logged().saturating_add(1);
                self.set_recommendations_logged(next_recs);
                self.set_last_decision_reason(REASON_RECOMMEND_ONLY_SHADOW);
                AdaptiveDecision {
                    kind: AdaptiveDecisionKind::RecommendSwitch,
                    active_candidate: active,
                    recommended_candidate: candidate.get_candidate(),
                    applied: false,
                    reason: REASON_RECOMMEND_ONLY_SHADOW,
                    preserve_last_valid_frame: false,
                    fault_tag: None,
                }
            }
            AdaptiveSwitchMode::AutoSwitch => {
                self.set_last_decision_reason(REASON_AUTO_SWITCH_HANDOFF);
                AdaptiveDecision {
                    kind: AdaptiveDecisionKind::BeginHandoff,
                    active_candidate: active,
                    recommended_candidate: candidate.get_candidate(),
                    applied: true,
                    reason: REASON_AUTO_SWITCH_HANDOFF,
                    preserve_last_valid_frame: false,
                    fault_tag: None,
                }
            }
        }
    }

    /// Stage 4 (Handoff): initiates budget-sliced candidate warmup while keeping the current backend presenting uninterrupted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `RenderBackendCandidate` - Candidate backend to warm up.
    /// - `(u32, u32, f32, u64)` - Tuple `(width, height, scale_factor, scene_version)`.
    /// - `u64` - Monotonic start timestamp in milliseconds.
    /// - `RuntimeStateSnapshot` - Interactive runtime state snapshot that must stay invariant.
    ///
    /// # Returns
    ///
    /// - `Result<(), VisualEquivalenceFailure>` - `Ok(())` when warmup started, or visual-equivalence gate failure.
    pub fn begin_seamless_handoff(
        &mut self,
        target: RenderBackendCandidate,
        frame_identity: (u32, u32, f32, u64),
        now_ms: u64,
        state: RuntimeStateSnapshot,
    ) -> Result<(), VisualEquivalenceFailure> {
        self.get_host_profile().candidate_passes_gate(target)?;
        let old: RenderBackendCandidate = self.get_active_candidate();
        self.get_mut_handoff()
            .begin_handoff(old, target, frame_identity, now_ms, state);
        Ok(())
    }

    /// Stage 4 (Handoff): attempts atomic takeover at a frame boundary and updates active candidate on success (or aborts cleanly).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `HandoffFrameDescriptor` - Candidate first-frame verification descriptor.
    /// - `(u32, u32, f32, u64)` - Live frame-boundary `(width, height, scale_factor, scene_version)`.
    /// - `u64` - Sync fence ID for deferred old-resource reclamation.
    /// - `u64` - Current monotonic timestamp in milliseconds.
    /// - `CandidateScore` - Verified score of the winning candidate for cache recording.
    ///
    /// # Returns
    ///
    /// - `AdaptiveDecision` - `CommitHandoff` on exact boundary match or `AbortHandoff` leaving old backend active.
    pub fn commit_handoff_at_boundary(
        &mut self,
        first_frame: HandoffFrameDescriptor,
        current_frame: (u32, u32, f32, u64),
        commit_fence_id: u64,
        now_ms: u64,
        verified_score: CandidateScore,
    ) -> AdaptiveDecision {
        let old_active: RenderBackendCandidate = self.get_active_candidate();
        match self.get_mut_handoff().try_commit_at_frame_boundary(
            first_frame,
            current_frame,
            commit_fence_id,
            now_ms,
        ) {
            Ok(next_candidate) => {
                self.set_active_candidate(next_candidate);
                self.set_recommended_candidate(next_candidate);
                self.set_last_switch_ms(now_ms);
                self.set_has_switched_once(true);
                let cooldown_end: u64 = now_ms.saturating_add(self.get_config().get_cooldown_ms());
                self.set_cooldown_until_ms(cooldown_end);
                self.set_streak_candidate(None);
                self.set_streak_wins(0);
                self.set_sustained_miss_streak(0);
                let key: WinnerCacheKey = self.cache_key_for(verified_score.get_scene_profile());
                let entry: WinnerCacheEntry = WinnerCacheEntry::new(
                    next_candidate,
                    now_ms,
                    verified_score.get_p95_frame_ms(),
                    verified_score.get_p99_frame_ms(),
                    verified_score.get_missed_frame_ratio(),
                    verified_score.get_input_to_present_ms(),
                );
                self.get_mut_winner_cache().record(key, entry);
                self.set_last_decision_reason(REASON_HANDOFF_COMMITTED);
                AdaptiveDecision {
                    kind: AdaptiveDecisionKind::CommitHandoff,
                    active_candidate: next_candidate,
                    recommended_candidate: next_candidate,
                    applied: true,
                    reason: REASON_HANDOFF_COMMITTED,
                    preserve_last_valid_frame: false,
                    fault_tag: None,
                }
            }
            Err(_) => {
                self.set_streak_candidate(None);
                self.set_streak_wins(0);
                self.set_last_decision_reason(REASON_HANDOFF_ABORTED);
                AdaptiveDecision {
                    kind: AdaptiveDecisionKind::AbortHandoff,
                    active_candidate: old_active,
                    recommended_candidate: old_active,
                    applied: false,
                    reason: REASON_HANDOFF_ABORTED,
                    preserve_last_valid_frame: true,
                    fault_tag: None,
                }
            }
        }
    }

    /// Stage 5 (Fault Handling): handles hardware/surface/driver/thermal faults explicitly, excluding them from seamless-handoff success counts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router reference.
    /// - `FaultEventKind` - Explicit fault classification (`DeviceLost`, `SurfaceDestroyed`, `DriverSuspended`, `ThermalThrottled`).
    /// - `bool` - `true` when the host window remains valid and the last valid frame MUST be retained (never submitting a blank frame).
    /// - `u64` - Current monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `AdaptiveDecision` - Tagged fault response with immediate failover on `DeviceLost`.
    pub fn handle_fault(
        &mut self,
        fault: FaultEventKind,
        window_valid: bool,
        now_ms: u64,
    ) -> AdaptiveDecision {
        self.get_mut_handoff().abort_for_fault();
        self.get_mut_tagged_fault_events().push((now_ms, fault));
        self.set_streak_candidate(None);
        self.set_streak_wins(0);
        let retain_frame: bool = window_valid && fault != FaultEventKind::SurfaceDestroyed;
        self.set_last_valid_frame_retained(retain_frame);
        match fault {
            FaultEventKind::DeviceLost => {
                let current: RenderBackendCandidate = self.get_active_candidate();
                let next: RenderBackendCandidate = self
                    .get_host_profile()
                    .best_available_candidate(Some(current));
                self.set_active_candidate(next);
                self.set_recommended_candidate(next);
                self.set_last_switch_ms(now_ms);
                self.set_has_switched_once(true);
                let cooldown_end: u64 = now_ms.saturating_add(self.get_config().get_cooldown_ms());
                self.set_cooldown_until_ms(cooldown_end);
                let next_faults: u64 = self.get_fault_failover_count().saturating_add(1);
                self.set_fault_failover_count(next_faults);
                self.set_last_decision_reason(REASON_FAULT_DEVICE_LOST);
                AdaptiveDecision {
                    kind: AdaptiveDecisionKind::FaultFailover,
                    active_candidate: next,
                    recommended_candidate: next,
                    applied: true,
                    reason: REASON_FAULT_DEVICE_LOST,
                    preserve_last_valid_frame: retain_frame,
                    fault_tag: Some(fault),
                }
            }
            FaultEventKind::SurfaceDestroyed
            | FaultEventKind::DriverSuspended
            | FaultEventKind::ThermalThrottled => {
                let active: RenderBackendCandidate = self.get_active_candidate();
                let reason: &'static str = match fault {
                    FaultEventKind::SurfaceDestroyed => REASON_FAULT_SURFACE_DESTROYED,
                    FaultEventKind::DriverSuspended => REASON_FAULT_DRIVER_SUSPENDED,
                    FaultEventKind::ThermalThrottled => REASON_FAULT_THERMAL_THROTTLED,
                    FaultEventKind::DeviceLost => REASON_FAULT_DEVICE_LOST,
                };
                self.set_last_decision_reason(reason);
                AdaptiveDecision {
                    kind: AdaptiveDecisionKind::FaultFailover,
                    active_candidate: active,
                    recommended_candidate: active,
                    applied: false,
                    reason,
                    preserve_last_valid_frame: retain_frame,
                    fault_tag: Some(fault),
                }
            }
        }
    }

    /// Captures a compact serializable telemetry snapshot of the router and handoff coordinator state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `AdaptiveRouterSnapshot` - Snapshot embedded inside `AdaptiveFrameMetrics`.
    #[must_use]
    pub fn snapshot(&self) -> AdaptiveRouterSnapshot {
        let last_fault: Option<FaultEventKind> = self
            .get_tagged_fault_events()
            .last()
            .map(|(_, kind): &(u64, FaultEventKind)| *kind);
        AdaptiveRouterSnapshot {
            active_candidate: self.get_active_candidate(),
            recommended_candidate: self.get_recommended_candidate(),
            switch_mode: self.get_config().get_switch_mode(),
            handoff_stage: self.get_handoff().get_stage(),
            seamless_handoff_successes: self.get_handoff().get_seamless_success_count(),
            handoff_aborts: self.get_handoff().get_abort_count(),
            fault_failovers: self.get_fault_failover_count(),
            probe_runs: self.get_probe_runs(),
            probe_skips_no_headroom: self.get_probe_skips_no_headroom(),
            cache_hits: self.get_cache_hits(),
            recommendations_logged: self.get_recommendations_logged(),
            has_tagged_fault: last_fault.is_some(),
            last_fault_kind: last_fault.unwrap_or(FaultEventKind::DeviceLost),
        }
    }

    /// Returns the candidate currently accumulating consecutive wins, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `Option<RenderBackendCandidate>` - Candidate on an active win streak.
    #[must_use]
    pub fn streak_candidate_value(&self) -> Option<RenderBackendCandidate> {
        let Self {
            streak_candidate, ..
        } = *self;
        streak_candidate
    }
}

/// Default EWMA-calibrated cost model baselines matching Apple Silicon / modern desktop profiles.
impl Default for ExecutionCostModel {
    /// Creates calibrated default microsecond cost parameters with `ewma_alpha = 0.15`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `ExecutionCostModel`.
    fn default() -> Self {
        Self {
            c_node_us: 0.18,
            c_text_us: 1.20,
            c_pack_us: 0.06,
            tau_sched_us: 22.0,
            tau_disp_us: 85.0,
            tau_lvl_us: 6.5,
            g_node_us: 0.015,
            bw_up_bytes_per_us: 16_000.0,
            tau_merge_us: 12.0,
            ewma_alpha: EXEC_EWMA_ALPHA,
            observed_samples: 0,
        }
    }
}

/// Analytical cost evaluation and online EWMA calibration for `ExecutionCostModel`.
impl ExecutionCostModel {
    /// Computes the Amdahl-bounded parallel speedup factor `S_par(n, W)`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of independent work items (`N`).
    /// - `usize` - Available worker threads (`W`).
    ///
    /// # Returns
    ///
    /// - `f64` - Effective parallel speedup factor `>= 1.0`.
    #[must_use]
    pub fn parallel_speedup(item_count: usize, worker_threads: usize) -> f64 {
        let workers: f64 = (worker_threads.max(1)) as f64;
        if workers <= 1.0 || item_count <= 32 {
            return 1.0;
        }
        let work_cap: f64 = ((item_count as f64) / 32.0).max(1.0);
        let eff_workers: f64 = workers.min(work_cap).max(1.0);
        let serial_fraction: f64 = 0.12;
        (1.0 / (serial_fraction + (1.0 - serial_fraction) / eff_workers)).max(1.0)
    }

    /// Evaluates predicted execution costs in microseconds across all 4 `ExecutionLane` modes.
    ///
    /// # Arguments
    ///
    /// - `ExecutionWorkloadFeatures` - Current frame scene workload features.
    ///
    /// # Returns
    ///
    /// - `ExecutionCostEstimate` - Predicted microsecond costs and optimal eligible lane.
    #[must_use]
    pub fn estimate(&self, workload: ExecutionWorkloadFeatures) -> ExecutionCostEstimate {
        let nd: f64 = workload.get_dirty_nodes() as f64;
        let dirty_count: usize = workload.get_dirty_nodes();
        let repack_count: usize = if dirty_count < PARALLEL_LAYOUT_TREE_THRESHOLD {
            dirty_count.min(workload.get_visible_nodes())
        } else {
            workload.get_visible_nodes()
        };
        let nv: f64 = repack_count as f64;
        let depth: f64 = (workload.get_tree_depth().max(1)) as f64;
        let ns: f64 = workload.get_gpu_eligible_nodes() as f64;
        let chrome_n: f64 = workload.get_cpu_chrome_nodes() as f64;
        let b_delta: f64 = workload.get_dirty_upload_bytes() as f64;
        let text_ratio: f64 = workload.get_wrapping_text_ratio().clamp(0.0, 1.0);
        let workers: usize = workload.get_worker_threads().max(1);
        let per_dirty_us: f64 = self.get_c_node_us() + text_ratio * self.get_c_text_us();
        let cpu_serial_us: f64 = nd * per_dirty_us + nv * self.get_c_pack_us();
        let s_dirty: f64 = Self::parallel_speedup(dirty_count, workers);
        let s_vis: f64 = Self::parallel_speedup(repack_count, workers);
        let cpu_parallel_us: f64 = if workers > 1 && dirty_count >= PARALLEL_LAYOUT_TREE_THRESHOLD {
            self.get_tau_sched_us()
                + (nd * per_dirty_us) / s_dirty
                + (nv * self.get_c_pack_us()) / s_vis
        } else {
            f64::INFINITY
        };
        let gpu_allowed: bool = workload.get_gpu_compute_available()
            && !workload.get_thermal_throttled()
            && workload.get_gpu_eligible_nodes() > 0;
        let bw: f64 = self.get_bw_up_bytes_per_us().max(64.0);
        let gpu_compute_us: f64 =
            if gpu_allowed && (workload.get_cpu_chrome_nodes() == 0 || ns >= nd) {
                self.get_tau_disp_us()
                    + depth * self.get_tau_lvl_us()
                    + ns * self.get_g_node_us()
                    + b_delta / bw
            } else {
                f64::INFINITY
            };
        let mixed_coexec_us: f64 = if gpu_allowed && workload.get_cpu_chrome_nodes() > 0 {
            let s_chrome: f64 = Self::parallel_speedup(workload.get_cpu_chrome_nodes(), workers);
            let cpu_chrome_us: f64 = if workers > 1 && workload.get_cpu_chrome_nodes() > 64 {
                self.get_tau_sched_us() + (chrome_n * per_dirty_us) / s_chrome
            } else {
                chrome_n * per_dirty_us
            };
            let gpu_sub_us: f64 = self.get_tau_disp_us()
                + depth * self.get_tau_lvl_us()
                + ns * self.get_g_node_us()
                + b_delta / bw;
            cpu_chrome_us.max(gpu_sub_us) + self.get_tau_merge_us()
        } else {
            f64::INFINITY
        };
        let mut best_lane: ExecutionLane = ExecutionLane::CpuSerial;
        let mut best_cost: f64 = cpu_serial_us;
        if cpu_parallel_us < best_cost {
            best_cost = cpu_parallel_us;
            best_lane = ExecutionLane::CpuParallel;
        }
        if gpu_compute_us < best_cost {
            best_cost = gpu_compute_us;
            best_lane = ExecutionLane::GpuCompute;
        }
        if mixed_coexec_us < best_cost {
            best_lane = ExecutionLane::MixedCoExec;
        }
        ExecutionCostEstimate {
            cpu_serial_us,
            cpu_parallel_us,
            gpu_compute_us,
            mixed_coexec_us,
            optimal_lane: best_lane,
        }
    }

    /// Returns the estimated cost in microseconds for a specific `lane`.
    ///
    /// # Arguments
    ///
    /// - `ExecutionCostEstimate` - Precomputed 4-lane cost estimate.
    /// - `ExecutionLane` - Lane to query.
    ///
    /// # Returns
    ///
    /// - `f64` - Predicted execution duration in microseconds.
    #[must_use]
    pub fn cost_for_lane(estimate: ExecutionCostEstimate, lane: ExecutionLane) -> f64 {
        match lane {
            ExecutionLane::CpuSerial => estimate.get_cpu_serial_us(),
            ExecutionLane::CpuParallel => estimate.get_cpu_parallel_us(),
            ExecutionLane::GpuCompute => estimate.get_gpu_compute_us(),
            ExecutionLane::MixedCoExec => estimate.get_mixed_coexec_us(),
        }
    }

    /// Assimilates an observed frame execution measurement using EWMA smoothing (`alpha = 0.15`).
    ///
    /// # Arguments
    ///
    /// - `ExecutionLane` - Lane that actually executed.
    /// - `f64` - Observed CPU execution duration in microseconds.
    /// - `f64` - Observed GPU compute duration in microseconds.
    /// - `ExecutionWorkloadFeatures` - Workload metrics for the observed frame.
    pub fn assimilate_ewma(
        &mut self,
        lane: ExecutionLane,
        observed_cpu_us: f64,
        observed_gpu_compute_us: f64,
        workload: ExecutionWorkloadFeatures,
    ) {
        let alpha: f64 = self.get_ewma_alpha().clamp(0.01, 0.5);
        match lane {
            ExecutionLane::CpuSerial | ExecutionLane::CpuParallel => {
                if observed_cpu_us.is_finite()
                    && observed_cpu_us > 0.0
                    && workload.get_dirty_nodes() > 0
                {
                    let eff_div: f64 = if lane == ExecutionLane::CpuParallel {
                        Self::parallel_speedup(
                            workload.get_dirty_nodes(),
                            workload.get_worker_threads().max(1),
                        )
                    } else {
                        1.0
                    };
                    let implied_per_node: f64 = ((observed_cpu_us * eff_div)
                        / (workload.get_dirty_nodes() as f64))
                        .clamp(0.02, 50.0);
                    let blended: f64 =
                        (1.0 - alpha) * self.get_c_node_us() + alpha * implied_per_node;
                    self.set_c_node_us(blended);
                }
            }
            ExecutionLane::GpuCompute | ExecutionLane::MixedCoExec => {
                if observed_gpu_compute_us.is_finite()
                    && observed_gpu_compute_us > 0.0
                    && workload.get_gpu_eligible_nodes() > 0
                {
                    let depth_us: f64 =
                        (workload.get_tree_depth().max(1) as f64) * self.get_tau_lvl_us();
                    let net_alu: f64 = (observed_gpu_compute_us - depth_us).max(1.0);
                    let implied_g_node: f64 =
                        (net_alu / (workload.get_gpu_eligible_nodes() as f64)).clamp(0.001, 5.0);
                    let blended: f64 =
                        (1.0 - alpha) * self.get_g_node_us() + alpha * implied_g_node;
                    self.set_g_node_us(blended);
                }
            }
        }
        self.set_observed_samples(self.get_observed_samples().wrapping_add(1));
    }
}

/// Default `AdaptiveExecutionRouter` starting conservatively in `ExecutionLane::CpuSerial`.
impl Default for AdaptiveExecutionRouter {
    /// Creates an `AdaptiveExecutionRouter` with calibrated EWMA defaults.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `AdaptiveExecutionRouter`.
    fn default() -> Self {
        Self {
            active_lane: ExecutionLane::CpuSerial,
            cost_model: ExecutionCostModel::default(),
            streak_lane: ExecutionLane::CpuSerial,
            streak_count: 0,
            last_switch_ms: 0,
            has_switched: false,
            backoff_until_ms: 0,
            backoff_level: 0,
            pre_switch_baseline_us: 0.0,
            awaiting_post_switch_check: false,
            consecutive_deadline_misses: 0,
            total_switches: 0,
            total_failovers: 0,
            total_regressions: 0,
            last_observed_cpu_us: 0.0,
            last_observed_gpu_compute_us: 0.0,
            last_observed_gpu_render_us: 0.0,
        }
    }
}

/// Hysteresis-gated lane evaluation, headroom probing, EWMA updates, and fault failover for `AdaptiveExecutionRouter`.
impl AdaptiveExecutionRouter {
    /// Returns `true` when background lane probing is permitted (`> 35%` frame headroom OR `>= 3` consecutive deadline misses).
    ///
    /// # Arguments
    ///
    /// - `f64` - Recent active frame duration in milliseconds.
    /// - `f64` - Target display frame interval in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when probing is allowed without risking stutter.
    #[must_use]
    pub fn can_probe(&self, recent_frame_ms: f64, target_interval_ms: f64) -> bool {
        if self.get_consecutive_deadline_misses() >= EXEC_PROBE_MISS_STREAK {
            return true;
        }
        if !target_interval_ms.is_finite() || target_interval_ms <= 0.0 {
            return false;
        }
        let headroom_ratio: f64 =
            (target_interval_ms - recent_frame_ms.max(0.0)) / target_interval_ms;
        headroom_ratio > EXEC_PROBE_HEADROOM_RATIO
    }

    /// Evaluates `workload` at monotonic timestamp `now_ms`, applying 15% gain, 5-streak, 300ms dwell, backoff, and immediate failover.
    ///
    /// # Arguments
    ///
    /// - `ExecutionWorkloadFeatures` - Current frame scene workload features.
    /// - `u64` - Monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `ExecutionRouterDecision` - Active execution lane and full cost-model telemetry.
    pub fn evaluate(
        &mut self,
        workload: ExecutionWorkloadFeatures,
        now_ms: u64,
    ) -> ExecutionRouterDecision {
        let estimate: ExecutionCostEstimate = self.get_cost_model().estimate(workload);
        let active: ExecutionLane = self.get_active_lane();
        let active_gpu_lane: bool = matches!(
            active,
            ExecutionLane::GpuCompute | ExecutionLane::MixedCoExec
        );
        if active_gpu_lane
            && (!workload.get_gpu_compute_available() || workload.get_thermal_throttled())
        {
            let fallback_lane: ExecutionLane = if workload.get_worker_threads() > 1 {
                ExecutionLane::CpuParallel
            } else {
                ExecutionLane::CpuSerial
            };
            self.set_active_lane(fallback_lane);
            self.set_streak_lane(fallback_lane);
            self.set_streak_count(0);
            self.set_last_switch_ms(now_ms);
            self.set_has_switched(true);
            self.set_awaiting_post_switch_check(false);
            self.set_total_failovers(self.get_total_failovers().wrapping_add(1));
            return ExecutionRouterDecision {
                active_lane: fallback_lane,
                best_candidate_lane: estimate.get_optimal_lane(),
                switched: true,
                fault_failover: true,
                estimate,
                candidate_streak: 0,
            };
        }
        let best_lane: ExecutionLane = estimate.get_optimal_lane();
        let active_cost: f64 = ExecutionCostModel::cost_for_lane(estimate, active);
        let best_cost: f64 = ExecutionCostModel::cost_for_lane(estimate, best_lane);
        let clears_gain_threshold: bool = best_lane != active
            && best_cost.is_finite()
            && (!active_cost.is_finite() || best_cost < EXEC_SWITCH_GAIN_RATIO * active_cost);
        if !clears_gain_threshold {
            self.set_streak_lane(active);
            self.set_streak_count(0);
            return ExecutionRouterDecision {
                active_lane: active,
                best_candidate_lane: best_lane,
                switched: false,
                fault_failover: false,
                estimate,
                candidate_streak: 0,
            };
        }
        if self.get_streak_lane() == best_lane {
            self.set_streak_count(self.get_streak_count().saturating_add(1));
        } else {
            self.set_streak_lane(best_lane);
            self.set_streak_count(1);
        }
        let streak_now: u32 = self.get_streak_count();
        let dwell_elapsed: bool = !self.get_has_switched()
            || now_ms.saturating_sub(self.get_last_switch_ms()) >= EXEC_MIN_DWELL_MS;
        let backoff_clear: bool = now_ms >= self.get_backoff_until_ms();
        if streak_now >= EXEC_REQUIRED_STREAK && dwell_elapsed && backoff_clear {
            self.set_pre_switch_baseline_us(if active_cost.is_finite() {
                active_cost
            } else {
                self.get_last_observed_cpu_us()
            });
            self.set_active_lane(best_lane);
            self.set_streak_lane(best_lane);
            self.set_streak_count(0);
            self.set_last_switch_ms(now_ms);
            self.set_has_switched(true);
            self.set_awaiting_post_switch_check(true);
            self.set_total_switches(self.get_total_switches().wrapping_add(1));
            return ExecutionRouterDecision {
                active_lane: best_lane,
                best_candidate_lane: best_lane,
                switched: true,
                fault_failover: false,
                estimate,
                candidate_streak: 0,
            };
        }
        ExecutionRouterDecision {
            active_lane: active,
            best_candidate_lane: best_lane,
            switched: false,
            fault_failover: false,
            estimate,
            candidate_streak: streak_now,
        }
    }

    /// Assimilates real CPU and GPU timing observations (`LAST_GPU_COMPUTE_NS`/`LAST_GPU_RENDER_NS`), triggering `1s -> 2s -> 4s` backoff on regression.
    ///
    /// # Arguments
    ///
    /// - `f64` - Observed CPU execution time in microseconds.
    /// - `u64` - Observed GPU compute time in nanoseconds.
    /// - `u64` - Observed GPU render time in nanoseconds.
    /// - `ExecutionWorkloadFeatures` - Workload features from the observed frame.
    /// - `bool` - True when the observed frame missed its display deadline.
    /// - `u64` - Monotonic timestamp in milliseconds.
    pub fn observe_frame(
        &mut self,
        observed_cpu_us: f64,
        observed_gpu_compute_ns: u64,
        observed_gpu_render_ns: u64,
        workload: ExecutionWorkloadFeatures,
        missed_deadline: bool,
        now_ms: u64,
    ) {
        let gpu_comp_us: f64 = (observed_gpu_compute_ns as f64) * 0.001;
        let gpu_rend_us: f64 = (observed_gpu_render_ns as f64) * 0.001;
        self.set_last_observed_cpu_us(observed_cpu_us);
        self.set_last_observed_gpu_compute_us(gpu_comp_us);
        self.set_last_observed_gpu_render_us(gpu_rend_us);
        if missed_deadline {
            self.set_consecutive_deadline_misses(
                self.get_consecutive_deadline_misses().saturating_add(1),
            );
        } else {
            self.set_consecutive_deadline_misses(0);
        }
        let active: ExecutionLane = self.get_active_lane();
        self.get_mut_cost_model()
            .assimilate_ewma(active, observed_cpu_us, gpu_comp_us, workload);
        if self.get_awaiting_post_switch_check() {
            self.set_awaiting_post_switch_check(false);
            let measured_us: f64 = match active {
                ExecutionLane::CpuSerial | ExecutionLane::CpuParallel => observed_cpu_us,
                ExecutionLane::GpuCompute => gpu_comp_us.max(observed_cpu_us),
                ExecutionLane::MixedCoExec => observed_cpu_us.max(gpu_comp_us),
            };
            let baseline: f64 = self.get_pre_switch_baseline_us();
            if baseline > 0.0 && measured_us > baseline * 1.10 {
                let next_level: u32 = self.get_backoff_level().min(2);
                let shift: u32 = next_level;
                let backoff_ms: u64 = (EXEC_BACKOFF_BASE_MS << shift).min(EXEC_BACKOFF_MAX_MS);
                self.set_backoff_until_ms(now_ms.saturating_add(backoff_ms));
                self.set_backoff_level(next_level.saturating_add(1).min(2));
                self.set_total_regressions(self.get_total_regressions().wrapping_add(1));
            } else {
                self.set_backoff_level(0);
            }
        }
    }

    /// Triggers an immediate non-hysteresis failover off GPU lanes upon hardware `DeviceLost` or thermal fault.
    ///
    /// # Arguments
    ///
    /// - `usize` - Available CPU worker threads (`>= 1`).
    /// - `u64` - Monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `ExecutionLane` - Newly active safe CPU execution lane.
    pub fn trigger_gpu_fault_failover(
        &mut self,
        worker_threads: usize,
        now_ms: u64,
    ) -> ExecutionLane {
        let fallback_lane: ExecutionLane = if worker_threads > 1 {
            ExecutionLane::CpuParallel
        } else {
            ExecutionLane::CpuSerial
        };
        self.set_active_lane(fallback_lane);
        self.set_streak_lane(fallback_lane);
        self.set_streak_count(0);
        self.set_last_switch_ms(now_ms);
        self.set_has_switched(true);
        self.set_awaiting_post_switch_check(false);
        self.set_total_failovers(self.get_total_failovers().wrapping_add(1));
        fallback_lane
    }
}

/// Default `100%` maximum-quality `FrameBudgetStabilizer`.
impl Default for FrameBudgetStabilizer {
    /// Creates a `FrameBudgetStabilizer` locked at `1.0` (`100%` maximum visual quality) with `FRAME_BUDGET_MIN_SCALE_GPU` floor.
    ///
    /// # Returns
    ///
    /// - `Self` - Default frame-budget stabilizer.
    fn default() -> Self {
        Self::with_min_scale(FRAME_BUDGET_MIN_SCALE_GPU)
    }
}

/// Hysteresis-guarded EWMA + p95 frame-budget stabilization for `FrameBudgetStabilizer`.
impl FrameBudgetStabilizer {
    /// Creates a `FrameBudgetStabilizer` initialized at `1.0` maximum quality with explicit `min_scale` floor.
    ///
    /// # Arguments
    ///
    /// - `f32` - Minimum allowed offscreen 3D/water resolution scale floor (`0.35..=1.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized frame-budget stabilizer.
    #[must_use]
    pub fn with_min_scale(min_scale: f32) -> Self {
        let clamped_min: f32 = if min_scale.is_finite() {
            min_scale.clamp(0.35, 1.0)
        } else {
            FRAME_BUDGET_MIN_SCALE_GPU
        };
        Self {
            window_wall_ms: [0.0; FRAME_BUDGET_WINDOW_SAMPLES],
            window_work_ms: [0.0; FRAME_BUDGET_WINDOW_SAMPLES],
            sample_count: 0,
            write_idx: 0,
            ewma_frame_ms: 0.0,
            p95_frame_ms: 0.0,
            ewma_work_ms: 0.0,
            p95_work_ms: 0.0,
            target_hz: HIGH_REFRESH_DEFAULT_HZ,
            workload_scale: 1.0,
            min_scale: clamped_min,
            over_budget_streak: 0,
            under_budget_streak: 0,
            cooldown_frames: 0,
            recovery_backoff: 1,
            total_frames: 0,
        }
    }

    /// Quantizes `raw_scale` onto `FRAME_BUDGET_SCALE_STEP` (`5%`) increments clamped to `[min_scale, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Unquantized workload scale.
    /// - `f32` - Minimum workload scale floor.
    ///
    /// # Returns
    ///
    /// - `f32` - Quantized scale within `[min_scale, 1.0]`.
    #[must_use]
    fn quantize_scale(raw_scale: f32, min_scale: f32) -> f32 {
        let stepped: f32 = (raw_scale / FRAME_BUDGET_SCALE_STEP).round() * FRAME_BUDGET_SCALE_STEP;
        stepped.clamp(min_scale, 1.0)
    }

    /// Computes exact 95th-percentile value from the first `count` entries of `samples` on the stack with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&[f32; FRAME_BUDGET_WINDOW_SAMPLES]` - Fixed ring sample array.
    /// - `usize` - Number of valid populated entries (`1..=FRAME_BUDGET_WINDOW_SAMPLES`).
    ///
    /// # Returns
    ///
    /// - `f32` - Exact 95th-percentile sample in milliseconds.
    #[must_use]
    fn compute_window_p95(samples: &[f32; FRAME_BUDGET_WINDOW_SAMPLES], count: usize) -> f32 {
        let active: usize = count.min(FRAME_BUDGET_WINDOW_SAMPLES);
        if active == 0 {
            return 0.0;
        }
        let mut sorted: [f32; FRAME_BUDGET_WINDOW_SAMPLES] = *samples;
        let slice: &mut [f32] = &mut sorted[..active];
        slice.sort_unstable_by(f32::total_cmp);
        let p95_idx: usize = ((active.saturating_sub(1)).saturating_mul(95) + 50) / 100;
        slice[p95_idx.min(active.saturating_sub(1))]
    }

    /// Resets transient streak and cooldown counters after a major viewport resize or route transition so quality recovers immediately when load drops.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame-budget stabilizer.
    pub fn on_viewport_or_route_changed(&mut self) {
        self.set_over_budget_streak(0);
        self.set_under_budget_streak(0);
        self.set_cooldown_frames(0);
        self.set_recovery_backoff(1);
    }

    /// Restores full `1.0` (`100%` maximum visual quality) and clears sliding-window telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame-budget stabilizer.
    pub fn reset_to_max_quality(&mut self) {
        let Self {
            window_wall_ms,
            window_work_ms,
            ..
        } = self;
        window_wall_ms.fill(0.0);
        window_work_ms.fill(0.0);
        self.set_sample_count(0);
        self.set_write_idx(0);
        self.set_ewma_frame_ms(0.0);
        self.set_p95_frame_ms(0.0);
        self.set_ewma_work_ms(0.0);
        self.set_p95_work_ms(0.0);
        self.set_workload_scale(1.0);
        self.set_over_budget_streak(0);
        self.set_under_budget_streak(0);
        self.set_cooldown_frames(0);
        self.set_recovery_backoff(1);
    }

    /// Observes completed frame wall-clock duration `wall_ms` and active CPU/GPU execution duration `work_ms` against live `device_max_hz` and returns the stabilized offscreen 3D/water workload scale in `[min_scale, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame-budget stabilizer.
    /// - `f32` - Real wall-clock frame interval in milliseconds (`dt * 1000.0`).
    /// - `f32` - Observed active CPU/GPU execution time in milliseconds (`0.0` when unobservable).
    /// - `f32` - Live maximum hardware display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `f32` - Stabilized offscreen workload resolution scale (`1.0` whenever within budget).
    pub fn record_frame(&mut self, wall_ms: f32, work_ms: f32, device_max_hz: f32) -> f32 {
        let safe_hz: f32 = if device_max_hz.is_finite() && device_max_hz >= MIN_REFRESH_RATE_HZ {
            device_max_hz
        } else {
            self.get_target_hz().max(MIN_REFRESH_RATE_HZ)
        };
        let budget_ms: f32 = 1000.0 / safe_hz;
        let safe_wall: f32 = if wall_ms.is_finite() && wall_ms > 0.0 {
            wall_ms.clamp(0.01, 250.0)
        } else {
            budget_ms
        };
        let safe_work: f32 = if work_ms.is_finite() && work_ms > 0.0 {
            work_ms.clamp(0.01, 250.0)
        } else {
            0.0
        };
        let idx: usize = (self.get_write_idx() as usize) % FRAME_BUDGET_WINDOW_SAMPLES;
        let next_count: u32 = self
            .get_sample_count()
            .saturating_add(1)
            .min(FRAME_BUDGET_WINDOW_SAMPLES as u32);
        let (p95_wall, p95_work): (f32, f32) = {
            let Self {
                window_wall_ms,
                window_work_ms,
                ..
            } = self;
            window_wall_ms[idx] = safe_wall;
            window_work_ms[idx] = safe_work;
            (
                Self::compute_window_p95(window_wall_ms, next_count as usize),
                Self::compute_window_p95(window_work_ms, next_count as usize),
            )
        };
        let prev_total: u64 = self.get_total_frames();
        let next_ewma_wall: f32 = if prev_total == 0 {
            safe_wall
        } else {
            self.get_ewma_frame_ms() * (1.0 - FRAME_BUDGET_EWMA_ALPHA)
                + safe_wall * FRAME_BUDGET_EWMA_ALPHA
        };
        let next_ewma_work: f32 = if safe_work <= 0.0 {
            self.get_ewma_work_ms() * (1.0 - FRAME_BUDGET_EWMA_ALPHA)
        } else if prev_total == 0 || self.get_ewma_work_ms() <= 0.0 {
            safe_work
        } else {
            self.get_ewma_work_ms() * (1.0 - FRAME_BUDGET_EWMA_ALPHA)
                + safe_work * FRAME_BUDGET_EWMA_ALPHA
        };
        self.set_sample_count(next_count);
        self.set_write_idx(((idx + 1) % FRAME_BUDGET_WINDOW_SAMPLES) as u8);
        self.set_ewma_frame_ms(next_ewma_wall);
        self.set_p95_frame_ms(p95_wall);
        self.set_ewma_work_ms(next_ewma_work);
        self.set_p95_work_ms(p95_work);
        self.set_target_hz(safe_hz);
        self.set_total_frames(prev_total.saturating_add(1));
        if self.get_cooldown_frames() > 0 {
            self.set_cooldown_frames(self.get_cooldown_frames().saturating_sub(1));
        }
        let has_work_signal: bool = next_ewma_work > 0.05;
        let work_healthy: bool = has_work_signal
            && next_ewma_work <= budget_ms * FRAME_BUDGET_WORK_RECOVER_RATIO
            && p95_work <= budget_ms * FRAME_BUDGET_WORK_OVER_RATIO;
        let over_wall: bool = !work_healthy
            && (next_ewma_wall > budget_ms * FRAME_BUDGET_WALL_OVER_RATIO
                || p95_wall > budget_ms * FRAME_BUDGET_P95_OVER_RATIO);
        let over_work: bool = has_work_signal
            && (next_ewma_work > budget_ms * FRAME_BUDGET_WORK_OVER_RATIO
                || p95_work > budget_ms * FRAME_BUDGET_WALL_OVER_RATIO);
        let under_wall: bool = work_healthy
            || (next_ewma_wall <= budget_ms * FRAME_BUDGET_WALL_RECOVER_RATIO
                && p95_wall <= budget_ms * FRAME_BUDGET_P95_RECOVER_RATIO);
        let under_work: bool = !has_work_signal
            || (next_ewma_work <= budget_ms * FRAME_BUDGET_WORK_RECOVER_RATIO
                && p95_work <= budget_ms * FRAME_BUDGET_WORK_OVER_RATIO);
        let cur_scale: f32 = self.get_workload_scale();
        let min_scale: f32 = self.get_min_scale();
        if over_wall || over_work {
            let next_over: u32 = self.get_over_budget_streak().saturating_add(1);
            self.set_over_budget_streak(next_over);
            self.set_under_budget_streak(0);
            if next_over >= FRAME_BUDGET_DOWN_STREAK
                && self.get_cooldown_frames() == 0
                && cur_scale > min_scale + 0.001
            {
                let wall_ratio: f32 = (next_ewma_wall / budget_ms).max(1.0);
                let work_ratio: f32 = if has_work_signal {
                    (next_ewma_work / (budget_ms * FRAME_BUDGET_WORK_OVER_RATIO)).max(1.0)
                } else {
                    1.0
                };
                let worst_ratio: f32 = wall_ratio.max(work_ratio);
                let raw_drop: f32 =
                    ((worst_ratio - 1.0) * 0.45).clamp(FRAME_BUDGET_SCALE_STEP, 0.15);
                let next_scale: f32 = Self::quantize_scale(cur_scale - raw_drop, min_scale);
                self.set_workload_scale(next_scale);
                self.set_over_budget_streak(0);
                self.set_cooldown_frames(FRAME_BUDGET_DOWN_COOLDOWN);
                self.set_recovery_backoff(
                    self.get_recovery_backoff()
                        .saturating_mul(2)
                        .min(FRAME_BUDGET_MAX_RECOVERY_BACKOFF),
                );
            }
        } else if cur_scale < 0.999 && under_wall && under_work {
            let next_under: u32 = self.get_under_budget_streak().saturating_add(1);
            self.set_under_budget_streak(next_under);
            self.set_over_budget_streak(0);
            let required_up: u32 =
                FRAME_BUDGET_UP_STREAK.saturating_mul(self.get_recovery_backoff().max(1));
            if next_under >= required_up && self.get_cooldown_frames() == 0 {
                let next_scale: f32 =
                    Self::quantize_scale(cur_scale + FRAME_BUDGET_SCALE_STEP, min_scale);
                self.set_workload_scale(next_scale);
                self.set_under_budget_streak(0);
                self.set_cooldown_frames(FRAME_BUDGET_UP_COOLDOWN);
                let next_backoff: u32 = if next_scale >= 0.999 {
                    1
                } else {
                    (self.get_recovery_backoff() / 2).max(1)
                };
                self.set_recovery_backoff(next_backoff);
            }
        } else {
            self.set_over_budget_streak(0);
        }
        self.get_workload_scale()
    }
}
