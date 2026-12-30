use super::*;

/// Lock-free `GlobalAlloc` forwarding to `System` with zero-overhead atomic counting inside `VerifyAllocGuard`.
unsafe impl GlobalAlloc for VerifyCountingAllocator {
    /// Allocates memory through `System`, incrementing `VERIFY_ALLOC_COUNT` only while a guard is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Allocator reference.
    /// - `Layout` - Requested memory layout.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Allocated block pointer or null on OOM.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !VERIFY_ALLOCATOR_INSTALLED.load(Ordering::Relaxed) {
            VERIFY_ALLOCATOR_INSTALLED.store(true, Ordering::Release);
        }
        if VERIFY_ALLOC_ACTIVE_DEPTH.load(Ordering::Relaxed) > 0 {
            let _: u64 = VERIFY_ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    /// Deallocates memory through `System`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Allocator reference.
    /// - `*mut u8` - Previously allocated pointer.
    /// - `Layout` - Matching memory layout.
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    /// Allocates zeroed memory through `System`, incrementing `VERIFY_ALLOC_COUNT` while a guard is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Allocator reference.
    /// - `Layout` - Requested memory layout.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Zeroed memory pointer or null on OOM.
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if !VERIFY_ALLOCATOR_INSTALLED.load(Ordering::Relaxed) {
            VERIFY_ALLOCATOR_INSTALLED.store(true, Ordering::Release);
        }
        if VERIFY_ALLOC_ACTIVE_DEPTH.load(Ordering::Relaxed) > 0 {
            let _: u64 = VERIFY_ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc_zeroed(layout) }
    }

    /// Reallocates memory through `System`, counting the operation when a guard is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Allocator reference.
    /// - `*mut u8` - Existing block pointer.
    /// - `Layout` - Old memory layout.
    /// - `usize` - Requested new byte size.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - Reallocated block pointer or null on OOM.
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if !VERIFY_ALLOCATOR_INSTALLED.load(Ordering::Relaxed) {
            VERIFY_ALLOCATOR_INSTALLED.store(true, Ordering::Release);
        }
        if VERIFY_ALLOC_ACTIVE_DEPTH.load(Ordering::Relaxed) > 0 {
            let _: u64 = VERIFY_ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// Scoped preservation of the live reactive runtime on single-threaded targets.
#[cfg(target_arch = "wasm32")]
/// Inherent implementation of [`VerifyReactivePreserveGuard`].
impl VerifyReactivePreserveGuard {
    /// Suppresses reactive runtime resets performed by headless probes.
    ///
    /// # Returns
    ///
    /// - `Self` - Active preservation guard.
    #[must_use]
    pub(crate) fn enter() -> Self {
        let _: Result<(), _> =
            VERIFY_PRESERVE_REACTIVE_RUNTIME.try_with(|preserve: &Cell<bool>| preserve.set(true));
        Self
    }
}

/// Restores normal probe reset behavior when live preservation ends.
#[cfg(target_arch = "wasm32")]
/// Implements [`Drop`] for [`VerifyReactivePreserveGuard`].
impl Drop for VerifyReactivePreserveGuard {
    /// Re-enables reactive runtime resets for subsequent headless probes.
    fn drop(&mut self) {
        let _: Result<(), _> =
            VERIFY_PRESERVE_REACTIVE_RUNTIME.try_with(|preserve: &Cell<bool>| preserve.set(false));
    }
}

/// Scoped allocation measurement helpers for `VerifyAllocGuard`.
impl VerifyAllocGuard {
    /// Enters an active allocation counting scope.
    ///
    /// # Returns
    ///
    /// - `Self` - Active allocation guard.
    #[must_use]
    pub fn enter() -> Self {
        let _: usize = VERIFY_ALLOC_ACTIVE_DEPTH.fetch_add(1, Ordering::AcqRel);
        let start_allocs: u64 = VERIFY_ALLOC_COUNT.load(Ordering::Acquire);
        Self { start_allocs }
    }

    /// Returns the exact number of heap allocations executed since this guard entered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active allocation guard reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Exact allocation delta.
    #[must_use]
    pub fn elapsed_allocs(&self) -> u64 {
        let Self { start_allocs } = self;
        VERIFY_ALLOC_COUNT
            .load(Ordering::Acquire)
            .saturating_sub(*start_allocs)
    }
}

/// Decrements active allocation guard depth when `VerifyAllocGuard` exits scope.
impl Drop for VerifyAllocGuard {
    /// Releases this allocation counting scope cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guard being dropped.
    fn drop(&mut self) {
        let _: usize = VERIFY_ALLOC_ACTIVE_DEPTH.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Panic-safe blocking mutex acquisition for `VerifyRunLockGuard`.
impl VerifyRunLockGuard {
    /// Acquires exclusive in-process verification ownership using a blocking mutex, recovering cleanly from lock poison.
    ///
    /// # Returns
    ///
    /// - `Self` - Active run lock guard.
    #[must_use]
    pub(crate) fn acquire() -> Self {
        let mutex: &'static Mutex<()> = VERIFY_PROTOCOL_RUN_MUTEX.get_or_init(|| Mutex::new(()));
        let guard: MutexGuard<'static, ()> = mutex.lock().unwrap_or_else(PoisonError::into_inner);
        Self { _guard: guard }
    }
}

/// Constructors and accessors for `MeasuredValue<ValueType>`.
impl<ValueType> MeasuredValue<ValueType> {
    /// Wraps a genuinely measured value.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Real observed metric value.
    ///
    /// # Returns
    ///
    /// - `Self` - `MeasuredValue::Measured` variant.
    #[must_use]
    pub fn measured(value: ValueType) -> Self {
        Self::Measured { value }
    }

    /// Constructs an unobservable metric carrying an explicit diagnostic reason.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-empty reason explaining why the metric could not be observed.
    ///
    /// # Returns
    ///
    /// - `Self` - `MeasuredValue::Unobservable` variant.
    #[must_use]
    pub fn unobservable(reason: &str) -> Self {
        Self::Unobservable {
            reason: reason.to_string(),
        }
    }

    /// Returns `true` when this metric holds a genuine measured value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric envelope reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff `Measured`.
    #[must_use]
    pub fn is_measured(&self) -> bool {
        matches!(self, Self::Measured { .. })
    }

    /// Returns a reference to the measured value if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric envelope reference.
    ///
    /// # Returns
    ///
    /// - `Option<&ValueType>` - Borrowed value when `Measured`, or `None` when `Unobservable`.
    #[must_use]
    pub fn as_measured(&self) -> Option<&ValueType> {
        match self {
            Self::Measured { value } => Some(value),
            Self::Unobservable { .. } => None,
        }
    }

    /// Returns the unobservable reason string when this metric is `Unobservable`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Metric envelope reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Reason slice when `Unobservable`, or `None` when `Measured`.
    #[must_use]
    pub fn unobservable_reason(&self) -> Option<&str> {
        match self {
            Self::Measured { .. } => None,
            Self::Unobservable { reason } => Some(reason.as_str()),
        }
    }
}

/// Parsing and suite-membership helpers for `VerifySuiteFilter`.
impl VerifySuiteFilter {
    /// Returns the canonical lowercase CLI/protocol string for this filter.
    ///
    /// # Arguments
    ///
    /// - `Self` - Suite filter value.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical lowercase suite selector string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => VERIFY_SUITE_ALL,
            Self::Ui => VERIFY_SUITE_UI,
            Self::Interaction => VERIFY_SUITE_INTERACTION,
            Self::Perf => VERIFY_SUITE_PERF,
            Self::Visual => VERIFY_SUITE_VISUAL,
            Self::ThreeD => VERIFY_SUITE_3D,
            Self::DynamicUi => VERIFY_SUITE_DYNAMIC_UI,
        }
    }

    /// Parses a case-insensitive suite selector string (`all|ui|interaction|perf|visual|3d|dynamic_ui`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw suite selector string.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed suite filter or `None` if unknown.
    #[must_use]
    pub fn parse_filter(raw: &str) -> Option<Self> {
        let lower: String = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            VERIFY_SUITE_ALL => Some(Self::All),
            VERIFY_SUITE_UI => Some(Self::Ui),
            VERIFY_SUITE_INTERACTION => Some(Self::Interaction),
            VERIFY_SUITE_PERF => Some(Self::Perf),
            VERIFY_SUITE_VISUAL => Some(Self::Visual),
            VERIFY_SUITE_3D => Some(Self::ThreeD),
            VERIFY_SUITE_DYNAMIC_UI | VERIFY_SUITE_DYNAMIC_UI_ALIAS => Some(Self::DynamicUi),
            _ => None,
        }
    }

    /// Returns `true` when Suite 1 (`ui_consistency`) should execute.
    ///
    /// # Arguments
    ///
    /// - `Self` - Suite filter value.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether UI consistency runs.
    #[must_use]
    pub const fn includes_ui(self) -> bool {
        matches!(self, Self::All | Self::Ui | Self::DynamicUi)
    }

    /// Returns `true` when the dynamic UI sandbox and observability probe should execute.
    ///
    /// # Arguments
    ///
    /// - `Self` - Suite filter value.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether dynamic UI verification runs.
    #[must_use]
    pub const fn includes_dynamic_ui(self) -> bool {
        matches!(self, Self::All | Self::DynamicUi)
    }

    /// Returns `true` when Suite 2 (`interaction_logic`) should execute.
    ///
    /// # Arguments
    ///
    /// - `Self` - Suite filter value.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether interaction logic runs.
    #[must_use]
    pub const fn includes_interaction(self) -> bool {
        matches!(self, Self::All | Self::Interaction | Self::ThreeD)
    }

    /// Returns `true` when Suite 3 (`perf_non_regression`) should execute.
    ///
    /// # Arguments
    ///
    /// - `Self` - Suite filter value.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether performance non-regression runs.
    #[must_use]
    pub const fn includes_perf(self) -> bool {
        matches!(self, Self::All | Self::Perf)
    }

    /// Returns `true` when Suite 4 (`visual_quality`) should execute.
    ///
    /// # Arguments
    ///
    /// - `Self` - Suite filter value.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether visual quality runs.
    #[must_use]
    pub const fn includes_visual(self) -> bool {
        matches!(self, Self::All | Self::Visual | Self::ThreeD)
    }
}

