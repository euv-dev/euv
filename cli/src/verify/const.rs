/// Default workspace-relative path to the versioned `EuvVerifyProtocol v1` baseline JSON file.
pub const DEFAULT_VERIFY_BASELINE_PATH: &str = "performance/observability/baselines/v1.json";

pub(crate) const VERIFY_HTTP_PATH: &str = "/euv/verify-protocol";
pub(crate) const VERIFY_HTTP_PREFIX: &str = "http://";
pub(crate) const VERIFY_HTTP_HDR_SEP: &[u8] = b"\r\n\r\n";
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
pub(crate) const VERIFY_UNOBS_LABEL: &str = "unobservable";
pub(crate) const VERIFY_ROW_UI: &str = "ui_consistency";
pub(crate) const VERIFY_ROW_INTERACTION: &str = "interaction_logic";
pub(crate) const VERIFY_ROW_PERF: &str = "perf_non_regression";
pub(crate) const VERIFY_ROW_VISUAL: &str = "visual_quality";
