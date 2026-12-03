/// Canonical schema version identifier for versioned UI E2E flow files.
pub const UI_E2E_FLOW_SCHEMA_V1: &str = "euv.ui-e2e.v1";
/// Canonical schema version identifier for UI E2E verdict result artifacts.
pub const UI_E2E_RESULT_SCHEMA_V1: &str = "euv.ui-e2e.result.v1";
/// Canonical schema version identifier for locator-only migration proposal artifacts.
pub const UI_E2E_MIGRATION_SCHEMA_V1: &str = "euv.ui-e2e.migration.v1";
/// Error code emitted when zero visible nodes match a strict unique locator.
pub const E2E_ERR_LOCATOR_NOT_FOUND: &str = "LOCATOR_NOT_FOUND";
/// Error code emitted when more than one visible node matches a strict unique locator.
pub const E2E_ERR_AMBIGUOUS_LOCATOR: &str = "AMBIGUOUS_LOCATOR";
/// Error code emitted when another overlay or node occludes a target's hit-test point.
pub const E2E_ERR_OCCLUDED: &str = "OCCLUDED";
/// Error code emitted when a target control is disabled and cannot be interacted with.
pub const E2E_ERR_DISABLED: &str = "DISABLED";
/// Error code emitted when a bounded wait condition expires without becoming satisfied.
pub const E2E_ERR_WAIT_TIMEOUT: &str = "WAIT_TIMEOUT";
/// Canonical failure taxonomy code for step/wait timeouts.
pub const E2E_ERR_TIMEOUT: &str = "TIMEOUT";
/// Error code emitted when an explicit E2E assertion fails.
pub const E2E_ERR_ASSERTION_FAILED: &str = "ASSERTION_FAILED";
/// Error code emitted when a flow declares an unsupported schema version.
pub const E2E_ERR_UNSUPPORTED_SCHEMA: &str = "UNSUPPORTED_SCHEMA";
/// Error code emitted when the requested execution adapter is unsupported.
pub const E2E_ERR_UNSUPPORTED_ADAPTER: &str = "UNSUPPORTED_ADAPTER";
/// Error code emitted when the execution environment is blocked before running steps.
pub const E2E_ERR_ENVIRONMENT_BLOCKED: &str = "ENVIRONMENT_BLOCKED";
/// Error code emitted when a migration proposal attempts to alter original assertions.
pub const E2E_ERR_ASSERTION_MUTATION_FORBIDDEN: &str = "ASSERTION_MUTATION_FORBIDDEN";
/// Error code emitted when runtime stepping or action dispatch fails.
pub const E2E_ERR_RUNTIME_ERROR: &str = "RUNTIME_ERROR";
/// Error code emitted when a flow carries an approved retirement record.
pub const E2E_ERR_FLOW_RETIRED: &str = "FLOW_RETIRED";
/// Default bounded per-step timeout in milliseconds.
pub const UI_E2E_DEFAULT_TIMEOUT_MS: u64 = 5_000;
/// Maximum permitted bounded per-step timeout in milliseconds.
pub const UI_E2E_MAX_TIMEOUT_MS: u64 = 30_000;
/// Maximum permitted bounded clean retry count for transient failures.
pub const UI_E2E_MAX_RETRIES: u32 = 3;
/// Default safety cap on frames stepped per wait loop when bounded by monotonic/virtual clock.
pub const UI_E2E_DEFAULT_FRAME_SAFETY_CAP: usize = 2_000;
/// Default virtual millisecond increment per frame when using an injected virtual clock.
pub const UI_E2E_DEFAULT_VIRTUAL_FRAME_MS: u64 = 16;
/// Canonical schema version identifier for cross-platform AI UI parity audit reports.
pub const AI_PARITY_SCHEMA_V1: &str = "euv.ai.parity.v1";
/// Adapter identifier reported by `LivePlatformAiSession` across all 14 target platforms.
pub const E2E_ADAPTER_LIVE_PLATFORM: &str = "live-platform-ai-session";

