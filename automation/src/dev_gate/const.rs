/// Default localhost address for the dev-only AI Schema HTTP/JSON inspector server.
pub const DEV_AI_INSPECTOR_ADDR: &str = "127.0.0.1:4174";
/// Default fixed bounded control queue capacity between the async network worker and UI thread.
pub const DEV_BRIDGE_QUEUE_CAPACITY: usize = 16;
/// Structured backpressure error code emitted with HTTP `429 Too Many Requests` when the bounded control queue is saturated.
pub const DEV_BRIDGE_ERR_BACKPRESSURE: &str = "BACKPRESSURE";
/// Structured error code emitted with HTTP `403 Forbidden` when an action is attempted on a read-only session.
pub const DEV_BRIDGE_ERR_ACTION_FORBIDDEN: &str = "ACTION_FORBIDDEN";
/// Structured error code emitted with HTTP `401 Unauthorized` when a session token is missing or invalid.
pub const DEV_BRIDGE_ERR_UNAUTHORIZED: &str = "SESSION_UNAUTHORIZED";
/// Structured error code emitted with HTTP `401 Unauthorized` when a short-lived session token has expired.
pub const DEV_BRIDGE_ERR_SESSION_EXPIRED: &str = "SESSION_EXPIRED";
/// Default UI-thread frame budget in microseconds for `DevAutomationBridge::poll`.
pub const DEV_BRIDGE_DEFAULT_BUDGET_US: u64 = 2_000;
/// HTTP header carrying a short-lived dev automation capability session token.
pub const DEV_BRIDGE_HEADER_SESSION_TOKEN: &str = "x-euv-session-token";

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_METHOD_OPTIONS: &str = "OPTIONS";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_SCHEMA: &str = "/schema";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_SCHEMA: &str = "/ai/schema";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_SNAPSHOT: &str = "/snapshot";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_SNAPSHOT: &str = "/ai/snapshot";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_SNAPSHOT_V2: &str = "/ai/snapshot/v2";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_OBSERVATION: &str = "/ai/observation";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_A11Y: &str = "/ai/a11y";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_HEALTH: &str = "/ai/health";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_QUERY: &str = "/query";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_QUERY: &str = "/ai/query";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_ACTION: &str = "/ai/action";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_CONFIG: &str = "/ai/config";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_BATCH: &str = "/ai/batch";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_SCRIPT: &str = "/ai/script";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_E2E: &str = "/ai/e2e";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_DIAGNOSTICS: &str = "/ai/diagnostics";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_HIT_TEST: &str = "/ai/hit-test";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_AI_ANOMALIES: &str = "/ai/anomalies";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_VERIFY_PROTOCOL: &str = "/euv/verify-protocol";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_DISPLAY_SNAPSHOT: &str = "/euv/display-snapshot";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_EVENT_TRACE: &str = "/euv/event-trace";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_RUNTIME_TELEMETRY: &str = "/euv/runtime-telemetry";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_PANIC_FORENSICS: &str = "/euv/panic-forensics";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_PATH_DYNAMIC_UI_TELEMETRY: &str = "/euv/dynamic-ui-telemetry";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_SUITE_PREFIX: &str = "suite=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_VIEWPORTS_PREFIX: &str = "viewports=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_FAIL_FAST_PREFIX: &str = "fail_fast=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_X_PREFIX: &str = "x=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_Y_PREFIX: &str = "y=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_STRICT_PREFIX: &str = "strict=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_GHOST_PREFIX: &str = "ghost=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_LAYOUT_PREFIX: &str = "layout=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_COMPACT_PREFIX: &str = "compact=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_DIFF_SINCE_SEQ_PREFIX: &str = "diff_since_seq=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_MAX_NODES_PREFIX: &str = "max_nodes=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_INCLUDE_REFS_PREFIX: &str = "include_refs=";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_FIELD_SELECTOR: &str = "selector";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_QUERY_TRUE: &str = "true";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_HEADER_CONTENT_LENGTH: &str = "content-length";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_HEADER_AUTHORIZATION: &str = "authorization";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_BEARER_PREFIX: &str = "Bearer ";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_HEADER_SEP_BYTES: &[u8] = b"\r\n\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_OK: &str = "200 OK";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_BAD_REQUEST: &str = "400 Bad Request";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_UNAUTHORIZED: &str = "401 Unauthorized";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_FORBIDDEN: &str = "403 Forbidden";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_TOO_MANY_REQUESTS: &str = "429 Too Many Requests";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_SERVICE_UNAVAILABLE: &str = "503 Service Unavailable";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_GATEWAY_TIMEOUT: &str = "504 Gateway Timeout";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_MAX_CONCURRENT_SOCKETS: usize = 64;
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_READ_TIMEOUT_MS: u64 = 500;
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_UI_REPLY_TIMEOUT_MS: u64 = 5_000;
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_WRITE_TIMEOUT_MS: u64 = 250;
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const BRIDGE_WORKER_NAME: &str = "euv-dev-bridge";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const BRIDGE_IDLE_SLEEP_US: u64 = 250;
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const DEFAULT_APP_SCOPE: &str = "euv-dev-app";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const LOOPBACK_IPV4_PREFIX: &str = "127.";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const LOOPBACK_LOCALHOST: &str = "localhost";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const LOOPBACK_IPV4: &str = "127.0.0.1";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const LOOPBACK_IPV6: &str = "::1";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const LOOPBACK_IPV6_BRACKET: &str = "[::1]";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_HEADER_HOST: &str = "host";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_HEADER_ORIGIN: &str = "origin";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_ORIGIN_SCHEME_HTTP: &str = "http";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_ORIGIN_SCHEME_HTTPS: &str = "https";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_ORIGIN_SCHEME_SEPARATOR: &str = "://";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_RESPONSE_PREFIX: &str = "HTTP/1.1 ";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_LINE_END: &str = "\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_JSON_CONTENT_TYPE: &str = "Content-Type: application/json\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CONTENT_LENGTH_PREFIX: &str = "Content-Length: ";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CONTENT_LENGTH_ZERO: &str = "Content-Length: 0\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CONNECTION_CLOSE: &str = "Connection: close\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CORS_ALLOW_ORIGIN_PREFIX: &str = "Access-Control-Allow-Origin: ";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CORS_VARY_ORIGIN: &str = "Vary: Origin\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CORS_ALLOW_METHODS: &str =
    "Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_CORS_ALLOW_HEADERS: &str =
    "Access-Control-Allow-Headers: Content-Type, Authorization, X-Euv-Session-Token\r\n";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HTTP_STATUS_NO_CONTENT: &str = "204 No Content";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_INVALID_ACTION_JSON: &str = "Invalid AI action JSON";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_INVALID_CONFIG_JSON: &str = "Invalid AI config JSON";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_INVALID_BATCH_JSON: &str = "Invalid AI batch JSON";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_INVALID_SCRIPT_JSON: &str = "Invalid AI test script JSON";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_INVALID_E2E_JSON: &str = "Invalid UI E2E flow JSON";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_QUEUE_SATURATED: &str = "Dev automation control queue is saturated";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_BRIDGE_SHUTDOWN: &str = "Dev automation bridge is shutting down";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_UI_TIMEOUT: &str = "UI thread did not respond within timeout";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_ACTION_FORBIDDEN: &str = "Action request denied: read-only capability session";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_SESSION_UNAUTHORIZED: &str =
    "Action request requires an active ReadAndAct session token";