/// Optional artifact accessor for `VerifyFailure`.
impl VerifyFailure {
    /// Returns the optional fail-only diagnostic artifact path slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Failure record reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Artifact file path when attached.
    #[must_use]
    pub fn diagnostic_artifact_value(&self) -> Option<&str> {
        let Self {
            diagnostic_artifact,
            ..
        } = self;
        diagnostic_artifact.as_deref()
    }
}

/// Truthful skipped default for `UiConsistencySuiteReport` containing zero fake measurements.
impl Default for UiConsistencySuiteReport {
    /// Returns a skipped `UiConsistencySuiteReport` with all metrics explicitly `Unobservable`.
    ///
    /// # Returns
    ///
    /// - `Self` - Skipped UI consistency suite report.
    fn default() -> Self {
        Self {
            status: VerifySuiteStatus::Skipped,
            elapsed_ms: 0,
            anomaly_error_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            anomaly_warning_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            overlap_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            clipping_overflow_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            blur_zorder_violation_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            theme_pairs_checked: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            min_wcag_contrast_ratio: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            single_fullscreen_button_violations: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
            orphan_input_button_violations: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
            interior_blank_void_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
        }
    }
}

/// Truthful skipped default for `InteractionLogicSuiteReport` containing zero fake measurements.
impl Default for InteractionLogicSuiteReport {
    /// Returns a skipped `InteractionLogicSuiteReport` with all metrics explicitly `Unobservable`.
    ///
    /// # Returns
    ///
    /// - `Self` - Skipped interaction logic suite report.
    fn default() -> Self {
        Self {
            status: VerifySuiteStatus::Skipped,
            elapsed_ms: 0,
            hover_invariance_violations: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            route_pre_reveal_violations: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            smooth_scroll_continuity_violations: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
            scrollbar_grab_max_jump_px: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            webview_frame0_native_dispatches: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
            portal_pointer_move_max_rgb_drift: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
            boost_3d_dropout_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            npc_3d_deadlock_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            fullscreen_parity_violations: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            fullscreen_close_click_failures: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
        }
    }
}