pub(crate) const E2E_SECRET_REF_PREFIX: &str = "E2E_SECRET_";
pub(crate) const E2E_STEP_PREFIX_CLICK: &str = "click";
pub(crate) const E2E_STEP_PREFIX_TYPE: &str = "type";
pub(crate) const E2E_STEP_PREFIX_SCROLL: &str = "scroll";
pub(crate) const E2E_STEP_PREFIX_DRAG: &str = "drag";
pub(crate) const E2E_STEP_PREFIX_KEY: &str = "key";
pub(crate) const E2E_STEP_PREFIX_ASSERT: &str = "assert";
pub(crate) const E2E_STEP_PREFIX_WAIT: &str = "wait";
pub(crate) const E2E_MSG_ZERO_MATCHES: &str = "zero matches";
pub(crate) const E2E_MSG_MISSING_TARGET: &str = "step requires a target locator";
pub(crate) const E2E_MSG_UNSUPPORTED_SCHEMA: &str = "unsupported ui-e2e schema version";
pub(crate) const E2E_MSG_UNSUPPORTED_MIGRATION_SCHEMA: &str = "unsupported ui-e2e migration schema";
pub(crate) const E2E_MSG_MISSING_SECRET: &str = "referenced secret value was not supplied";
pub(crate) const E2E_MSG_MISSING_FIXTURE: &str = "referenced fixture value was not supplied";
pub(crate) const E2E_MSG_NODE_STILL_VISIBLE: &str = "node remained visible";
pub(crate) const E2E_MSG_ASSERTION_MUTATED: &str = "locator migration must not modify assertions";
pub(crate) const E2E_MSG_LAUNCH_STEP: &str = "launch frame step";
pub(crate) const E2E_MSG_ZERO_OVERFLOW: &str = "zero horizontal overflow";
pub(crate) const E2E_MSG_ZERO_OVERLAP: &str = "zero text overlap";
pub(crate) const E2E_DEFAULT_ADAPTER: &str = "headless";
pub(crate) const E2E_ADAPTER_TERMINAL_CLI: &str = "terminal-cli-pipe";
pub(crate) const E2E_ADAPTER_TERMINAL_TUI: &str = "terminal-tui-pty";
pub(crate) const E2E_EVENT_PASSED: &str = "passed";
pub(crate) const E2E_EVENT_FAILED: &str = "failed";
pub(crate) const E2E_ADAPTER_UNAVAILABLE_DEFAULT: &str =
    "platform host adapter is not attached in this environment (never substituting headless)";
pub(crate) const E2E_ADAPTER_HEADLESS_NOTE: &str =
    "executed in headless simulated mode (does not replace real OS/device acceptance)";
pub(crate) const E2E_CLI_UNSUPPORTED_GRAPHICAL: &str =
    "pure text CLI adapter does not fabricate graphical pointer clicks or screenshots";
pub(crate) const E2E_TUI_NO_GRID: &str = "terminal TUI grid buffer is empty";
pub(crate) const HTML_ESC_AMP: &str = "&amp;";
pub(crate) const HTML_ESC_LT: &str = "&lt;";
pub(crate) const HTML_ESC_GT: &str = "&gt;";
pub(crate) const HTML_ESC_QUOT: &str = "&quot;";
pub(crate) const HTML_ESC_APOS: &str = "&#39;";
pub(crate) const HTML_NONE_DASH: &str = "-";
pub(crate) const HTML_HEADLESS_BANNER: &str = "Headless Simulated Run (Not Real Device Acceptance)";
pub(crate) const HTML_REAL_DEVICE_BANNER: &str = "Real Platform / Host Input Verified";
pub(crate) const HTML_EMULATOR_BANNER: &str =
    "Emulator / Simulator Run (Distinct From Physical Device)";
pub(crate) const HTML_TERMINAL_BANNER: &str = "Terminal PTY / CLI Pipe Run";
pub(crate) const HTML_REPORT_CSS: &str = "body{font-family:-apple-system,BlinkMacSystemFont,Segoe UI,sans-serif;margin:24px;color:#18181b;background:#fafafa}table{border-collapse:collapse;width:100%;margin:16px 0;background:#fff}th,td{border:1px solid #e4e4e7;padding:8px 10px;text-align:left;font-size:13px}th{background:#f4f4f5}.badge{display:inline-block;padding:3px 10px;border-radius:999px;font-weight:700;font-size:12px}.passed{background:#dcfce7;color:#166534}.failed{background:#fee2e2;color:#991b1b}.flaky{background:#fef3c7;color:#92400e}.retired,.blocked,.unsupported{background:#e4e4e7;color:#3f3f46}.banner{padding:10px 14px;border-radius:6px;background:#eef2ff;border:1px solid #c7d2fe;margin:12px 0;font-size:13px}.card{background:#fff;border:1px solid #e4e4e7;border-radius:8px;padding:14px;margin:12px 0}";
pub(crate) const HTML_TABLE_CLOSE: &str = "</tbody></table>";
