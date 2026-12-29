/// Default capacity of the bounded non-blocking `CandidateMailbox`.
pub const DEFAULT_CANDIDATE_MAILBOX_CAPACITY: usize = 4;

/// Default maximum size in bytes allowed for a single downloaded artifact (`64 MiB`).
pub const DEFAULT_MAX_ARTIFACT_BYTES: u64 = 64 * 1024 * 1024;

/// Default HTTP connect and read timeout in milliseconds for update requests.
pub const DEFAULT_UPDATE_HTTP_TIMEOUT_MS: u64 = 5_000;

/// Default SSE reconnect backoff interval in milliseconds.
pub const DEFAULT_SSE_RECONNECT_MS: u64 = 100;

/// Dedicated OS thread name assigned to the background `UpdateWorker`.
pub const UPDATE_WORKER_THREAD_NAME: &str = "euv-update-worker";

/// Environment variable overriding the dynamic hot-update server base URL.
pub const ENV_EUV_UPDATE_URL: &str = "EUV_UPDATE_URL";

/// Environment variable overriding the dynamic hot-update release channel name.
pub const ENV_EUV_UPDATE_CHANNEL: &str = "EUV_UPDATE_CHANNEL";

/// Environment variable configuring the persistent on-device hot-update cache directory.
pub const ENV_EUV_UPDATE_CACHE_DIR: &str = "EUV_UPDATE_CACHE_DIR";

/// Environment variable configuring an explicit HTTP forward proxy for hot updates.
pub const ENV_EUV_PROXY_URL: &str = "EUV_PROXY_URL";

/// Standard uppercase HTTPS proxy environment variable consulted by `resolve_proxy_env`.
pub const ENV_HTTPS_PROXY: &str = "HTTPS_PROXY";

/// Standard uppercase HTTP proxy environment variable consulted by `resolve_proxy_env`.
pub const ENV_HTTP_PROXY: &str = "HTTP_PROXY";

/// Standard lowercase HTTPS proxy environment variable fallback.
pub const ENV_HTTPS_PROXY_LOWER: &str = "https_proxy";

/// Standard lowercase HTTP proxy environment variable fallback.
pub const ENV_HTTP_PROXY_LOWER: &str = "http_proxy";

/// Default hot-update server URL used when `EUV_UPDATE_URL` is unset.
pub const DEFAULT_HOT_UPDATE_SERVER_URL: &str = "http://127.0.0.1:8787";

/// Default hot-update channel name used by `HotUpdateProxyConfig`.
pub const DEFAULT_HOT_UPDATE_CHANNEL: &str = "prod";

/// Default periodic manifest poll fallback cadence in seconds when SSE disconnects.
pub const DEFAULT_POLL_FALLBACK_SECS: u64 = 30;

/// Default HTTP port assumed when an update server URL omits an explicit `:port`.
pub const DEFAULT_UPDATE_HTTP_PORT: u16 = 80;

/// Default HTTPS port assumed when a secure update server URL omits an explicit `:port`.
pub const DEFAULT_UPDATE_HTTPS_PORT: u16 = 443;

/// Relative subdirectory under `cache_dir` storing content-addressed verified OTA blobs.
pub const HOT_UPDATE_CACHE_BLOBS_DIR: &str = "blobs";

/// Filename under `cache_dir` persisting the latest verified active `ReleaseManifest`.
pub const HOT_UPDATE_CACHE_ACTIVE_MANIFEST: &str = "active_manifest.json";

/// Filename under `cache_dir` persisting the prior last-known-good `ReleaseManifest`.
pub const HOT_UPDATE_CACHE_PREV_MANIFEST: &str = "previous_manifest.json";

/// Synthetic `prepared_on_thread` source label identifying a candidate restored offline from disk cache.
pub const UPDATE_CACHE_RESTORE_SOURCE: &str = "euv-update-cache";

/// HTTPS scheme prefix accepted during canonical hot-update URL matching.
pub(crate) const UPDATE_HTTPS_SCHEME: &str = "https://";

/// Canonical loopback hostname alias normalized during hot-update URL comparison.
pub(crate) const LOOPBACK_HOST_LOCALHOST: &str = "localhost";

/// Canonical IPv4 loopback address used as the normalized loopback host key.
pub(crate) const LOOPBACK_HOST_IPV4: &str = "127.0.0.1";

/// Canonical IPv6 loopback address normalized to `LOOPBACK_HOST_IPV4` during URL matching.
pub(crate) const LOOPBACK_HOST_IPV6: &str = "::1";

