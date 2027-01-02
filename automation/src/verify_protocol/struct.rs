use super::*;

/// Zero-overhead counting global allocator wrapper enabling exact steady-state allocation verification when installed by the host binary.
#[derive(Clone, Copy, Debug, Default)]
pub struct VerifyCountingAllocator;

/// Panic-safe guard preserving a live single-threaded caller's reactive runtime.
#[cfg(target_arch = "wasm32")]
pub(crate) struct VerifyReactivePreserveGuard;

/// RAII allocation counting scope measuring exact heap allocations performed on the hot path.
#[derive(Debug)]
pub struct VerifyAllocGuard {
    /// Allocation counter snapshot captured when the scope entered.
    pub(crate) start_allocs: u64,
}

/// Panic-safe blocking mutex guard serializing in-process headless verify runs without CPU starvation or lock poisoning.
#[derive(Debug)]
pub(crate) struct VerifyRunLockGuard {
    /// Held process-wide mutex guard released automatically on drop.
    pub(crate) _guard: MutexGuard<'static, ()>,
}

/// Structured machine-readable failure record emitted whenever a verification gate or baseline threshold fails.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct VerifyFailure {
    /// Owning suite key (`ui_consistency`, `interaction_logic`, `perf_non_regression`, `visual_quality`).
    pub(crate) suite: String,
    /// Stable dotted rule identifier (e.g. `"perf.frame_latency_p95_ms"`).
    pub(crate) rule_id: String,
    /// Failure severity (`error` or `warning`).
    #[get(type(copy))]
    pub(crate) severity: VerifySeverity,
    /// Human-readable expected invariant or threshold expression.
    pub(crate) expected: String,
    /// Actual measured value that violated the rule.
    pub(crate) actual: String,
    /// Logical route or probe context where the violation occurred.
    pub(crate) route: String,
    /// Optional fail-only diagnostic artifact path (`None` on pass).
    #[get(skip)]
    pub(crate) diagnostic_artifact: Option<String>,
}

/// Suite 1 report covering layout anomalies, overlap, clipping, blur Z-order, 34-theme WCAG contrast, and fullscreen button invariants.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiConsistencySuiteReport {
    /// Suite execution outcome.
    #[get(type(copy))]
    pub(crate) status: VerifySuiteStatus,
    /// Wall-clock duration of this suite in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Total `UiAnomalySeverity::Error` findings across probed scenes.
    pub(crate) anomaly_error_count: MeasuredValue<u64>,
    /// Total `UiAnomalySeverity::Warning` findings across probed scenes.
    pub(crate) anomaly_warning_count: MeasuredValue<u64>,
    /// Total sibling overlap or display-list Z-order text-occlusion findings.
    pub(crate) overlap_count: MeasuredValue<u64>,
    /// Total non-scroll clipping, overflow, or flush-inset violations.
    pub(crate) clipping_overflow_count: MeasuredValue<u64>,
    /// Total backdrop-blur Z-order violations above elevated navigation chrome.
    pub(crate) blur_zorder_violation_count: MeasuredValue<u64>,
    /// Number of `(DesignScheme, ThemeMode)` theme pairs audited (`34` for full sweep).
    pub(crate) theme_pairs_checked: MeasuredValue<u64>,
    /// Lowest measured WCAG 2.1 contrast ratio across audited theme pairs.
    pub(crate) min_wcag_contrast_ratio: MeasuredValue<f64>,
    /// Violations of the single-fullscreen-button contract on viewport scenes.
    pub(crate) single_fullscreen_button_violations: MeasuredValue<u64>,
    /// Violations where an action button sits on a separate line directly below a single-line input.
    pub(crate) orphan_input_button_violations: MeasuredValue<u64>,
    /// Count of styled cards containing an oversized interior vertical blank void.
    pub(crate) interior_blank_void_count: MeasuredValue<u64>,
}

