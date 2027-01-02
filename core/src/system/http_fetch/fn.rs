use super::*;

/// Validates and normalizes an HTTP method name to uppercase.
///
/// # Arguments
///
/// - `&str` - Raw method string (empty defaults to `GET`).
///
/// # Returns
///
/// - `Result<String, String>` - Normalized method name or validation error.
pub(crate) fn normalize_http_fetch_method(raw: &str) -> Result<String, String> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return Ok(HTTP_FETCH_METHOD_GET.to_string());
    }
    let upper: String = trimmed.to_ascii_uppercase();
    if is_supported_http_fetch_method(&upper) {
        Ok(upper)
    } else {
        Err(HTTP_FETCH_ERR_UNSUPPORTED_METHOD.to_string())
    }
}

/// Returns `true` when `method` is an allowed HTTP fetch verb.
///
/// # Arguments
///
/// - `&str` - Uppercase HTTP method token.
///
/// # Returns
///
/// - `bool` - Whether the verb is supported.
#[must_use]
pub(crate) fn is_supported_http_fetch_method(method: &str) -> bool {
    matches!(
        method,
        HTTP_FETCH_METHOD_GET
            | HTTP_FETCH_METHOD_POST
            | HTTP_FETCH_METHOD_PUT
            | HTTP_FETCH_METHOD_PATCH
            | HTTP_FETCH_METHOD_DELETE
            | HTTP_FETCH_METHOD_HEAD
    )
}

/// Parses and validates an `http://` or `https://` URL into `(is_https, authority, path_and_query)`.
///
/// # Arguments
///
/// - `&str` - Raw target URL.
///
/// # Returns
///
/// - `Result<(bool, String, String), String>` - Parsed scheme flag, host:port authority, and request target path.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) fn parse_http_fetch_url(url: &str) -> Result<(bool, String, String), String> {
    let trimmed: &str = url.trim();
    if trimmed.bytes().any(|b: u8| b < 0x20 || b == 0x7f) {
        return Err(HTTP_FETCH_ERR_INVALID_URL.to_string());
    }
    let (is_https, rest): (bool, &str) =
        if let Some(s) = trimmed.strip_prefix(HTTP_FETCH_SCHEME_HTTP) {
            (false, s)
        } else if let Some(s) = trimmed.strip_prefix(HTTP_FETCH_SCHEME_HTTPS) {
            (true, s)
        } else {
            return Err(HTTP_FETCH_ERR_INVALID_URL.to_string());
        };
    let split_idx: usize = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority: &str = &rest[..split_idx];
    if authority.is_empty() || authority.contains('@') || authority.contains(' ') {
        return Err(HTTP_FETCH_ERR_INVALID_URL.to_string());
    }
    let raw_tail: &str = &rest[split_idx..];
    let no_frag: &str = raw_tail.split('#').next().unwrap_or("");
    let path_and_query: String = if no_frag.is_empty() {
        "/".to_string()
    } else if no_frag.starts_with('?') {
        format!("/{no_frag}")
    } else {
        no_frag.to_string()
    };
    Ok((is_https, authority.to_string(), path_and_query))
}

/// Strips CR/LF and NUL characters from an HTTP header name or value to prevent header injection.
///
/// # Arguments
///
/// - `&str` - Raw header component.
///
/// # Returns
///
/// - `String` - Sanitized single-line header component.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn sanitize_http_header_token(raw: &str) -> String {
    raw.chars()
        .filter(|ch: &char| *ch != '\r' && *ch != '\n' && *ch != '\0')
        .collect()
}

/// Resolves a host or `host:port` authority into a `host:port` string with default HTTP port `80`.
///
/// # Arguments
///
/// - `&str` - Parsed authority segment.
///
/// # Returns
///
/// - `String` - Authority guaranteed to include an explicit port.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn authority_with_default_http_port(authority: &str) -> String {
    if authority.starts_with('[') {
        if authority.contains("]:") {
            authority.to_string()
        } else {
            format!("{authority}:80")
        }
    } else if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:80")
    }
}

