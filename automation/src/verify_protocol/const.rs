/// Schema version identifier for `VerifyProtocolReportV1`.
pub const VERIFY_PROTOCOL_SCHEMA_V1: &str = "euv-verify-protocol/v1";
/// Validator and verification engine version stamped onto every `VerifyProtocolReportV1`.
pub const VERIFY_PROTOCOL_VERIFIER_VERSION: &str = "1.1.0";
/// Schema version identifier for `VerifyBaselineV1`.
pub const VERIFY_BASELINE_SCHEMA_V1: &str = "euv-verify-baseline/v1";
/// Schema version identifier for `VerifyEventTraceV1`.
pub const VERIFY_EVENT_TRACE_SCHEMA_V1: &str = "euv-event-trace/v1";
/// Schema version identifier for `VerifyPanicForensicsReportV1`.
pub const VERIFY_PANIC_FORENSICS_SCHEMA_V1: &str = "euv-panic-forensics/v1";
/// Schema version identifier for `VerifyDisplaySnapshotV1`.
pub const VERIFY_DISPLAY_SNAPSHOT_SCHEMA_V1: &str = "euv-display-snapshot/v1";
/// Schema version identifier for `VerifyRuntimeTelemetryV1`.
pub const VERIFY_RUNTIME_TELEMETRY_SCHEMA_V1: &str = "euv-runtime-telemetry/v1";
/// Default allowed maximum idle FPS (must be exact `0.0`).
pub const VERIFY_DEFAULT_MAX_IDLE_FPS: f64 = 0.0;
/// Default minimum reference SSIM floor (`[0.0, 1.0]`).
pub const VERIFY_DEFAULT_MIN_REFERENCE_SSIM: f64 = 0.99;
/// Default maximum allowed idle CPU percentage in live mode.
pub const VERIFY_DEFAULT_MAX_IDLE_CPU_PERCENT: f64 = 1.0;
/// Default maximum allowed idle resident set size in bytes in live mode (`512 MiB`).
pub const VERIFY_DEFAULT_MAX_IDLE_RSS_BYTES: u64 = 536_870_912;
/// Default maximum allowed 95th-percentile long-scroll latency in milliseconds.
pub const VERIFY_DEFAULT_MAX_LONG_SCROLL_P95_MS: f64 = 16.67;
/// Default minimum required consecutive soak-stability frames completed without error.
pub const VERIFY_DEFAULT_MIN_SOAK_FRAMES: u64 = 120;
/// Default maximum allowed 95th-percentile soak-window frame latency in milliseconds.
pub const VERIFY_DEFAULT_MAX_SOAK_LATENCY_P95_MS: f64 = 16.67;
/// Default minimum WCAG 2.1 AA contrast ratio across all 34 themes.
pub const VERIFY_DEFAULT_MIN_WCAG_CONTRAST: f64 = 4.5;
/// Default allowed latency regression percentage above baseline (`+5%`).
pub const VERIFY_DEFAULT_LATENCY_REGRESSION_PCT: f64 = 5.0;
/// Default allowed sharpness drop percentage below baseline (`-5%`).
pub const VERIFY_DEFAULT_MAX_SHARPNESS_DROP_PCT: f64 = 5.0;
/// Default minimum reference PSNR floor in decibels.
pub const VERIFY_DEFAULT_MIN_REFERENCE_PSNR_DB: f64 = 40.0;
/// Default maximum allowed steady-state heap allocations per frame (`0`).
pub const VERIFY_DEFAULT_MAX_STEADY_STATE_ALLOCS: u64 = 0;
/// Default minimum normalized HiDPI edge sharpness score floor.
pub const VERIFY_DEFAULT_MIN_HIDPI_SHARPNESS_SCORE: f64 = 10.0;
/// Default maximum allowed scrollbar thumb grab jump in logical pixels.
pub const VERIFY_DEFAULT_MAX_SCROLLBAR_GRAB_JUMP_PX: f64 = 0.001;
/// Default maximum allowed 3D static-camera frame-to-frame luminance variance.
pub const VERIFY_DEFAULT_MAX_TEMPORAL_3D_FLICKER_VAR: f64 = 1.5;