/// Suite 2 report covering hover invariance, route chrome reveal, smooth scroll, scrollbar grab, WebView Frame 0, portal stability, and 3D simulation invariants.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct InteractionLogicSuiteReport {
    /// Suite execution outcome.
    #[get(type(copy))]
    pub(crate) status: VerifySuiteStatus,
    /// Wall-clock duration of this suite in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Count of interactive roles across 34 themes where hover/press mutated foreground text or border colors.
    pub(crate) hover_invariance_violations: MeasuredValue<u64>,
    /// Count of failed hidden-chrome pre-reveals upon route transition.
    pub(crate) route_pre_reveal_violations: MeasuredValue<u64>,
    /// Count of smooth-scroll spring continuity or backward-snap violations.
    pub(crate) smooth_scroll_continuity_violations: MeasuredValue<u64>,
    /// Maximum measured pixel jump when grabbing vertical or horizontal scrollbar thumbs.
    pub(crate) scrollbar_grab_max_jump_px: MeasuredValue<f64>,
    /// Native WebView dispatches triggered on Frame 0 before sheet slide-up settles (must be `0`).
    pub(crate) webview_frame0_native_dispatches: MeasuredValue<u64>,
    /// Maximum per-channel RGB drift observed during pointer movement over a translucent portal overlay.
    pub(crate) portal_pointer_move_max_rgb_drift: MeasuredValue<f64>,
    /// Count of boost dropouts during continuous Shift+throttle 3D driving ticks.
    pub(crate) boost_3d_dropout_count: MeasuredValue<u64>,
    /// Count of wall-stuck, zero-progress, or non-finite NPC traffic vehicles in 3D simulation.
    pub(crate) npc_3d_deadlock_count: MeasuredValue<u64>,
    /// Count of fullscreen OS/Context/portal state parity violations across open and close transitions.
    #[serde(default = "default_unobservable_suite_skipped_u64")]
    pub(crate) fullscreen_parity_violations: MeasuredValue<u64>,
    /// Count of failed realistic multi-frame clicks on fullscreen close/exit controls.
    #[serde(default = "default_unobservable_suite_skipped_u64")]
    pub(crate) fullscreen_close_click_failures: MeasuredValue<u64>,
}

/// Suite 3 report covering real measured frame latency quantiles, cold TTFF, steady-state allocations, and idle FPS/CPU settle.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct PerfNonRegressionSuiteReport {
    /// Suite execution outcome.
    #[get(type(copy))]
    pub(crate) status: VerifySuiteStatus,
    /// Wall-clock duration of this suite in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Measured 50th-percentile UI frame latency in milliseconds.
    pub(crate) frame_latency_p50_ms: MeasuredValue<f64>,
    /// Measured 95th-percentile UI frame latency in milliseconds.
    pub(crate) frame_latency_p95_ms: MeasuredValue<f64>,
    /// Measured 99th-percentile UI frame latency in milliseconds.
    pub(crate) frame_latency_p99_ms: MeasuredValue<f64>,
    /// Measured cold time-to-first-frame (mount + layout + first software frame) in milliseconds.
    pub(crate) cold_ttff_ms: MeasuredValue<f64>,
    /// Exact steady-state heap allocations per frame measured via `VerifyCountingAllocator`.
    pub(crate) steady_state_alloc_count: MeasuredValue<u64>,
    /// Measured live FPS while settled idle (must be `0.0`).
    pub(crate) idle_live_fps: MeasuredValue<f64>,
    /// Measured presented FPS while settled idle (must be `0.0`).
    pub(crate) idle_present_fps: MeasuredValue<f64>,
    /// Count of redraws triggered during settled idle probe window (must be `0`).
    pub(crate) idle_redraw_count: MeasuredValue<u64>,
    /// Measured OS process CPU percentage during settled idle (`Unobservable` in `headless_cpu` mode).
    pub(crate) idle_cpu_percent: MeasuredValue<f64>,
    /// Measured OS process resident set size in bytes during settled idle (`Unobservable` in `headless_cpu` mode).
    pub(crate) idle_rss_bytes: MeasuredValue<u64>,
    /// Measured 95th-percentile frame latency in milliseconds while scrolling a long multi-row viewport.
    pub(crate) long_scroll_latency_p95_ms: MeasuredValue<f64>,
    /// Number of consecutive soak-stability frames executed without runtime error.
    pub(crate) soak_frames_completed: MeasuredValue<u64>,
    /// Absolute change in live `SceneTree` node count across the soak-stability window (must be `0`).
    pub(crate) soak_live_node_drift: MeasuredValue<u64>,
    /// Measured 95th-percentile frame latency in milliseconds across the soak-stability window.
    pub(crate) soak_latency_p95_ms: MeasuredValue<f64>,
    /// Measured 95th-percentile frame latency in milliseconds for opening a fullscreen portal.
    #[serde(default = "default_unobservable_suite_skipped_f64")]
    pub(crate) fullscreen_open_p95_ms: MeasuredValue<f64>,
    /// Count of dirty redraws observed on a settled static fullscreen portal during the idle window (must be `0`).
    #[serde(default = "default_unobservable_suite_skipped_u64")]
    pub(crate) fullscreen_idle_redraw_count: MeasuredValue<u64>,
    /// Count of excessive (`>= 25%` viewport) `DrawCommand::BackdropBlur` commands emitted inside fullscreen portals (must be `0`).
    #[serde(default = "default_unobservable_suite_skipped_u64")]
    pub(crate) fullscreen_full_viewport_blur_count: MeasuredValue<u64>,
}

