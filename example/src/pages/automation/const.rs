pub(crate) const AUTOMATION_TITLE: &str = "AI Bridge & Automation";
pub(crate) const AUTOMATION_SUBTITLE: &str = "AI Schema v2 live JSON tree preview, DevBridge endpoint status, UiAutomator action runner, and layout anomaly checks.";
pub(crate) const AUTOMATION_SCHEMA_CARD_TITLE: &str = "AI Schema v2 Live JSON Tree Preview";
pub(crate) const AUTOMATION_SCHEMA_CARD_SUB: &str = "Same-frame SceneTree, A11y role/bounds, reactive arena, and window telemetry serialized in AI Schema v2 shape.";
pub(crate) const AUTOMATION_BTN_REFRESH_SCHEMA: &str = "Refresh Schema Snapshot";
pub(crate) const AUTOMATION_ANOMALY_CARD_TITLE: &str = "Layout Anomaly Checker";
pub(crate) const AUTOMATION_ANOMALY_CARD_SUB: &str = "Deterministic scan for horizontal overflow, zero-sized interactive targets, and off-screen clipping.";
pub(crate) const AUTOMATION_BTN_RUN_ANOMALY: &str = "Run Layout Anomaly Check";
pub(crate) const AUTOMATION_ANOMALY_READY: &str =
    "Ready — run anomaly audit to verify live SceneTree geometry.";
pub(crate) const AUTOMATION_ANOMALY_CLEAN: &str = "Clean — 0 layout anomalies detected";
pub(crate) const AUTOMATION_BRIDGE_CARD_TITLE: &str = "DevBridge Endpoint Status";
pub(crate) const AUTOMATION_BRIDGE_CARD_SUB: &str = "Non-blocking async HTTP+JSON bridge active with the devtools feature and compiled to 0 bytes in default release builds.";
pub(crate) const AUTOMATION_BRIDGE_ACTIVE: &str = "dev-active";
pub(crate) const AUTOMATION_BRIDGE_OFF: &str = "0B-release";
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) const AUTOMATION_SCHEMA_V2: &str = "euv.ai.schema.v2";
/// Stripped schema label shown in release builds and sandboxed `guest-wasm` modules.
#[cfg(any(
    not(any(debug_assertions, feature = "devtools")),
    all(target_arch = "wasm32", feature = "guest-wasm")
))]
pub(crate) const AUTOMATION_SCHEMA_STRIPPED: &str = "stripped-in-release";
pub(crate) const AUTOMATION_BRIDGE_ENDPOINTS: &str = "GET  /ai/schema      | /ai/observation\nGET  /ai/snapshot    | /ai/a11y | /ai/health\nPOST /ai/query       | /ai/action | /ai/script\nHeader: x-euv-session-token (0B in release)";
pub(crate) const AUTOMATION_RUNNER_CARD_TITLE: &str = "Interactive UiAutomator Action Runner";
pub(crate) const AUTOMATION_RUNNER_CARD_SUB: &str =
    "Query live scene nodes by text/A11y label and execute deterministic automation actions.";
pub(crate) const AUTOMATION_QUERY_DEFAULT: &str = "Refresh";
pub(crate) const AUTOMATION_QUERY_PLACEHOLDER: &str = "Selector text or A11y label...";
pub(crate) const AUTOMATION_BTN_QUERY_NODES: &str = "Query Scene Nodes";
pub(crate) const AUTOMATION_BTN_SANDBOX_CLICK: &str = "Click Sandbox Target";
pub(crate) const AUTOMATION_BTN_THEME_ACTION: &str = "Toggle Theme Action";
pub(crate) const AUTOMATION_BTN_CLEAR_LOG: &str = "Clear Action Log";
pub(crate) const AUTOMATION_QUERY_IDLE: &str =
    "Enter a text or A11y query and click Query Scene Nodes.";
pub(crate) const AUTOMATION_LOG_EMPTY: &str = "No UiAutomator actions executed yet.";
pub(crate) const AUTOMATION_LOG_LIMIT: usize = 5;
pub(crate) const AUTOMATION_PREVIEW_NODE_LIMIT: usize = 8;