pub(crate) const VERIFY_SUITE_3D: &str = "3d";
pub(crate) const VERIFY_SUITE_UI: &str = "ui";
pub(crate) const VERIFY_SUITE_ALL: &str = "all";
pub(crate) const VERIFY_SUITE_PERF: &str = "perf";
pub(crate) const VERIFY_SUITE_VISUAL: &str = "visual";
pub(crate) const VERIFY_SUITE_INTERACTION: &str = "interaction";
pub(crate) const VERIFY_SUITE_DYNAMIC_UI: &str = "dynamic_ui";
pub(crate) const VERIFY_SUITE_DYNAMIC_UI_ALIAS: &str = "dynamic-ui";
pub(crate) const VERIFY_ROUTE_DYNAMIC_UI: &str = "/verify/dynamic-ui";
pub(crate) const VERIFY_RULE_DYNAMIC_UI_SANDBOX: &str = "dynamic_ui.sandbox_policy_and_layout";
pub(crate) const VERIFY_EXPECTED_DYNAMIC_PASS: &str = "policy_denied_and_zero_layout_errors";
pub(crate) const VERIFY_DYNAMIC_PROBE_SCRIPT: &str = "state.ticks = (state.ticks ?? 0) + 1;";
pub(crate) const VERIFY_DYNAMIC_PROBE_SPEC: &str = r##"{"version":2,"title":"Dynamic Probe","initial_state":{"ticks":0},"on_mount":[{"op":"run_script","code":"state.ticks = 1;"}],"root":{"type":"column","gap":6,"children":[{"type":"heading","level":3,"text":"Sandbox Telemetry Probe"},{"type":"text","text":"Ticks: {{ticks}}"}]}}"##;
pub(crate) const VERIFY_SUITE_KEY_UI: &str = "ui_consistency";
pub(crate) const VERIFY_SUITE_KEY_PERF: &str = "perf_non_regression";
pub(crate) const VERIFY_SUITE_KEY_VISUAL: &str = "visual_quality";
pub(crate) const VERIFY_SUITE_KEY_INTERACTION: &str = "interaction_logic";
pub(crate) const VERIFY_ROUTE_UI: &str = "/verify/ui";
pub(crate) const VERIFY_ROUTE_3D: &str = "/verify/3d";
pub(crate) const VERIFY_ROUTE_PERF: &str = "/verify/perf";
pub(crate) const VERIFY_ROUTE_VISUAL: &str = "/verify/visual";
pub(crate) const VERIFY_ROUTE_FEED: &str = "/feed";
pub(crate) const VERIFY_ROUTE_DOCS: &str = "/docs";
pub(crate) const VERIFY_ROUTE_SCROLL: &str = "/verify/scroll";
pub(crate) const VERIFY_ROUTE_PORTAL: &str = "/verify/portal";
pub(crate) const VERIFY_ROUTE_WEBVIEW: &str = "/verify/webview";
pub(crate) const VERIFY_ROUTE_FULLSCREEN: &str = "/verify/fullscreen";
pub(crate) const VERIFY_DEFAULT_COMMIT: &str = "local";
pub(crate) const VERIFY_EXPECTED_ZERO: &str = "0";
pub(crate) const VERIFY_EXPECTED_ZERO_F: &str = "0.0";
pub(crate) const VERIFY_PROBE_NAV_TITLE: &str = "Euv Verify";
pub(crate) const VERIFY_PROBE_CARD_TITLE: &str = "Protocol Verification Card";
pub(crate) const VERIFY_PROBE_CARD_SUB: &str = "Deterministic native scene probe";
pub(crate) const VERIFY_PROBE_BADGE_TXT: &str = "Verified";
pub(crate) const VERIFY_PROBE_BUTTON_TXT: &str = "Inspect";
pub(crate) const VERIFY_PROBE_BLUR_LABEL: &str = "Frosted Card Layer";
pub(crate) const VERIFY_PROBE_TOPBAR_TXT: &str = "Navigation Header";
pub(crate) const VERIFY_PROBE_WEBVIEW_URL: &str = "https://euv-dev.github.io/euv/";
pub(crate) const VERIFY_PROBE_WEBVIEW_TTL: &str = "Zero Hitch Sheet";
pub(crate) const VERIFY_PROBE_FEED_LABEL: &str = "Feed";
pub(crate) const VERIFY_PROBE_DOCS_LABEL: &str = "Docs";
pub(crate) const VERIFY_PROBE_FALLBACK: &str = "Fallback";
pub(crate) const VERIFY_PROBE_SIDEBAR: &str = "Sidebar";
pub(crate) const VERIFY_PROBE_PORTAL_TXT: &str = "Lightbox Preview";
pub(crate) const VERIFY_PROBE_INPUT_VAL: &str = "Query";
pub(crate) const VERIFY_PROBE_INPUT_HINT: &str = "Filter";
pub(crate) const VERIFY_PROBE_SEND_LABEL: &str = "Go";
pub(crate) const VERIFY_PROBE_GHOST_LONG: &str = "Long Initial Verification Text 1234567890";
pub(crate) const VERIFY_PROBE_GHOST_SECOND: &str = "Secondary Line To Clear";
pub(crate) const VERIFY_PROBE_GHOST_SHORT: &str = "OK";
pub(crate) const VERIFY_REASON_SUITE_SKIPPED: &str = "suite skipped by suite_filter";
pub(crate) const VERIFY_REASON_NOT_IN_3D_SUITE: &str = "metric excluded by suite_filter=3d";
pub(crate) const VERIFY_REASON_NO_ALLOCATOR: &str =
    "VerifyCountingAllocator not installed as global allocator in host process";