/// Suite 4 report covering HiDPI edge sharpness, WCAG contrast floor, 3D temporal anti-flicker, SSIM/PSNR, and live GPU/console error counts.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VisualQualitySuiteReport {
    /// Suite execution outcome.
    #[get(type(copy))]
    pub(crate) status: VerifySuiteStatus,
    /// Wall-clock duration of this suite in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Normalized Sobel gradient edge sharpness score computed on a 2x HiDPI framebuffer.
    pub(crate) hidpi_sharpness_score: MeasuredValue<f64>,
    /// Minimum measured WCAG 2.1 contrast ratio across all 34 themes.
    pub(crate) wcag_contrast_floor: MeasuredValue<f64>,
    /// Frame-to-frame luminance variance across static-camera consecutive 3D frames.
    pub(crate) temporal_3d_flicker_variance: MeasuredValue<f64>,
    /// Structural similarity index (`[0.0, 1.0]`) against deterministic reference render.
    pub(crate) reference_ssim: MeasuredValue<f64>,
    /// Peak signal-to-noise ratio in decibels against deterministic reference render.
    pub(crate) reference_psnr_db: MeasuredValue<f64>,
    /// Live GPU validation layer error count (`Unobservable` in `headless_cpu` mode).
    pub(crate) gpu_validation_errors: MeasuredValue<u64>,
    /// Live browser/OS console error count (`Unobservable` in `headless_cpu` mode).
    pub(crate) console_errors: MeasuredValue<u64>,
    /// Count of stale/ghost physical pixels diverging from a fresh full-redraw software reference after text update.
    pub(crate) stale_ghost_pixel_count: MeasuredValue<u64>,
}

/// Container grouping all four verification suite reports under `VerifyProtocolReportV1`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct VerifySuitesReport {
    /// Suite 1: UI consistency, layout anomalies, blur Z-order, and 34-theme contrast.
    pub(crate) ui_consistency: UiConsistencySuiteReport,
    /// Suite 2: interaction invariance, smooth scroll, WebView Frame 0, portal stability, and 3D physics.
    pub(crate) interaction_logic: InteractionLogicSuiteReport,
    /// Suite 3: latency quantiles, cold TTFF, steady-state allocations, and idle settle.
    pub(crate) perf_non_regression: PerfNonRegressionSuiteReport,
    /// Suite 4: HiDPI sharpness, WCAG floor, 3D temporal anti-flicker, SSIM/PSNR, and GPU/console errors.
    pub(crate) visual_quality: VisualQualitySuiteReport,
}

/// Top-level machine-verifiable JSON report emitted by `EuvVerifyProtocol v1`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VerifyProtocolReportV1 {
    /// Exact protocol schema version (`"euv-verify-protocol/v1"`).
    pub(crate) schema_version: String,
    /// Validator and protocol engine version stamped on this report (e.g. `"1.1.0"`).
    #[serde(default = "default_verifier_version")]
    pub(crate) verifier_version: String,
    /// Git commit SHA (or `"local"` when git metadata is unavailable).
    pub(crate) commit_sha: String,
    /// Host or target platform identifier (e.g. `"macos-aarch64"`).
    pub(crate) platform: String,
    /// Execution mode distinguishing `headless_cpu` from `live_bridge`.
    #[get(type(copy))]
    pub(crate) execution_mode: VerifyExecutionMode,
    /// Suite filter applied during this verification run.
    #[get(type(copy))]
    pub(crate) suite_filter: VerifySuiteFilter,
    /// RFC3339 UTC timestamp when verification completed.
    pub(crate) timestamp_utc: String,
    /// Total end-to-end verification runtime in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u64,
    /// Final pass/fail verdict.
    #[get(type(copy))]
    pub(crate) verdict: VerifyVerdict,
    /// All four verification suite payloads.
    pub(crate) suites: VerifySuitesReport,
    /// Deterministic list of all threshold, anomaly, or baseline failures.
    pub(crate) failures: Vec<VerifyFailure>,
}