/// Truthful skipped default for `PerfNonRegressionSuiteReport` containing zero fake measurements.
impl Default for PerfNonRegressionSuiteReport {
    /// Returns a skipped `PerfNonRegressionSuiteReport` with all metrics explicitly `Unobservable`.
    ///
    /// # Returns
    ///
    /// - `Self` - Skipped performance suite report.
    fn default() -> Self {
        Self {
            status: VerifySuiteStatus::Skipped,
            elapsed_ms: 0,
            frame_latency_p50_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            frame_latency_p95_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            frame_latency_p99_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            cold_ttff_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            steady_state_alloc_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            idle_live_fps: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            idle_present_fps: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            idle_redraw_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            idle_cpu_percent: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            idle_rss_bytes: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            long_scroll_latency_p95_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            soak_frames_completed: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            soak_live_node_drift: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            soak_latency_p95_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            fullscreen_open_p95_ms: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            fullscreen_idle_redraw_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            fullscreen_full_viewport_blur_count: MeasuredValue::unobservable(
                VERIFY_REASON_SUITE_SKIPPED,
            ),
        }
    }
}

/// Truthful skipped default for `VisualQualitySuiteReport` containing zero fake measurements.
impl Default for VisualQualitySuiteReport {
    /// Returns a skipped `VisualQualitySuiteReport` with all metrics explicitly `Unobservable`.
    ///
    /// # Returns
    ///
    /// - `Self` - Skipped visual quality suite report.
    fn default() -> Self {
        Self {
            status: VerifySuiteStatus::Skipped,
            elapsed_ms: 0,
            hidpi_sharpness_score: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            wcag_contrast_floor: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            temporal_3d_flicker_variance: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            reference_ssim: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            reference_psnr_db: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            gpu_validation_errors: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            console_errors: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
            stale_ghost_pixel_count: MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED),
        }
    }
}