pub(crate) const VERIFY_REASON_HEADLESS_CPU_OS: &str = "OS process CPU sampler requires live_bridge mode; idle verified via idle_redraw_count=0 and idle_present_fps=0.0";
pub(crate) const VERIFY_REASON_HEADLESS_RSS_OS: &str =
    "OS process RSS sampler requires live_bridge mode";
pub(crate) const VERIFY_REASON_HEADLESS_NO_GPU: &str =
    "headless_cpu execution mode has no live GPU validation layer";
pub(crate) const VERIFY_REASON_HEADLESS_NO_CONSOLE: &str =
    "headless_cpu execution mode has no browser or OS console sink";
pub(crate) const VERIFY_REASON_LIVE_NO_TIMING: &str =
    "frame timing telemetry disabled on live host";
pub(crate) const VERIFY_REASON_LIVE_NO_GPU_TIMING: &str =
    "GPU pass timing unavailable in software/headless live host";
pub(crate) const VERIFY_REASON_LIVE_NO_GPU_ERR: &str =
    "live host did not register a GPU validation error hook";
pub(crate) const VERIFY_REASON_LIVE_NO_CONSOLE_ERR: &str =
    "live host did not register a console error hook";
pub(crate) const VERIFY_REASON_LIVE_NO_CPU_SAMPLER: &str =
    "live host did not register a native OS process CPU sampler";
pub(crate) const VERIFY_REASON_LIVE_NO_RSS_SAMPLER: &str =
    "live host did not register a native OS process RSS sampler";
pub(crate) const VERIFY_REASON_LIVE_NO_FRAMEBUFFER: &str =
    "live host has no active software or readback RGBA framebuffer";