/// Non-regression threshold tolerances stored inside `VerifyBaselineV1`.
#[derive(Clone, Copy, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VerifyBaselineTolerances {
    /// Maximum permitted latency regression percentage above baseline (`+5.0%`).
    #[get(type(copy))]
    pub(crate) latency_regression_pct: f64,
    /// Maximum permitted steady-state allocations per frame (`0`).
    #[get(type(copy))]
    pub(crate) max_steady_state_allocs: u64,
    /// Minimum permitted WCAG 2.1 contrast ratio (`4.5`).
    #[get(type(copy))]
    pub(crate) min_wcag_contrast_ratio: f64,
    /// Absolute minimum permitted HiDPI sharpness score.
    #[get(type(copy))]
    pub(crate) min_hidpi_sharpness_score: f64,
    /// Maximum permitted percentage drop in HiDPI sharpness below baseline (`5.0%`).
    #[get(type(copy))]
    pub(crate) max_sharpness_drop_pct: f64,
    /// Maximum permitted 3D static-camera frame-to-frame luminance variance.
    #[get(type(copy))]
    pub(crate) max_temporal_3d_flicker_variance: f64,
    /// Minimum permitted reference SSIM (`0.99`).
    #[get(type(copy))]
    pub(crate) min_reference_ssim: f64,
    /// Minimum permitted reference PSNR in dB (`40.0`).
    #[get(type(copy))]
    pub(crate) min_reference_psnr_db: f64,
    /// Maximum permitted scrollbar thumb grab jump in logical pixels (`0.001`).
    #[get(type(copy))]
    pub(crate) max_scrollbar_grab_jump_px: f64,
    /// Maximum permitted idle FPS (`0.0`).
    #[get(type(copy))]
    pub(crate) max_idle_fps: f64,
    /// Maximum permitted live idle CPU percentage (`1.0`).
    #[get(type(copy))]
    pub(crate) max_idle_cpu_percent: f64,
    /// Maximum permitted live idle resident set size in bytes (`512 MiB`).
    #[serde(default = "default_max_idle_rss_bytes")]
    #[get(type(copy))]
    pub(crate) max_idle_rss_bytes: u64,
    /// Maximum permitted 95th-percentile long-scroll latency in milliseconds (`16.67`).
    #[serde(default = "default_max_long_scroll_p95_ms")]
    #[get(type(copy))]
    pub(crate) max_long_scroll_latency_p95_ms: f64,
    /// Minimum required consecutive soak frames completed without error (`120`).
    #[serde(default = "default_min_soak_frames")]
    #[get(type(copy))]
    pub(crate) min_soak_frames: u64,
    /// Maximum permitted 95th-percentile soak-window frame latency in milliseconds (`16.67`).
    #[serde(default = "default_max_soak_latency_p95_ms")]
    #[get(type(copy))]
    pub(crate) max_soak_latency_p95_ms: f64,
}

/// Measured reference metrics stored inside `VerifyBaselineV1`.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct VerifyBaselineMetrics {
    /// Baseline 50th-percentile frame latency in milliseconds.
    #[get(type(copy))]
    pub(crate) frame_latency_p50_ms: f64,
    /// Baseline 95th-percentile frame latency in milliseconds.
    #[get(type(copy))]
    pub(crate) frame_latency_p95_ms: f64,
    /// Baseline 99th-percentile frame latency in milliseconds.
    #[get(type(copy))]
    pub(crate) frame_latency_p99_ms: f64,
    /// Baseline cold time-to-first-frame in milliseconds.
    #[get(type(copy))]
    pub(crate) cold_ttff_ms: f64,
    /// Baseline HiDPI Sobel edge sharpness score.
    #[get(type(copy))]
    pub(crate) hidpi_sharpness_score: f64,
    /// Baseline minimum WCAG 2.1 contrast ratio across all 34 themes.
    #[get(type(copy))]
    pub(crate) wcag_contrast_floor: f64,
    /// Baseline 3D static-camera temporal luminance variance.
    #[get(type(copy))]
    pub(crate) temporal_3d_flicker_variance: f64,
    /// Baseline reference SSIM.
    #[get(type(copy))]
    pub(crate) reference_ssim: f64,
    /// Baseline reference PSNR in decibels.
    #[get(type(copy))]
    pub(crate) reference_psnr_db: f64,
}