/// Canonical default regression tolerances for `VerifyBaselineTolerances`.
impl Default for VerifyBaselineTolerances {
    /// Returns canonical `EuvVerifyProtocol v1` non-regression tolerances.
    ///
    /// # Returns
    ///
    /// - `Self` - Canonical tolerances.
    fn default() -> Self {
        Self {
            latency_regression_pct: VERIFY_DEFAULT_LATENCY_REGRESSION_PCT,
            max_steady_state_allocs: VERIFY_DEFAULT_MAX_STEADY_STATE_ALLOCS,
            min_wcag_contrast_ratio: VERIFY_DEFAULT_MIN_WCAG_CONTRAST,
            min_hidpi_sharpness_score: VERIFY_DEFAULT_MIN_HIDPI_SHARPNESS_SCORE,
            max_sharpness_drop_pct: VERIFY_DEFAULT_MAX_SHARPNESS_DROP_PCT,
            max_temporal_3d_flicker_variance: VERIFY_DEFAULT_MAX_TEMPORAL_3D_FLICKER_VAR,
            min_reference_ssim: VERIFY_DEFAULT_MIN_REFERENCE_SSIM,
            min_reference_psnr_db: VERIFY_DEFAULT_MIN_REFERENCE_PSNR_DB,
            max_scrollbar_grab_jump_px: VERIFY_DEFAULT_MAX_SCROLLBAR_GRAB_JUMP_PX,
            max_idle_fps: VERIFY_DEFAULT_MAX_IDLE_FPS,
            max_idle_cpu_percent: VERIFY_DEFAULT_MAX_IDLE_CPU_PERCENT,
            max_idle_rss_bytes: VERIFY_DEFAULT_MAX_IDLE_RSS_BYTES,
            max_long_scroll_latency_p95_ms: VERIFY_DEFAULT_MAX_LONG_SCROLL_P95_MS,
            min_soak_frames: VERIFY_DEFAULT_MIN_SOAK_FRAMES,
            max_soak_latency_p95_ms: VERIFY_DEFAULT_MAX_SOAK_LATENCY_P95_MS,
        }
    }
}