pub(crate) const VERIFY_RULE_UI_ANOMALY_ERROR: &str = "ui.anomaly_error_count";
pub(crate) const VERIFY_RULE_UI_ANOMALY_WARNING: &str = "ui.anomaly_warning_count";
pub(crate) const VERIFY_RULE_UI_OVERLAP: &str = "ui.overlap_count";
pub(crate) const VERIFY_RULE_UI_CLIPPING: &str = "ui.clipping_overflow_count";
pub(crate) const VERIFY_RULE_UI_BLUR_ZORDER: &str = "ui.blur_zorder_violation_count";
pub(crate) const VERIFY_RULE_UI_THEME_COUNT: &str = "ui.theme_pairs_checked";
pub(crate) const VERIFY_RULE_UI_WCAG_CONTRAST: &str = "ui.min_wcag_contrast_ratio";
pub(crate) const VERIFY_RULE_UI_FULLSCREEN_BTN: &str = "ui.single_fullscreen_button_violations";
pub(crate) const VERIFY_RULE_UI_ORPHAN_INPUT_BTN: &str = "ui.orphan_input_button_violations";
pub(crate) const VERIFY_RULE_UI_INTERIOR_VOID: &str = "ui.interior_blank_void_count";
pub(crate) const VERIFY_RULE_INT_HOVER_INV: &str = "interaction.hover_invariance_violations";
pub(crate) const VERIFY_RULE_INT_ROUTE_REVEAL: &str = "interaction.route_pre_reveal_violations";
pub(crate) const VERIFY_RULE_INT_SCROLL_CONT: &str = "interaction.smooth_scroll_continuity";
pub(crate) const VERIFY_RULE_INT_SCROLL_JUMP: &str = "interaction.scrollbar_grab_max_jump_px";
pub(crate) const VERIFY_RULE_INT_WEBVIEW_F0: &str = "interaction.webview_frame0_native_dispatches";
pub(crate) const VERIFY_RULE_INT_PORTAL_DRIFT: &str = "interaction.portal_pointer_move_rgb_drift";
pub(crate) const VERIFY_RULE_INT_3D_BOOST: &str = "interaction.boost_3d_dropout_count";
pub(crate) const VERIFY_RULE_INT_3D_NPC: &str = "interaction.npc_3d_deadlock_count";
pub(crate) const VERIFY_RULE_INT_FS_PARITY: &str = "interaction.fullscreen_parity_violations";
pub(crate) const VERIFY_RULE_INT_FS_CLOSE_CLICK: &str =
    "interaction.fullscreen_close_click_failures";
pub(crate) const VERIFY_RULE_PERF_P50: &str = "perf.frame_latency_p50_ms";
pub(crate) const VERIFY_RULE_PERF_P95: &str = "perf.frame_latency_p95_ms";
pub(crate) const VERIFY_RULE_PERF_P99: &str = "perf.frame_latency_p99_ms";
pub(crate) const VERIFY_RULE_PERF_TTFF: &str = "perf.cold_ttff_ms";
pub(crate) const VERIFY_RULE_PERF_ALLOCS: &str = "perf.steady_state_alloc_count";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VERIFY_RULE_ISOLATED_WORKER: &str = "protocol.isolated_worker_failed";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VERIFY_REASON_ISOLATED_WORKER: &str =
    "isolated headless verification worker failed before producing a report";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VERIFY_ISOLATED_WORKER_NAME: &str = "euv-verify-isolated";
pub(crate) const VERIFY_RULE_PERF_IDLE_LIVE_FPS: &str = "perf.idle_live_fps";
pub(crate) const VERIFY_RULE_PERF_IDLE_PRES_FPS: &str = "perf.idle_present_fps";
pub(crate) const VERIFY_RULE_PERF_IDLE_REDRAWS: &str = "perf.idle_redraw_count";
pub(crate) const VERIFY_RULE_PERF_IDLE_CPU: &str = "perf.idle_cpu_percent";
pub(crate) const VERIFY_RULE_PERF_IDLE_RSS: &str = "perf.idle_rss_bytes";
pub(crate) const VERIFY_RULE_PERF_LONG_SCROLL_P95: &str = "perf.long_scroll_latency_p95_ms";
pub(crate) const VERIFY_RULE_PERF_SOAK_FRAMES: &str = "perf.soak_frames_completed";
pub(crate) const VERIFY_RULE_PERF_SOAK_NODE_DRIFT: &str = "perf.soak_live_node_drift";
pub(crate) const VERIFY_RULE_PERF_SOAK_P95: &str = "perf.soak_latency_p95_ms";
pub(crate) const VERIFY_RULE_PERF_FS_OPEN_P95: &str = "perf.fullscreen_open_p95_ms";
pub(crate) const VERIFY_RULE_PERF_FS_IDLE_REDRAWS: &str = "perf.fullscreen_idle_redraw_count";
pub(crate) const VERIFY_RULE_PERF_FS_BLUR_COUNT: &str = "perf.fullscreen_full_viewport_blur_count";
pub(crate) const VERIFY_METRIC_LABEL_LONG_SCROLL_P95: &str = "long_scroll_latency_p95_ms";
pub(crate) const VERIFY_METRIC_LABEL_SOAK_P95: &str = "soak_latency_p95_ms";
pub(crate) const VERIFY_METRIC_LABEL_FS_OPEN_P95: &str = "fullscreen_open_p95_ms";
pub(crate) const VERIFY_PROBE_FS_BODY_TEXT: &str = "Fullscreen Content Surface";
pub(crate) const VERIFY_ERR_FS_IDLE_REDRAWS_NONZERO: &str =
    "fullscreen_idle_redraw_count must be 0 on pass verdict";