/// Versioned baseline document (`euv-verify-baseline/v1`) governing performance and visual non-regression gates.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct VerifyBaselineV1 {
    /// Exact baseline schema version (`"euv-verify-baseline/v1"`).
    pub(crate) schema_version: String,
    /// Commit SHA on which the baseline was measured.
    pub(crate) recorded_commit: String,
    /// Platform tag on which the baseline was measured.
    pub(crate) recorded_platform: String,
    /// Cargo profile (`"release"` or `"dev"`) used when measuring the baseline.
    pub(crate) recorded_profile: String,
    /// RFC3339 UTC timestamp when the baseline was recorded.
    pub(crate) recorded_at_utc: String,
    /// Strict regression tolerance limits.
    #[get(type(copy))]
    pub(crate) tolerances: VerifyBaselineTolerances,
    /// Real measured reference metrics.
    #[get(type(copy))]
    pub(crate) metrics: VerifyBaselineMetrics,
}

/// Configuration controlling a headless `EuvVerifyProtocol v1` execution.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VerifyRunConfig {
    /// Suite filter to run (`All`, `Ui`, `Interaction`, `Perf`, `Visual`, `ThreeD`).
    #[get(type(copy))]
    pub(crate) suite_filter: VerifySuiteFilter,
    /// Git commit SHA stamped onto the emitted report.
    pub(crate) commit_sha: String,
    /// Stop running remaining suites immediately after the first suite fails.
    #[get(type(copy))]
    pub(crate) fail_fast: bool,
    /// Sweep all 7 canonical responsive viewports under strict zero-warning auditing.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) multi_viewport: bool,
    /// Optional versioned baseline checked against measured metrics.
    #[get(skip)]
    pub(crate) baseline: Option<VerifyBaselineV1>,
}

/// Normalized mounted `SceneTree` node record emitted by `/euv/display-snapshot`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VerifyDisplayNodeSummary {
    /// Arena node index.
    #[get(type(copy))]
    pub(crate) node_id: u32,
    /// Normalized node kind label.
    pub(crate) kind: String,
    /// Inferred or explicit accessibility role.
    pub(crate) role: String,
    /// Effective accessible label or text preview.
    pub(crate) label: String,
    /// Unclipped screen-space layout rectangle.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
    /// Effective ancestor-clipped screen-space rectangle.
    #[get(skip)]
    pub(crate) clipped_bounds: Option<AiRect>,
    /// Stacking Z-index resolved on this node.
    #[get(type(copy))]
    pub(crate) z_index: i32,
    /// Effective opacity in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) opacity: f32,
    /// Resolved RGBA8 background color channels.
    #[get(type(copy))]
    pub(crate) bg_rgba: [u8; 4],
    /// Resolved RGBA8 foreground text color channels.
    #[get(type(copy))]
    pub(crate) fg_rgba: [u8; 4],
    /// Computed WCAG 2.1 contrast ratio between `fg_rgba` and `bg_rgba`.
    #[get(type(copy))]
    pub(crate) wcag_contrast: f32,
    /// Current horizontal scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) scroll_offset_x: f32,
    /// Current vertical scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) scroll_offset_y: f32,
    /// Whether the node is visible (`Display != None` and `opacity > 0`).
    #[get(type(copy))]
    pub(crate) visible: bool,
}

/// Normalized `DisplayList` draw-command record emitted by `/euv/display-snapshot`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct VerifyDisplayCommandSummary {
    /// Zero-based index inside `DisplayList::commands`.
    #[get(type(copy))]
    pub(crate) index: usize,
    /// Normalized draw command category.
    pub(crate) kind: String,
    /// Screen-space bounding rectangle affected by this draw command.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
    /// Optional truncated UTF-8 text preview for `TextRun` commands.
    #[get(skip)]
    pub(crate) text_preview: Option<String>,
    /// Backdrop blur radius in logical pixels (`0.0` for non-blur commands).
    #[get(type(copy))]
    pub(crate) blur_radius: f32,
}

/// Machine-readable scene geometry and display-list snapshot returned by `/euv/display-snapshot`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VerifyDisplaySnapshotV1 {
    /// Exact schema version (`"euv-display-snapshot/v1"`).
    pub(crate) schema_version: String,
    /// Active rendered frame index.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Retained scene tree mutation revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Logical viewport width in pixels.
    #[get(type(copy))]
    pub(crate) viewport_width: f32,
    /// Logical viewport height in pixels.
    #[get(type(copy))]
    pub(crate) viewport_height: f32,
    /// Physical display scale factor.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Total live scene nodes captured in `nodes`.
    #[get(type(copy))]
    pub(crate) node_count: usize,
    /// Normalized live scene node summaries.
    pub(crate) nodes: Vec<VerifyDisplayNodeSummary>,
    /// Total display-list commands captured in `display_commands`.
    #[get(type(copy))]
    pub(crate) display_command_count: usize,
    /// Normalized display-list command summaries.
    pub(crate) display_commands: Vec<VerifyDisplayCommandSummary>,
    /// Total `UiAnomalySeverity::Error` count on this frame.
    #[get(type(copy))]
    pub(crate) anomaly_error_count: usize,
    /// Total `UiAnomalySeverity::Warning` count on this frame.
    #[get(type(copy))]
    pub(crate) anomaly_warning_count: usize,
}

