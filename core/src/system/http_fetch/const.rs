/// Default HTTP fetch timeout in milliseconds.
pub const HTTP_FETCH_DEFAULT_TIMEOUT_MS: u64 = 15_000;

/// Maximum permitted HTTP response body size in bytes (4 MiB).
pub const HTTP_FETCH_MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const HTTP_FETCH_SCHEME_HTTP: &str = "http://";
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const HTTP_FETCH_SCHEME_HTTPS: &str = "https://";
pub(crate) const HTTP_FETCH_METHOD_GET: &str = "GET";
pub(crate) const HTTP_FETCH_METHOD_POST: &str = "POST";
pub(crate) const HTTP_FETCH_METHOD_PUT: &str = "PUT";
pub(crate) const HTTP_FETCH_METHOD_PATCH: &str = "PATCH";
pub(crate) const HTTP_FETCH_METHOD_DELETE: &str = "DELETE";
pub(crate) const HTTP_FETCH_METHOD_HEAD: &str = "HEAD";
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const HTTP_FETCH_ERR_INVALID_URL: &str =
    "HTTP fetch URL must start with http:// or https:// and contain a valid host";
pub(crate) const HTTP_FETCH_ERR_UNSUPPORTED_METHOD: &str =
    "HTTP fetch method must be one of GET, POST, PUT, PATCH, DELETE, HEAD";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_POLL_INTERVAL_MS: u64 = 10;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_HEADER_END: &[u8] = b"\r\n\r\n";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_HDR_TRANSFER_ENCODING: &str = "transfer-encoding";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_HDR_CHUNKED: &str = "chunked";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_HDR_CONTENT_LENGTH: &str = "content-length";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_HDR_HOST: &str = "host";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_HDR_CONNECTION: &str = "connection";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_ERR_MALFORMED_RESP: &str = "malformed HTTP response";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_ERR_CONNECT: &str = "failed to connect to HTTP host";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_ERR_DNS: &str = "failed to resolve HTTP host";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_ERR_BODY_LIMIT: &str = "HTTP response exceeded 4 MiB safety cap";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_ERR_TIMEOUT: &str = "HTTP fetch request timed out";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const HTTP_FETCH_ERR_DISCONNECTED: &str = "HTTP fetch worker disconnected";
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_FETCH_CMD_CURL: &str = "curl";
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_FETCH_CURL_SILENT: &str = "-sS";
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_FETCH_CURL_MAX_TIME: &str = "--max-time";
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_FETCH_CURL_DATA_BIN: &str = "--data-binary";
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) const HTTP_FETCH_CURL_STATUS_FMT: &str = "\n%{http_code}";
#[cfg(not(any(
    target_arch = "wasm32",
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)))]
pub(crate) const HTTP_FETCH_ERR_HTTPS_UNAVAILABLE: &str =
    "HTTPS transport is unavailable on this platform";
#[cfg(target_arch = "wasm32")]
pub(crate) const HTTP_FETCH_ERR_SYNC_WASM: &str =
    "synchronous HTTP fetch is unavailable on wasm32; use fetch_async";
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const HTTP_FETCH_ERR_GUEST_WASM: &str =
    "HTTP fetch is unavailable inside guest-wasm sandbox";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HTTP_FETCH_ERR_NO_WINDOW: &str = "browser window is unavailable for fetch";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HTTP_FETCH_ERR_BAD_RESP: &str = "browser fetch returned non-Response value";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HTTP_FETCH_JS_THEN: &str = "then";