pub(crate) const VERIFY_ERR_FS_BLUR_COUNT_NONZERO: &str =
    "fullscreen_full_viewport_blur_count must be 0 on pass verdict";
pub(crate) const VERIFY_ERR_VERIFIER_VERSION_EMPTY: &str = "verifier_version must not be empty";
pub(crate) const VERIFY_ERR_IDLE_RSS_HEADLESS: &str =
    "idle_rss_bytes cannot be measured in headless_cpu mode";
pub(crate) const VERIFY_ERR_IDLE_RSS_ZERO: &str = "idle_rss_bytes must be > 0 when measured";
pub(crate) const VERIFY_ERR_SOAK_FRAMES_UNOBS: &str =
    "soak_frames_completed cannot be unobservable on pass verdict";
pub(crate) const VERIFY_ERR_SOAK_DRIFT_UNOBS: &str =
    "soak_live_node_drift cannot be unobservable on pass verdict";
pub(crate) const VERIFY_ERR_SOAK_DRIFT_NONZERO: &str =
    "soak_live_node_drift must be 0 on pass verdict";
pub(crate) const VERIFY_SOAK_FRAME_COUNT: u32 = 120;
pub(crate) const VERIFY_LONG_SCROLL_ROW_COUNT: usize = 200;
pub(crate) const VERIFY_LONG_SCROLL_WARMUP_STEPS: usize = 4;
pub(crate) const VERIFY_LONG_SCROLL_MEASURE_STEPS: usize = 32;
pub(crate) const VERIFY_RULE_VIS_SHARPNESS: &str = "visual.hidpi_sharpness_score";
pub(crate) const VERIFY_RULE_VIS_CONTRAST: &str = "visual.wcag_contrast_floor";
pub(crate) const VERIFY_RULE_VIS_3D_FLICKER: &str = "visual.temporal_3d_flicker_variance";
pub(crate) const VERIFY_RULE_VIS_SSIM: &str = "visual.reference_ssim";
pub(crate) const VERIFY_RULE_VIS_PSNR: &str = "visual.reference_psnr_db";
pub(crate) const VERIFY_RULE_VIS_GPU_ERRORS: &str = "visual.gpu_validation_errors";
pub(crate) const VERIFY_RULE_VIS_CONSOLE_ERRORS: &str = "visual.console_errors";
pub(crate) const VERIFY_RULE_VIS_GHOST_PIXELS: &str = "visual.stale_ghost_pixel_count";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const VERIFY_WASM_REQ_DISPLAY_SNAPSHOT: &str = "{\"op\":\"display_snapshot\"}";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const VERIFY_WASM_REQ_EVENT_TRACE: &str = "{\"op\":\"event_trace\"}";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const VERIFY_WASM_REQ_RUNTIME_TELEMETRY: &str = "{\"op\":\"runtime_telemetry\"}";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const VERIFY_WASM_REQ_PANIC_FORENSICS: &str = "{\"op\":\"panic_forensics\"}";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const VERIFY_WASM_REQ_DIAGNOSTICS: &str = "{\"op\":\"diagnostics\"}";
pub(crate) const VERIFY_ERR_GHOST_UNOBS: &str =
    "stale_ghost_pixel_count cannot be unobservable on pass verdict in headless_cpu mode";
