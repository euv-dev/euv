use super::*;

/// Optional body accessor for [`HttpFetchRequest`].
impl HttpFetchRequest {
    /// Returns the optional UTF-8 request body payload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Request reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Borrowed request body when set.
    #[must_use]
    pub fn body(&self) -> Option<&str> {
        let Self { body, .. } = self;
        body.as_deref()
    }
}

/// Cross-platform HTTP fetch client entrypoints.
impl HttpFetchClient {
    /// Returns `true` when `method` (case-insensitive, or empty defaulting to `GET`) is supported.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate HTTP method string.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the method is valid.
    #[must_use]
    pub fn is_supported_method(method: &str) -> bool {
        normalize_http_fetch_method(method).is_ok()
    }

    /// Executes an HTTP(S) request synchronously on native targets.
    ///
    /// # Arguments
    ///
    /// - `&HttpFetchRequest` - Request descriptor to execute.
    ///
    /// # Returns
    ///
    /// - `Result<HttpFetchResponse, String>` - HTTP status code and decoded UTF-8 body, or error diagnostic.
    pub fn execute_sync(request: &HttpFetchRequest) -> Result<HttpFetchResponse, String> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: &HttpFetchRequest = request;
            Err(HTTP_FETCH_ERR_SYNC_WASM.to_string())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            execute_http_fetch_native(request)
        }
    }

    /// Dispatches an asynchronous HTTP(S) request (native worker thread + UI-thread callback, or browser `window.fetch` on `wasm32`).
    ///
    /// # Arguments
    ///
    /// - `HttpFetchRequest` - Request descriptor to execute.
    /// - `DoneFn` - Completion callback invoked on the UI thread with the response or error string.
    pub fn fetch_async<DoneFn>(request: HttpFetchRequest, on_done: DoneFn)
    where
        DoneFn: FnOnce(Result<HttpFetchResponse, String>) + 'static,
    {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            execute_http_fetch_web(request, on_done);
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: HttpFetchRequest = request;
            on_done(Err(HTTP_FETCH_ERR_GUEST_WASM.to_string()));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let timeout_ms: u64 = if request.get_timeout_ms() == 0 {
                HTTP_FETCH_DEFAULT_TIMEOUT_MS
            } else {
                request.get_timeout_ms().clamp(100, 120_000)
            };
            let (tx, rx): (Sender<HttpFetchResult>, Receiver<HttpFetchResult>) = channel();
            let _: JoinHandle<()> = spawn(move || {
                let res: HttpFetchResult = execute_http_fetch_native(&request);
                let _: Result<(), SendError<HttpFetchResult>> = tx.send(res);
                notify_frame_needed();
            });
            if Context::has() {
                let ctx: Context = Context::current();
                let deadline: Instant =
                    Instant::now() + Duration::from_millis(timeout_ms.saturating_add(2_000));
                schedule_native_http_fetch_poll(ctx, rx, deadline, on_done);
            } else {
                let res: HttpFetchResult = rx
                    .recv()
                    .unwrap_or_else(|_| Err(HTTP_FETCH_ERR_DISCONNECTED.to_string()));
                on_done(res);
            }
        }
    }
}