/// Default configuration and baseline accessors for `VerifyRunConfig`.
impl Default for VerifyRunConfig {
    /// Returns a default `VerifyRunConfig` running all suites with `fail_fast = false`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default run configuration.
    fn default() -> Self {
        Self {
            suite_filter: VerifySuiteFilter::All,
            commit_sha: VERIFY_DEFAULT_COMMIT.to_string(),
            fail_fast: false,
            multi_viewport: false,
            baseline: None,
        }
    }
}

/// Optional baseline accessor for `VerifyRunConfig`.
impl VerifyRunConfig {
    /// Returns a reference to the configured baseline if provided.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Run configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&VerifyBaselineV1>` - Configured baseline reference.
    #[must_use]
    pub fn baseline_value(&self) -> Option<&VerifyBaselineV1> {
        let Self { baseline, .. } = self;
        baseline.as_ref()
    }
}

/// Verification protocol execution, validation, baseline evaluation, and WASM bridge entrypoints on `VerifyProtocolReportV1`.
impl VerifyProtocolReportV1 {
    /// Executes the headless verification protocol across selected suites and returns a complete structured v1 report.
    ///
    /// # Arguments
    ///
    /// - `&VerifyRunConfig` - Suite filter, commit metadata, fail-fast flag, and optional baseline.
    ///
    /// # Returns
    ///
    /// - `Self` - Complete verification protocol report.
    #[must_use]
    pub fn run_headless(config: &VerifyRunConfig) -> Self {
        run_headless_verify_protocol(config)
    }

    /// Evaluates `report` against `baseline`, appending regression failures and updating the verdict.
    ///
    /// # Arguments
    ///
    /// - `&mut Self` - Mutable verification protocol report to evaluate.
    /// - `&VerifyBaselineV1` - Reference baseline thresholds.
    pub fn apply_baseline_evaluation(report: &mut Self, baseline: &VerifyBaselineV1) {
        apply_baseline_evaluation(report, baseline);
    }

    /// Validates that `report` satisfies all v1 schema, provenance, and baseline consistency contracts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Verification protocol report to validate.
    /// - `Option<&VerifyBaselineV1>` - Optional baseline document to cross-check.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Validation error messages (empty when valid).
    #[must_use]
    pub fn validate_structure(report: &Self, baseline: Option<&VerifyBaselineV1>) -> Vec<String> {
        validate_verify_report_structure(report, baseline)
    }

    /// Runs live verification against `app` with default configuration and `suite_filter`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Live application runtime.
    /// - `VerifySuiteFilter` - Requested suite filter.
    /// - `Option<&AiAppHooks>` - Optional host application hooks.
    ///
    /// # Returns
    ///
    /// - `Self` - Live protocol report.
    #[must_use]
    pub fn run_live(
        app: &mut App,
        suite_filter: VerifySuiteFilter,
        hooks: Option<&AiAppHooks>,
    ) -> Self {
        run_live_verify_protocol(app, suite_filter, hooks)
    }

    /// Renders the live HiDPI visual reference probe and returns `(ssim, psnr_db, passed)`.
    ///
    /// # Returns
    ///
    /// - `(f64, f64, bool)` - Tuple `(ssim, psnr_db, passed)`.
    #[must_use]
    pub fn evaluate_hidpi_visual_reference_probe() -> (f64, f64, bool) {
        evaluate_hidpi_visual_reference_probe()
    }

    /// Installs the browser `window.__euvAiProtocol` bridge on `wasm32` when `devtools` or debug assertions are enabled.
    pub fn install_wasm_ai_protocol_bridge() {
        install_wasm_ai_protocol_bridge();
    }
}
