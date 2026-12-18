/// Default workspace-relative path to the versioned `EuvVerifyProtocol v1` baseline JSON file.
pub const DEFAULT_VERIFY_BASELINE_PATH: &str = "performance/observability/baselines/v1.json";

pub(crate) const VERIFY_HTTP_PATH: &str = "/euv/verify-protocol";
pub(crate) const VERIFY_HTTP_DIAG_PATH: &str = "/ai/diagnostics";
pub(crate) const VERIFY_HTTP_QUERY_PATH: &str = "/ai/query";
pub(crate) const VERIFY_HTTP_METHOD_GET: &str = "GET";
pub(crate) const VERIFY_HTTP_METHOD_POST: &str = "POST";
pub(crate) const VERIFY_HTTP_HDR_SEP: &[u8] = b"\r\n\r\n";
pub(crate) const VERIFY_HTTP_QUERY_SUITE: &str = "suite";
pub(crate) const VERIFY_HTTP_QUERY_VIEWPORTS: &str = "viewports";
pub(crate) const VERIFY_HTTP_QUERY_FAIL_FAST: &str = "fail_fast";
pub(crate) const VERIFY_HTTP_QUERY_TRUE: &str = "true";
pub(crate) const VERIFY_HTTP_QUERY_FALSE: &str = "false";
pub(crate) const VERIFY_GIT_PROGRAM: &str = "git";
pub(crate) const VERIFY_GIT_ARG_REV: &str = "rev-parse";
pub(crate) const VERIFY_GIT_ARG_HEAD: &str = "HEAD";
pub(crate) const VERIFY_FALLBACK_COMMIT: &str = "local";
pub(crate) const VERIFY_JSON_KEY_DATA: &str = "data";
pub(crate) const VERIFY_JSON_KEY_OK: &str = "ok";
pub(crate) const VERIFY_JSON_KEY_ERROR: &str = "error";
pub(crate) const VERIFY_STATUS_PASS_TAG: &str = "PASS";
pub(crate) const VERIFY_STATUS_FAIL_TAG: &str = "FAIL";
pub(crate) const VERIFY_STATUS_SKIP_TAG: &str = "SKIP";
pub(crate) const VERIFY_ERR_INVALID_URL: &str =
    "Invalid live verify URL (expected http://host[:port])";
pub(crate) const VERIFY_ERR_MALFORMED_HTTP: &str =
    "Malformed HTTP response from live verify bridge";
pub(crate) const VERIFY_ERR_BRIDGE_FAILED: &str = "Live verify bridge returned an error";
pub(crate) const VERIFY_ERR_INVALID_REPORT: &str =
    "Verify protocol report failed strict validation";
pub(crate) const VERIFY_ERR_INVALID_BASELINE: &str = "Failed to parse verify baseline JSON";
pub(crate) const VERIFY_ERR_INVALID_QUERY_JSON: &str = "Invalid JSON payload supplied to --query";
pub(crate) const VERIFY_ERR_DIAG_REQUIRES_LIVE: &str =
    "--diagnostics and --query require --live-url http://host[:port]";
pub(crate) const VERIFY_UNOBS_LABEL: &str = "unobservable";
pub(crate) const VERIFY_MODE_HEADLESS_CPU: &str = "headless_cpu";
pub(crate) const VERIFY_MODE_LIVE_BRIDGE: &str = "live_bridge";
pub(crate) const VERIFY_ROW_UI: &str = "ui_consistency";
pub(crate) const VERIFY_ROW_INTERACTION: &str = "interaction_logic";
pub(crate) const VERIFY_ROW_PERF: &str = "perf_non_regression";
pub(crate) const VERIFY_ROW_VISUAL: &str = "visual_quality";
pub(crate) const VERIFY_ERR_INVALID_COMPARE: &str =
    "Failed to parse previous verify report JSON for --compare";
pub(crate) const VERIFY_DIFF_HEADER: &str = "observable_diff (prev -> curr):";
pub(crate) const VERIFY_METRIC_UI_ERRORS: &str = "ui.anomaly_error_count";
pub(crate) const VERIFY_METRIC_UI_WARNINGS: &str = "ui.anomaly_warning_count";
pub(crate) const VERIFY_METRIC_UI_WCAG: &str = "ui.min_wcag_contrast_ratio";
pub(crate) const VERIFY_METRIC_UI_ORPHAN_BTN: &str = "ui.orphan_input_button_violations";
pub(crate) const VERIFY_METRIC_UI_INTERIOR_VOID: &str = "ui.interior_blank_void_count";
pub(crate) const VERIFY_METRIC_PERF_P50: &str = "perf.frame_latency_p50_ms";
pub(crate) const VERIFY_METRIC_PERF_P95: &str = "perf.frame_latency_p95_ms";
pub(crate) const VERIFY_METRIC_PERF_P99: &str = "perf.frame_latency_p99_ms";
pub(crate) const VERIFY_METRIC_PERF_TTFF: &str = "perf.cold_ttff_ms";
pub(crate) const VERIFY_METRIC_PERF_ALLOCS: &str = "perf.steady_state_alloc_count";
pub(crate) const VERIFY_METRIC_VIS_SHARP: &str = "visual.hidpi_sharpness_score";
pub(crate) const VERIFY_METRIC_VIS_FLICKER: &str = "visual.temporal_3d_flicker_variance";
pub(crate) const VERIFY_METRIC_VIS_SSIM: &str = "visual.reference_ssim";
pub(crate) const VERIFY_METRIC_VIS_PSNR: &str = "visual.reference_psnr_db";
pub(crate) const VERIFY_METRIC_VIS_GHOST_PX: &str = "visual.stale_ghost_pixel_count";