/// Structured error code emitted with HTTP `403 Forbidden` when a request Origin is outside the loopback allowlist.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const DEV_BRIDGE_ERR_ORIGIN_FORBIDDEN: &str = "ORIGIN_FORBIDDEN";
/// Structured error code emitted with HTTP `403 Forbidden` when a request Host is not a loopback authority.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const DEV_BRIDGE_ERR_HOST_FORBIDDEN: &str = "HOST_FORBIDDEN";
/// Error message emitted when a browser Origin is outside the loopback allowlist.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_ORIGIN_FORBIDDEN: &str = "Request origin is not allowed";
/// Error message emitted when a Host header is missing or outside the loopback allowlist.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_HOST_FORBIDDEN: &str = "Request host is not allowed";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_SESSION_EXPIRED: &str = "Session capability token has expired";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_NO_OBSERVATION: &str = "No observation frame has been published yet";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_CODE_INVALID_JSON: &str = "INVALID_JSON";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_CODE_BRIDGE_SHUTDOWN: &str = "BRIDGE_SHUTDOWN";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const HEALTH_STATUS_OK: &str = "ok";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_CODE_UI_TIMEOUT: &str = "UI_TIMEOUT";
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub(crate) const ERR_CODE_NO_OBSERVATION: &str = "NO_OBSERVATION";