pub(crate) const VERIFY_CMD_KIND_FILL_RECT: &str = "fill_rect";
pub(crate) const VERIFY_CMD_KIND_STROKE_RECT: &str = "stroke_rect";
pub(crate) const VERIFY_CMD_KIND_TEXT_RUN: &str = "text_run";
pub(crate) const VERIFY_CMD_KIND_IMAGE: &str = "image";
pub(crate) const VERIFY_CMD_KIND_BLUR: &str = "backdrop_blur";
pub(crate) const VERIFY_CMD_KIND_CLIP: &str = "clip";
pub(crate) const VERIFY_CMD_KIND_OTHER: &str = "other";
pub(crate) const VERIFY_NODE_KIND_VIEW: &str = "view";
pub(crate) const VERIFY_NODE_KIND_TEXT: &str = "text";
pub(crate) const VERIFY_NODE_KIND_IMAGE: &str = "image";
pub(crate) const VERIFY_NODE_KIND_INPUT: &str = "input";
pub(crate) const VERIFY_NODE_KIND_CANVAS: &str = "canvas";
pub(crate) const VERIFY_NODE_KIND_SCROLL: &str = "scroll_view";
pub(crate) const VERIFY_NODE_KIND_PORTAL: &str = "portal";
pub(crate) const VERIFY_NODE_KIND_OTHER: &str = "other";
pub(crate) const VERIFY_METRIC_LABEL_P50: &str = "frame_latency_p50_ms";
pub(crate) const VERIFY_METRIC_LABEL_P95: &str = "frame_latency_p95_ms";
pub(crate) const VERIFY_METRIC_LABEL_P99: &str = "frame_latency_p99_ms";
pub(crate) const VERIFY_METRIC_LABEL_TTFF: &str = "cold_ttff_ms";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VERIFY_DIAG_FAIL_PNG_PREFIX: &str = "euv-verify-failure";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const VERIFY_PNG_EXT: &str = "ppm";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_KEY: &str = "op";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_SUITE_ARG_KEY: &str = "suite";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_COMMIT_ARG_KEY: &str = "commit_sha";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_FAIL_FAST_KEY: &str = "fail_fast";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ACTION_ARG_KEY: &str = "action";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_VERIFY_PROTOCOL: &str = "verify_protocol";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_DISPLAY_SNAPSHOT: &str = "display_snapshot";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_EVENT_TRACE: &str = "event_trace";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_RUNTIME_TELEMETRY: &str = "runtime_telemetry";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_PANIC_FORENSICS: &str = "panic_forensics";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_DISPATCH_ACTION: &str = "dispatch_action";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_DIAGNOSTICS: &str = "diagnostics";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_EXPLAIN_HIT_TEST: &str = "explain_hit_test";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_AUDIT_ANOMALIES: &str = "audit_anomalies";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_CAPTURE_SCREENSHOT: &str = "capture_screenshot";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_COMPACT_SNAPSHOT: &str = "compact_snapshot";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_OP_SCHEMA_REQUEST: &str = "schema_request";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_REQUEST_ARG_KEY: &str = "request";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_INVALID_PROTOCOL_REQ: &str = "INVALID_PROTOCOL_REQUEST";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_UNSUPPORTED_OP: &str = "UNSUPPORTED_PROTOCOL_OP";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_NO_LIVE_APP: &str = "NO_LIVE_APP_ATTACHED";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_MSG_NO_LIVE_APP: &str =
    "live App handle is required for this protocol operation";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_MSG_INVALID_JSON: &str = "invalid AI protocol JSON request";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_MSG_MISSING_ACTION: &str =
    "dispatch_action requires a valid AiAction in the 'action' field";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_MSG_MISSING_REQUEST: &str =
    "schema_request requires a valid AiSchemaRequest in the 'request' field";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_ERR_MSG_UNKNOWN_OP: &str = "unsupported AI protocol operation";
