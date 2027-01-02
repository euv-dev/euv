use super::*;

/// Cross-platform HTTP(S) request descriptor executed by [`HttpFetchClient`].
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct HttpFetchRequest {
    /// Target `http://` or `https://` URL.
    pub(crate) url: String,
    /// HTTP method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`).
    pub(crate) method: String,
    /// Optional UTF-8 request body payload.
    #[new(skip)]
    #[get(skip)]
    pub(crate) body: Option<String>,
    /// Custom HTTP request headers.
    #[new(skip)]
    pub(crate) headers: BTreeMap<String, String>,
    /// Connect and read timeout in milliseconds (`0` defaults to `HTTP_FETCH_DEFAULT_TIMEOUT_MS`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) timeout_ms: u64,
}

/// Cross-platform HTTP(S) response returned by [`HttpFetchClient`].
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct HttpFetchResponse {
    /// HTTP status code (for example `200`, `404`, `500`).
    #[get(type(copy))]
    pub(crate) status: u16,
    /// UTF-8 decoded response body text.
    pub(crate) body: String,
}

/// Zero-sized namespace executing cross-platform HTTP(S) requests on native threads and browser `window.fetch`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HttpFetchClient;