/// Decodes an HTTP/1.1 chunked transfer-encoded payload up to `HTTP_FETCH_MAX_BODY_BYTES`.
///
/// # Arguments
///
/// - `&[u8]` - Raw chunked response body bytes.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decoded payload bytes or framing error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn decode_http_fetch_chunked_body(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut out: Vec<u8> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < raw.len() {
        let Some(rel_crlf) = raw[cursor..].windows(2).position(|w: &[u8]| w == b"\r\n") else {
            return Err(HTTP_FETCH_ERR_MALFORMED_RESP.to_string());
        };
        let size_line: &str = from_utf8(&raw[cursor..cursor + rel_crlf])
            .map_err(|_: Utf8Error| HTTP_FETCH_ERR_MALFORMED_RESP.to_string())?;
        let hex_part: &str = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len: usize = usize::from_str_radix(hex_part, 16)
            .map_err(|_| HTTP_FETCH_ERR_MALFORMED_RESP.to_string())?;
        cursor = cursor.saturating_add(rel_crlf + 2);
        if chunk_len == 0 {
            break;
        }
        if out.len().saturating_add(chunk_len) > HTTP_FETCH_MAX_BODY_BYTES {
            return Err(HTTP_FETCH_ERR_BODY_LIMIT.to_string());
        }
        let end: usize = cursor.saturating_add(chunk_len);
        if end > raw.len() {
            return Err(HTTP_FETCH_ERR_MALFORMED_RESP.to_string());
        }
        out.extend_from_slice(&raw[cursor..end]);
        cursor = end;
        if raw.get(cursor..cursor + 2) == Some(b"\r\n") {
            cursor += 2;
        }
    }
    Ok(out)
}

/// Builds sanitized `curl` CLI arguments for a desktop HTTPS fetch request.
///
/// # Arguments
///
/// - `&str` - Validated `https://` URL.
/// - `&str` - Normalized uppercase HTTP method.
/// - `Option<&str>` - Optional request body string.
/// - `&BTreeMap<String, String>` - Sanitized HTTP request headers.
/// - `u64` - Timeout in milliseconds.
///
/// # Returns
///
/// - `Vec<String>` - Argument list passed to `curl`.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn build_curl_https_args(
    url: &str,
    method: &str,
    body: Option<&str>,
    headers: &BTreeMap<String, String>,
    timeout_ms: u64,
) -> Vec<String> {
    let timeout_secs: u64 = timeout_ms.div_ceil(1000).max(1);
    let mut args: Vec<String> = vec![
        HTTP_FETCH_CURL_SILENT.to_string(),
        "-X".to_string(),
        method.to_string(),
        HTTP_FETCH_CURL_MAX_TIME.to_string(),
        timeout_secs.to_string(),
        "-w".to_string(),
        HTTP_FETCH_CURL_STATUS_FMT.to_string(),
    ];
    for (key, val) in headers.iter() {
        let clean_k: String = sanitize_http_header_token(key);
        let clean_v: String = sanitize_http_header_token(val);
        if !clean_k.is_empty() {
            args.push("-H".to_string());
            args.push(format!("{clean_k}: {clean_v}"));
        }
    }
    if let Some(payload) = body {
        args.push(HTTP_FETCH_CURL_DATA_BIN.to_string());
        args.push(payload.to_string());
    }
    args.push(url.to_string());
    args
}

/// Parses `curl -w '\n%{http_code}'` stdout bytes into an [`HttpFetchResponse`].
///
/// # Arguments
///
/// - `&[u8]` - Raw stdout bytes returned by `curl`.
///
/// # Returns
///
/// - `Result<HttpFetchResponse, String>` - Parsed HTTP status and body, or validation error.
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) fn parse_curl_https_output(stdout_bytes: &[u8]) -> Result<HttpFetchResponse, String> {
    if stdout_bytes.len() > HTTP_FETCH_MAX_BODY_BYTES + 16 {
        return Err(HTTP_FETCH_ERR_BODY_LIMIT.to_string());
    }
    let Some(nl_pos) = stdout_bytes.iter().rposition(|b: &u8| *b == b'\n') else {
        return Err(HTTP_FETCH_ERR_MALFORMED_RESP.to_string());
    };
    let status_str: &str = from_utf8(&stdout_bytes[nl_pos + 1..])
        .map_err(|_: Utf8Error| HTTP_FETCH_ERR_MALFORMED_RESP.to_string())?
        .trim();
    let status: u16 = status_str
        .parse::<u16>()
        .map_err(|_| HTTP_FETCH_ERR_MALFORMED_RESP.to_string())?;
    let body_text: String = String::from_utf8_lossy(&stdout_bytes[..nl_pos]).into_owned();
    Ok(HttpFetchResponse {
        status,
        body: body_text,
    })
}