/// Unspecified IPv4 bind address normalized to `LOOPBACK_HOST_IPV4` during URL matching.
pub(crate) const LOOPBACK_HOST_ANY_IPV4: &str = "0.0.0.0";

/// Temporary filename suffix used for atomic hot-update cache persistence writes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HOT_UPDATE_CACHE_TMP_SUFFIX: &str = ".tmp";

/// Error message when a warmed WASM module emits neither `DynamicNodeSpec` nor `DynamicUpdateBundle`.
pub(crate) const ERR_WASM_EMIT_EMPTY: &str =
    "wasm artifact emitted neither DynamicNodeSpec nor DynamicUpdateBundle";

/// HTTP header name carrying forward-proxy credentials.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_PROXY_AUTHORIZATION: &str = "Proxy-Authorization";

/// HTTP header name keeping forward-proxied SSE streams alive.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_PROXY_CONNECTION: &str = "Proxy-Connection";

/// Standard Base64 encoding alphabet used for HTTP Basic `Proxy-Authorization`.
pub(crate) const BASE64_STD_TABLE: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// HTTP scheme prefix accepted by `HttpReleaseTransport` and URL normalization.
pub(crate) const UPDATE_HTTP_SCHEME: &str = "http://";

/// HTTP header separator marking the end of response headers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_HEADER_END_MARKER: &[u8] = b"\r\n\r\n";

/// HTTP header name for SSE stream resume cursor.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_LAST_EVENT_ID: &str = "Last-Event-ID";

/// HTTP header name for byte-range resume requests.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_RANGE: &str = "Range";

/// HTTP transfer-encoding chunked token.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_TRANSFER_ENCODING_CHUNKED: &str = "chunked";

/// HTTP header key prefix for transfer encoding.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_TRANSFER_ENCODING_KEY: &str = "transfer-encoding";

/// HTTP header key prefix for content length.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HDR_CONTENT_LENGTH_KEY: &str = "content-length";

/// SSE wire prefix for event identifier lines.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SSE_WIRE_ID_PREFIX: &str = "id:";

/// SSE wire prefix for event type lines.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SSE_WIRE_EVENT_PREFIX: &str = "event:";

/// SSE wire prefix for data payload lines.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SSE_WIRE_DATA_PREFIX: &str = "data:";

/// Delivery mode query token for Wasm Component channel.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const QUERY_MODE_WASM: &str = "wasm_component";

/// Delivery mode query token for Declarative Data channel.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const QUERY_MODE_DATA: &str = "declarative_data";

/// Error message when a worker URL does not use `http://` or `https://` or contains invalid characters.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_INVALID_HTTP_BASE_URL: &str =
    "update server base_url must use http:// or https://";

/// Error message when a server returns a malformed HTTP response head.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_MALFORMED_HTTP_RESP: &str = "malformed HTTP response from update server";

/// Error message when an HTTP status code is not 200 or 206.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_HTTP_NON_OK: &str = "unexpected HTTP status from update server";

/// Error message when an artifact WASM binary fails ABI or export validation.
pub(crate) const ERR_WASM_ARTIFACT_ABI: &str = "wasm artifact failed host ABI export check";

/// Error message when a declarative artifact is not valid JSON `DynamicNodeSpec`.
pub(crate) const ERR_DECLARATIVE_JSON: &str =
    "declarative artifact payload is not a valid DynamicNodeSpec";

/// Error message when a cross-route action is denied by host permissions.
pub(crate) const ERR_ACTION_DENIED: &str = "cross-route action is not permitted by host policy";

/// Error message when a cross-route action was cancelled before dispatch.
pub(crate) const ERR_ACTION_CANCELLED: &str =
    "cross-route action cancelled by stale generation token";

/// Error message when no active release generation is installed on the runtime.
pub(crate) const ERR_NO_ACTIVE_GENERATION: &str = "no active release generation installed";

/// Error message when the background update worker thread cannot be spawned.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_WORKER_SPAWN: &str = "failed to spawn background update worker thread";

/// Error message when a network transport is unavailable on `wasm32` in synchronous mode.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_WASM32_SYNC_HTTP: &str =
    "synchronous TCP HTTP transport unavailable on wasm32";

/// Error message when an OTA request header, cursor, or proxy argument contains forbidden control characters.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_INVALID_HTTP_HEADER: &str =
    "invalid HTTP header or proxy value for OTA transport";