pub(crate) const VERIFY_ROLE_TEXT: &str = "text";
pub(crate) const VERIFY_ROLE_BUTTON: &str = "button";
pub(crate) const VERIFY_ROLE_INPUT: &str = "textbox";
pub(crate) const VERIFY_ROLE_IMAGE: &str = "image";
pub(crate) const VERIFY_ROLE_CANVAS: &str = "canvas";
pub(crate) const VERIFY_ROLE_SCROLL: &str = "scroll_region";
pub(crate) const VERIFY_ROLE_PORTAL: &str = "dialog";
pub(crate) const VERIFY_ROLE_GENERIC: &str = "generic";
pub(crate) const VERIFY_ROLE_GROUP: &str = "group";
pub(crate) const VERIFY_ROLE_WINDOW: &str = "window";
pub(crate) const VERIFY_ROLE_REGION: &str = "region";
pub(crate) const VERIFY_ROLE_NAVIGATION: &str = "navigation";
pub(crate) const VERIFY_ROLE_HEADING: &str = "heading";
pub(crate) const VERIFY_ROLE_CHECKBOX: &str = "checkbox";
pub(crate) const VERIFY_ROLE_SWITCH: &str = "switch";
pub(crate) const VERIFY_ROLE_SLIDER: &str = "slider";
pub(crate) const VERIFY_ROLE_TAB: &str = "tab";
pub(crate) const VERIFY_ROLE_TAB_LIST: &str = "tab_list";
pub(crate) const VERIFY_ROLE_LIST: &str = "list";
pub(crate) const VERIFY_ROLE_LIST_ITEM: &str = "list_item";
pub(crate) const VERIFY_ROLE_ALERT: &str = "alert";
pub(crate) const VERIFY_ROLE_PROGRESS_BAR: &str = "progress_bar";
pub(crate) const VERIFY_ROLE_LINK: &str = "link";
pub(crate) const VERIFY_ROLE_MENU: &str = "menu";
pub(crate) const VERIFY_ROLE_MENU_ITEM: &str = "menu_item";
pub(crate) const VERIFY_VISUAL_PROBE_WIDTH: u32 = 320;
pub(crate) const VERIFY_VISUAL_PROBE_HEIGHT: u32 = 200;
pub(crate) const VERIFY_VISUAL_PROBE_SCALE: f32 = 2.0;
pub(crate) const VERIFY_VISUAL_PROBE_CLEAR_RGBA: [u8; 4] = [250, 250, 250, 255];
pub(crate) const VERIFY_VISUAL_PROBE_RECTS: [(f32, f32, f32, f32, [u8; 4]); 6] = [
    (16.0, 16.0, 120.0, 24.0, [24, 24, 27, 255]),
    (160.0, 16.0, 144.0, 24.0, [220, 38, 38, 255]),
    (16.0, 56.0, 288.0, 128.0, [17, 24, 39, 255]),
    (32.0, 72.0, 96.0, 96.0, [249, 250, 251, 255]),
    (144.0, 72.0, 144.0, 24.0, [22, 163, 74, 255]),
    (144.0, 104.0, 64.0, 16.0, [37, 99, 235, 255]),
];
pub(crate) const VERIFY_PROBE_BTN_LABEL: &str = "Fullscreen";
pub(crate) const VERIFY_PROBE_ITEM_PREFIX: &str = "Verify Row";
pub(crate) const VERIFY_PROBE_CARD_PREFIX: &str = "Metric Card";
#[cfg(all(
    any(test, debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
pub(crate) const VERIFY_VIEWPORTS_ARG_KEY: &str = "viewports";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_GLOBAL_BRIDGE: &str = "__euvAiProtocol";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_INVOKE: &str = "invoke";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_VERIFY: &str = "verifyProtocol";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_DISPLAY: &str = "displaySnapshot";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_EVENTS: &str = "eventTrace";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_TELEMETRY: &str = "runtimeTelemetry";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_PANICS: &str = "panicForensics";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_ACTION: &str = "dispatchAction";
#[cfg(all(
    target_arch = "wasm32",
    not(feature = "guest-wasm"),
    any(debug_assertions, feature = "devtools")
))]
pub(crate) const VERIFY_WASM_FN_DIAGNOSTICS: &str = "diagnostics";