/// Executes a synchronous HTTPS request via system `curl` on desktop targets.
///
/// # Arguments
///
/// - `&str` - Validated `https://` URL.
/// - `&str` - Normalized uppercase HTTP method.
/// - `Option<&str>` - Optional request body string.
/// - `&BTreeMap<String, String>` - Sanitized HTTP request headers.
/// - `u64` - Timeout in milliseconds.
///
/// # Returns
///
/// - `Result<HttpFetchResponse, String>` - HTTP response or transport error.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn execute_https_fetch_desktop(
    url: &str,
    method: &str,
    body: Option<&str>,
    headers: &BTreeMap<String, String>,
    timeout_ms: u64,
) -> Result<HttpFetchResponse, String> {
    let args: Vec<String> = build_curl_https_args(url, method, body, headers, timeout_ms);
    let output: Output = Command::new(HTTP_FETCH_CMD_CURL)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|err: io::Error| err.to_string())?;
    if !output.status.success() {
        let err_text: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if err_text.is_empty() {
            format!("curl exited {:?}", output.status.code())
        } else {
            err_text
        });
    }
    parse_curl_https_output(&output.stdout)
}

/// Executes a synchronous HTTP/HTTPS request on native platforms.
///
/// # Arguments
///
/// - `&HttpFetchRequest` - Validated request descriptor.
///
/// # Returns
///
/// - `Result<HttpFetchResponse, String>` - HTTP status code and response text or error message.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn execute_http_fetch_native(
    request: &HttpFetchRequest,
) -> Result<HttpFetchResponse, String> {
    let method: String = normalize_http_fetch_method(request.get_method())?;
    let (is_https, authority, path_and_query): (bool, String, String) =
        parse_http_fetch_url(request.get_url())?;
    let timeout_ms: u64 = if request.get_timeout_ms() == 0 {
        HTTP_FETCH_DEFAULT_TIMEOUT_MS
    } else {
        request.get_timeout_ms().clamp(100, 120_000)
    };
    if is_https {
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        {
            return execute_https_fetch_desktop(
                request.get_url().trim(),
                &method,
                request.body(),
                request.get_headers(),
                timeout_ms,
            );
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            let _: (String, String, u64) = (authority, path_and_query, timeout_ms);
            return Err(HTTP_FETCH_ERR_HTTPS_UNAVAILABLE.to_string());
        }
    }
    let dial_target: String = authority_with_default_http_port(&authority);
    let addrs: Vec<SocketAddr> = dial_target
        .to_socket_addrs()
        .map_err(|err: io::Error| format!("{HTTP_FETCH_ERR_DNS}: {err}"))?
        .collect();
    let timeout: Duration = Duration::from_millis(timeout_ms);
    let mut connected: Option<TcpStream> = None;
    let mut last_err: String = HTTP_FETCH_ERR_CONNECT.to_string();
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(err) => {
                last_err = format!("{HTTP_FETCH_ERR_CONNECT}: {err}");
            }
        }
    }
    let Some(mut stream) = connected else {
        return Err(last_err);
    };
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
    let body_bytes: &[u8] = request.body().map(str::as_bytes).unwrap_or(&[]);
    let mut req_buf: String =
        format!("{method} {path_and_query} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n");
    for (key, val) in request.get_headers().iter() {
        let clean_k: String = sanitize_http_header_token(key);
        let clean_v: String = sanitize_http_header_token(val);
        let lower_k: String = clean_k.to_ascii_lowercase();
        if !clean_k.is_empty()
            && lower_k != HTTP_FETCH_HDR_HOST
            && lower_k != HTTP_FETCH_HDR_CONNECTION
            && lower_k != HTTP_FETCH_HDR_CONTENT_LENGTH
        {
            req_buf.push_str(&clean_k);
            req_buf.push_str(": ");
            req_buf.push_str(&clean_v);
            req_buf.push_str("\r\n");
        }
    }
    if !body_bytes.is_empty() || method == HTTP_FETCH_METHOD_POST || method == HTTP_FETCH_METHOD_PUT
    {
        req_buf.push_str(&format!("Content-Length: {}\r\n", body_bytes.len()));
    }
    req_buf.push_str("\r\n");
    let mut req_bytes: Vec<u8> = req_buf.into_bytes();
    if !body_bytes.is_empty() {
        req_bytes.extend_from_slice(body_bytes);
    }
    stream
        .write_all(&req_bytes)
        .map_err(|err: io::Error| err.to_string())?;
    let _: Result<(), io::Error> = stream.flush();
    let max_raw_bytes: usize = HTTP_FETCH_MAX_BODY_BYTES.saturating_add(65_536);
    let mut raw: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk: [u8; 4096] = [0u8; 4096];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                if raw.len().saturating_add(n) > max_raw_bytes {
                    return Err(HTTP_FETCH_ERR_BODY_LIMIT.to_string());
                }
                raw.extend_from_slice(&chunk[..n]);
            }
            Err(err) if err.kind() == ErrorKind::Interrupted => continue,
            Err(err) => return Err(err.to_string()),
        }
    }
    let Some(head_end) = raw
        .windows(HTTP_FETCH_HEADER_END.len())
        .position(|w: &[u8]| w == HTTP_FETCH_HEADER_END)
    else {
        return Err(HTTP_FETCH_ERR_MALFORMED_RESP.to_string());
    };
    let head_str: &str = from_utf8(&raw[..head_end])
        .map_err(|_: Utf8Error| HTTP_FETCH_ERR_MALFORMED_RESP.to_string())?;
    let mut lines: Lines<'_> = head_str.lines();
    let status_line: &str = lines.next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|tok: &str| tok.parse::<u16>().ok())
        .ok_or_else(|| HTTP_FETCH_ERR_MALFORMED_RESP.to_string())?;
    let mut is_chunked: bool = false;
    let mut content_length: Option<usize> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let key_lower: String = k.trim().to_ascii_lowercase();
            let val_trimmed: &str = v.trim();
            if key_lower == HTTP_FETCH_HDR_TRANSFER_ENCODING
                && val_trimmed
                    .to_ascii_lowercase()
                    .contains(HTTP_FETCH_HDR_CHUNKED)
            {
                is_chunked = true;
            } else if key_lower == HTTP_FETCH_HDR_CONTENT_LENGTH {
                content_length = val_trimmed.parse::<usize>().ok();
            }
        }
    }
    let raw_body: &[u8] = &raw[head_end + HTTP_FETCH_HEADER_END.len()..];
    let decoded_bytes: Vec<u8> = if method == HTTP_FETCH_METHOD_HEAD {
        Vec::new()
    } else if is_chunked {
        decode_http_fetch_chunked_body(raw_body)?
    } else if let Some(cl) = content_length {
        if cl > HTTP_FETCH_MAX_BODY_BYTES {
            return Err(HTTP_FETCH_ERR_BODY_LIMIT.to_string());
        }
        raw_body[..cl.min(raw_body.len())].to_vec()
    } else {
        if raw_body.len() > HTTP_FETCH_MAX_BODY_BYTES {
            return Err(HTTP_FETCH_ERR_BODY_LIMIT.to_string());
        }
        raw_body.to_vec()
    };
    let body: String = String::from_utf8_lossy(&decoded_bytes).into_owned();
    Ok(HttpFetchResponse { status, body })
}