/// Error message when native HTTPS OTA transport is unavailable on the current platform.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_HTTPS_TRANSPORT_UNAVAILABLE: &str =
    "native HTTPS OTA transport unavailable on this platform";

/// `curl` executable name used for native desktop HTTPS OTA requests and SSE streams.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const OTA_CMD_CURL: &str = "curl";

/// `curl` silent mode with error diagnostics flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_SILENT_SHOW_ERR: &str = "-sS";

/// `curl` flag following HTTP redirects for HTTPS OTA transfers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_LOCATION: &str = "--location";

/// `curl` connect timeout option flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_CONNECT_TIMEOUT: &str = "--connect-timeout";

/// `curl` maximum total request duration option flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_MAX_TIME: &str = "--max-time";

/// `curl` write-out template option flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_WRITE_OUT: &str = "-w";

/// `curl` custom request header option flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_HEADER: &str = "-H";

/// `curl` explicit forward proxy URL option flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_PROXY: &str = "--proxy";

/// `curl` forward proxy request header option flag.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_PROXY_HEADER: &str = "--proxy-header";

/// `curl` flag prepending HTTP response status line and headers to stdout so SSE streams verify HTTP 200 before going live.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_INCLUDE: &str = "-i";

/// Gzip binary header magic bytes (`1F 8B`) triggering transparent decompression for `.wasm.gz` OTA artifacts.
pub(crate) const OTA_GZIP_MAGIC: &[u8; 2] = &[0x1f, 0x8b];

/// Error diagnostic when inflating a gzip-compressed OTA WebAssembly artifact fails.
pub(crate) const ERR_GZIP_INFLATE: &str = "failed to inflate gzip-compressed OTA wasm artifact";

/// Error diagnostic when the bound `GuestHotSwapManager` is mutably borrowed during release application.
pub(crate) const ERR_GUEST_MGR_BUSY: &str = "guest hot-swap manager busy";

/// LF-only HTTP header terminator accepted alongside `HTTP_HEADER_END_MARKER` when parsing `curl -i` output.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const OTA_HEADER_END_LF: &[u8; 2] = b"\n\n";

/// Lowercase proxy tunnel status phrase skipped when `curl -i` tunnels HTTPS SSE through an HTTP forward proxy.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const OTA_PROXY_ESTABLISHED_LOWER: &str = "connection established";

/// Maximum milliseconds `UpdateWorkerHandle::stop` waits for the background worker thread to join before returning cleanly.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_STOP_JOIN_MAX_MS: u64 = 500;

/// Incremental sleep slice in milliseconds during SSE reconnect backoff so worker stop signals take effect immediately.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_BACKOFF_SLICE_MS: u64 = 50;

/// Prefix matched when extracting HTTP status codes from mobile native HTTP bridge error diagnostics.
#[cfg(any(
    test,
    not(any(
        target_arch = "wasm32",
        target_os = "macos",
        target_os = "linux",
        target_os = "windows"
    ))
))]
pub(crate) const OTA_HTTP_ERR_PREFIX: &str = "HTTP ";

/// `curl` short unbuffered streaming flag for HTTPS SSE sessions.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_NO_BUFFER_SHORT: &str = "-N";

/// `curl` long unbuffered streaming flag for HTTPS SSE sessions.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_FLAG_NO_BUFFER_LONG: &str = "--no-buffer";

/// `curl -w` format sentinel appended after response bytes to report the final HTTP status code.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_CURL_STATUS_WRITE_OUT: &str = "\n__EUV_HTTP_STATUS__:%{http_code}";

/// Byte marker delimiting response payload bytes from the appended `curl` HTTP status code.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const OTA_CURL_STATUS_MARKER_BYTES: &[u8] = b"\n__EUV_HTTP_STATUS__:";

/// `Accept` header sent on HTTPS SSE event streams.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_SSE_ACCEPT_HEADER: &str = "Accept: text/event-stream";

/// `Cache-Control` header sent on HTTPS SSE event streams.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const OTA_SSE_CACHE_CONTROL_HEADER: &str = "Cache-Control: no-cache";

/// POSIX `POLLIN` event mask for non-blocking HTTPS SSE pipe readiness polling.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const OTA_UNIX_POLLIN: i16 = 0x0001;

/// Millisecond timeout per `poll()` cycle on Unix HTTPS SSE streams so worker shutdown reacts promptly.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) const OTA_SSE_POLL_TIMEOUT_MS: i32 = 200;