/// Chronological bounded event trace returned by `/euv/event-trace`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct VerifyEventTraceV1 {
    /// Exact schema version (`"euv-event-trace/v1"`).
    pub(crate) schema_version: String,
    /// Current rendered frame sequence number.
    #[get(type(copy))]
    pub(crate) frame_seq: u64,
    /// Active application route.
    pub(crate) active_route: String,
    /// Whether the app runtime is currently settled in idle state.
    #[get(type(copy))]
    pub(crate) is_idle: bool,
    /// Current live reactive node count from the active reactive runtime.
    #[get(type(copy))]
    pub(crate) reactive_node_count: usize,
    /// Number of events in `events`.
    #[get(type(copy))]
    pub(crate) event_count: usize,
    /// Chronological bounded ring of recorded runtime event breadcrumbs.
    pub(crate) events: Vec<RuntimeEventBreadcrumb>,
}

/// Live frame timing, FPS, allocation, and error telemetry returned by `/euv/runtime-telemetry`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct VerifyRuntimeTelemetryV1 {
    /// Exact schema version (`"euv-runtime-telemetry/v1"`).
    pub(crate) schema_version: String,
    /// Active rendered frame index.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Layout phase duration in milliseconds.
    pub(crate) layout_ms: MeasuredValue<f64>,
    /// Paint / software raster phase duration in milliseconds.
    pub(crate) paint_ms: MeasuredValue<f64>,
    /// Hardware GPU pass duration in milliseconds (`Unobservable` when CPU-only).
    pub(crate) gpu_ms: MeasuredValue<f64>,
    /// Surface presentation phase duration in milliseconds.
    pub(crate) present_ms: MeasuredValue<f64>,
    /// Live active FPS (`0.0` while idle).
    #[get(type(copy))]
    pub(crate) live_fps: f64,
    /// Active presented FPS (`0.0` while idle).
    #[get(type(copy))]
    pub(crate) present_fps: f64,
    /// Whether the runtime is currently settled idle.
    #[get(type(copy))]
    pub(crate) is_idle: bool,
    /// Steady-state allocation delta for the current live frame when `VerifyCountingAllocator` is installed.
    pub(crate) steady_state_alloc_count: MeasuredValue<u64>,
    /// Number of layout nodes processed on the last frame.
    #[get(type(copy))]
    pub(crate) layout_nodes: usize,
    /// Number of display-list draw commands emitted on the last frame.
    #[get(type(copy))]
    pub(crate) draw_commands: usize,
    /// Number of physical pixels shaded on the last frame.
    #[get(type(copy))]
    pub(crate) pixels_shaded: usize,
    /// Live GPU validation errors (`Unobservable` when no GPU validation layer is attached).
    pub(crate) gpu_validation_errors: MeasuredValue<u64>,
    /// Live browser/OS console errors (`Unobservable` when no console sink is attached).
    pub(crate) console_errors: MeasuredValue<u64>,
    /// Total currently mounted scene-tree error boundaries.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) error_boundary_count: usize,
    /// Number of mounted scene-tree error boundaries currently in `Tripped` state.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) tripped_error_boundaries: usize,
    /// Current live reactive signal count.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) reactive_live_signals: usize,
    /// Current live reactive effect count.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) reactive_live_effects: usize,
    /// Fraction of physical viewport area rasterized on the last frame (`0.0..=1.0`).
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) dirty_area_ratio: f32,
}

/// Structured panic forensics feed returned by `/euv/panic-forensics`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct VerifyPanicForensicsReportV1 {
    /// Exact schema version (`"euv-panic-forensics/v1"`).
    pub(crate) schema_version: String,
    /// Number of retained panic forensics records in `records`.
    #[get(type(copy))]
    pub(crate) panic_count: usize,
    /// Retained `PanicForensicsRecord` entries in chronological order.
    pub(crate) records: Vec<PanicForensicsRecord>,
}