/// Schedules a lightweight UI-thread timeout poll draining `rx` and delivering the result to `on_done`.
///
/// # Arguments
///
/// - `Context` - Active UI context used to schedule polling timeouts.
/// - `Receiver<Result<HttpFetchResponse, String>>` - One-shot channel receiving the worker result.
/// - `Instant` - Absolute poll deadline preventing leaked timers.
/// - `DoneFn` - UI-thread completion callback.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn schedule_native_http_fetch_poll<DoneFn>(
    ctx: Context,
    rx: Receiver<Result<HttpFetchResponse, String>>,
    deadline: Instant,
    on_done: DoneFn,
) where
    DoneFn: FnOnce(Result<HttpFetchResponse, String>) + 'static,
{
    let poll_ctx: Context = ctx.clone();
    let _: u64 = ctx.schedule_timeout(HTTP_FETCH_POLL_INTERVAL_MS, move || match rx.try_recv() {
        Ok(result) => {
            on_done(result);
            notify_frame_needed();
        }
        Err(TryRecvError::Disconnected) => {
            on_done(Err(HTTP_FETCH_ERR_DISCONNECTED.to_string()));
            notify_frame_needed();
        }
        Err(TryRecvError::Empty) => {
            if Instant::now() >= deadline {
                on_done(Err(HTTP_FETCH_ERR_TIMEOUT.to_string()));
                notify_frame_needed();
            } else {
                schedule_native_http_fetch_poll(poll_ctx, rx, deadline, on_done);
            }
        }
    });
}

/// Attaches fulfillment and rejection handlers to a JS `Promise`.
///
/// # Arguments
///
/// - `&Promise` - Target JS promise.
/// - `&JsValue` - Fulfillment callback closure.
/// - `&JsValue` - Rejection callback closure.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_http_attach_promise_then2(promise: &Promise, on_ok: &JsValue, on_err: &JsValue) {
    if let Ok(then_val) = Reflect::get(promise.as_ref(), &JsValue::from_str(HTTP_FETCH_JS_THEN))
        && let Ok(then_fn) = then_val.dyn_into::<Function>()
    {
        let _: Result<JsValue, JsValue> = then_fn.call2(promise.as_ref(), on_ok, on_err);
    }
}

/// Dispatches an asynchronous browser `window.fetch` request on `wasm32` targets.
///
/// # Arguments
///
/// - `HttpFetchRequest` - Validated request descriptor.
/// - `DoneFn` - UI-thread completion callback invoked with the HTTP response or error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn execute_http_fetch_web<DoneFn>(request: HttpFetchRequest, on_done: DoneFn)
where
    DoneFn: FnOnce(Result<HttpFetchResponse, String>) + 'static,
{
    let method: String = match normalize_http_fetch_method(request.get_method()) {
        Ok(m) => m,
        Err(err) => {
            on_done(Err(err));
            return;
        }
    };
    if let Err(err) = parse_http_fetch_url(request.get_url()) {
        on_done(Err(err));
        return;
    }
    let Some(win) = window() else {
        on_done(Err(HTTP_FETCH_ERR_NO_WINDOW.to_string()));
        return;
    };
    let init: RequestInit = RequestInit::new();
    init.set_method(&method);
    init.set_mode(RequestMode::Cors);
    if !request.get_headers().is_empty() {
        let headers_obj: Object = Object::new();
        for (key, val) in request.get_headers().iter() {
            let clean_k: String = sanitize_http_header_token(key);
            let clean_v: String = sanitize_http_header_token(val);
            if !clean_k.is_empty() {
                let _: Result<bool, JsValue> = Reflect::set(
                    headers_obj.as_ref(),
                    &JsValue::from_str(&clean_k),
                    &JsValue::from_str(&clean_v),
                );
            }
        }
        init.set_headers(headers_obj.as_ref());
    }
    if let Some(payload) = request.body() {
        init.set_body(&JsValue::from_str(payload));
    }
    let promise: Promise = win.fetch_with_str_and_init(request.get_url().trim(), &init);
    let done_slot: WebHttpFetchDoneSlot = Rc::new(RefCell::new(Some(Box::new(on_done))));
    let done_ok: WebHttpFetchDoneSlot = Rc::clone(&done_slot);
    let on_resp: JsValue = Closure::once_into_js(move |resp_val: JsValue| {
        let Ok(resp) = resp_val.dyn_into::<Response>() else {
            if let Ok(mut guard) = done_ok.try_borrow_mut()
                && let Some(cb) = guard.take()
            {
                cb(Err(HTTP_FETCH_ERR_BAD_RESP.to_string()));
            }
            notify_frame_needed();
            return;
        };
        let status: u16 = resp.status();
        let Ok(text_promise) = resp.text() else {
            if let Ok(mut guard) = done_ok.try_borrow_mut()
                && let Some(cb) = guard.take()
            {
                cb(Ok(HttpFetchResponse {
                    status,
                    body: String::new(),
                }));
            }
            notify_frame_needed();
            return;
        };
        let done_text: WebHttpFetchDoneSlot = Rc::clone(&done_ok);
        let on_text: JsValue = Closure::once_into_js(move |txt_val: JsValue| {
            let body: String = txt_val.as_string().unwrap_or_default();
            if let Ok(mut guard) = done_text.try_borrow_mut()
                && let Some(cb) = guard.take()
            {
                cb(Ok(HttpFetchResponse { status, body }));
            }
            notify_frame_needed();
        });
        let done_terr: WebHttpFetchDoneSlot = Rc::clone(&done_ok);
        let on_terr: JsValue = Closure::once_into_js(move |err_val: JsValue| {
            if let Ok(mut guard) = done_terr.try_borrow_mut()
                && let Some(cb) = guard.take()
            {
                cb(Err(format!("{err_val:?}")));
            }
            notify_frame_needed();
        });
        web_http_attach_promise_then2(&text_promise, &on_text, &on_terr);
    });
    let on_err: JsValue = Closure::once_into_js(move |err_val: JsValue| {
        if let Ok(mut guard) = done_slot.try_borrow_mut()
            && let Some(cb) = guard.take()
        {
            cb(Err(format!("{err_val:?}")));
        }
        notify_frame_needed();
    });
    web_http_attach_promise_then2(&promise, &on_resp, &on_err);
}
