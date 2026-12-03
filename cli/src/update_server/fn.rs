use super::*;

/// Validates that a store path component (`project`, `channel`, `track`, `stage_id`) contains no traversal or slashes.
///
/// # Arguments
///
/// - `&str` - Candidate identifier segment.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when safe, or `InvalidInput`.
pub fn validate_store_identifier(ident: &str) -> io::Result<()> {
    let all_allowed: bool = ident.bytes().all(|blue_val: u8| {
        blue_val.is_ascii_alphanumeric()
            || blue_val == ASCII_HYPHEN
            || blue_val == ASCII_UNDERSCORE
            || blue_val == ASCII_DOT
    });
    if ident.is_empty()
        || ident == "."
        || ident == ".."
        || ident.contains("..")
        || ident.contains('/')
        || ident.contains('\\')
        || !all_allowed
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{ERR_INVALID_STORE_IDENT}: `{ident}`"),
        ));
    }
    Ok(())
}

/// Resolves the external proxy-aware base URL from `--proxy-base` or incoming reverse-proxy headers (`X-Forwarded-Proto`, `X-Forwarded-Host`, `X-Forwarded-Prefix`).
///
/// # Arguments
///
/// - `&str` - Explicitly configured `--proxy-base` value (may be empty).
/// - `Option<&str>` - Optional `X-Forwarded-Proto` header value.
/// - `Option<&str>` - Optional `X-Forwarded-Host` header value.
/// - `Option<&str>` - Optional `X-Forwarded-Prefix` header value.
///
/// # Returns
///
/// - `Option<String>` - Normalized proxy base URL or prefix without trailing slash, if any.
#[must_use]
pub fn resolve_proxy_base_url(
    configured_proxy_base: &str,
    fwd_proto: Option<&str>,
    fwd_host: Option<&str>,
    fwd_prefix: Option<&str>,
) -> Option<String> {
    let explicit: &str = configured_proxy_base.trim().trim_end_matches('/');
    if !explicit.is_empty() {
        return Some(explicit.to_string());
    }
    let clean_prefix: String = fwd_prefix
        .map(|text_value: &str| {
            let trimmed: &str = text_value.trim().trim_end_matches('/');
            if trimmed.is_empty() {
                String::new()
            } else if trimmed.starts_with('/') {
                trimmed.to_string()
            } else {
                format!("/{trimmed}")
            }
        })
        .unwrap_or_default();
    if let Some(host_raw) = fwd_host {
        let host: &str = host_raw
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .trim_end_matches('/');
        if !host.is_empty() {
            let proto: &str = fwd_proto
                .and_then(|label_str: &str| label_str.split(',').next())
                .map(str::trim)
                .filter(|point_val: &&str| !point_val.is_empty())
                .unwrap_or("http");
            return Some(format!("{proto}://{host}{clean_prefix}"));
        }
    }
    if !clean_prefix.is_empty() {
        return Some(clean_prefix);
    }
    None
}

/// Applies permissive CORS response headers for browser and cross-origin proxy clients.
///
/// # Arguments
///
/// - `&mut Context` - Active Hyperlane request context.
#[cfg(feature = "update-server")]
pub(crate) fn apply_update_cors_headers(ctx: &mut Context) {
    let _: &mut Response = ctx
        .get_mut_response()
        .set_header(UPDATE_HDR_CORS_ORIGIN, UPDATE_VAL_CORS_ANY)
        .set_header(UPDATE_HDR_CORS_METHODS, UPDATE_VAL_CORS_METHODS)
        .set_header(UPDATE_HDR_CORS_HEADERS, UPDATE_VAL_CORS_HEADERS)
        .set_header(UPDATE_HDR_CORS_EXPOSE, UPDATE_VAL_CORS_EXPOSE);
}

/// Formats the Hyperlane SSE topic name isolating events per `(project, channel)`.
///
/// # Arguments
///
/// - `&str` - Logical project identifier.
/// - `&str` - Release channel name.
///
/// # Returns
///
/// - `String` - Canonical SSE topic key.
#[must_use]
pub fn sse_topic_for_channel(project: &str, channel: &str) -> String {
    format!("{project}:{channel}")
}

/// Parses an HTTP `Range: bytes=start-[end]` header against a blob of `total_len` bytes.
///
/// # Arguments
///
/// - `Option<&str>` - Raw `Range` header value, if present.
/// - `usize` - Total immutable blob length in bytes.
///
/// # Returns
///
/// - `ByteRangeSpec` - Full, inclusive byte slice, or invalid range indicator.
#[must_use]
pub fn parse_http_byte_range(header: Option<&str>, total_len: usize) -> ByteRangeSpec {
    let Some(raw) = header else {
        return ByteRangeSpec::Full;
    };
    let trimmed: &str = raw.trim();
    let Some(spec) = trimmed.strip_prefix(RANGE_BYTES_PREFIX) else {
        return ByteRangeSpec::Invalid;
    };
    if spec.contains(',') || total_len == 0 {
        return ByteRangeSpec::Invalid;
    }
    let Some((start_str, end_str)) = spec.split_once('-') else {
        return ByteRangeSpec::Invalid;
    };
    let start_trimmed: &str = start_str.trim();
    let end_trimmed: &str = end_str.trim();
    if start_trimmed.is_empty() {
        let Ok(suffix_len) = end_trimmed.parse::<usize>() else {
            return ByteRangeSpec::Invalid;
        };
        if suffix_len == 0 {
            return ByteRangeSpec::Invalid;
        }
        let start: usize = total_len.saturating_sub(suffix_len);
        return ByteRangeSpec::Slice {
            start,
            end: total_len - 1,
        };
    }
    let Ok(start) = start_trimmed.parse::<usize>() else {
        return ByteRangeSpec::Invalid;
    };
    if start >= total_len {
        return ByteRangeSpec::Invalid;
    }
    let end: usize = if end_trimmed.is_empty() {
        total_len - 1
    } else {
        let Ok(parsed_end) = end_trimmed.parse::<usize>() else {
            return ByteRangeSpec::Invalid;
        };
        parsed_end.min(total_len - 1)
    };
    if end < start {
        return ByteRangeSpec::Invalid;
    }
    ByteRangeSpec::Slice { start, end }
}

/// Atomically writes `bytes` to `target` using a sibling temp file, `sync_all()`, atomic rename, and parent directory sync.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
/// - `&[u8]` - Complete file bytes to persist crash-safely.
///
/// # Returns
///
/// - `io::Result<()>` - Crash-safe persistence outcome.
pub(crate) fn atomic_write_synced(target: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    let seq: u64 = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = process::id();
    let file_name: String = target
        .file_name()
        .map(|item_count: &OsStr| item_count.to_string_lossy().into_owned())
        .unwrap_or_else(|| "tmp".to_string());
    let tmp_path: PathBuf = target.with_file_name(format!(".{file_name}.tmp.{pid}.{seq}"));
    {
        let mut file: File = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&tmp_path, target)?;
    #[cfg(unix)]
    if let Some(parent) = target.parent()
        && let Ok(dir) = File::open(parent)
    {
        let _: io::Result<()> = dir.sync_all();
    }
    Ok(())
}

/// Returns the current UNIX epoch timestamp in seconds.
///
/// # Returns
///
/// - `u64` - Whole seconds elapsed since `UNIX_EPOCH`.
#[must_use]
pub(crate) fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_secs())
        .unwrap_or(0)
}

/// Parses a delivery mode query token into `DeliveryChannelMode`.
///
/// # Arguments
///
/// - `Option<&str>` - Optional query string value.
///
/// # Returns
///
/// - `DeliveryChannelMode` - Resolved channel delivery mode (defaults to `WasmComponent`).
#[cfg(feature = "update-server")]
#[must_use]
pub(crate) fn parse_delivery_mode_token(raw: Option<&str>) -> DeliveryChannelMode {
    match raw.map(str::trim) {
        Some(tok) if tok.eq_ignore_ascii_case(MODE_TOKEN_DATA) => {
            DeliveryChannelMode::DeclarativeData
        }
        _ => DeliveryChannelMode::WasmComponent,
    }
}

/// Registers the three read-only dynamic update routes onto an embeddable Hyperlane `Server`.
///
/// # Arguments
///
/// - `&mut Server` - Hyperlane server instance receiving the routes.
/// - `Arc<UpdateServerState>` - Shared update store and SSE pub/sub hub state.
#[cfg(feature = "update-server")]
pub fn register_update_routes(server: &mut Server, state: Arc<UpdateServerState>) {
    let slot: &RwLock<Option<Arc<UpdateServerState>>> =
        DEFAULT_UPDATE_SERVER_STATE.get_or_init(|| RwLock::new(None));
    if let Ok(mut guard) = slot.write() {
        *guard = Some(state);
    }
    let _: &mut Server = server
        .route::<ManifestRouteHook>(UPDATE_ROUTE_MANIFEST)
        .route::<BlobRouteHook>(UPDATE_ROUTE_BLOB)
        .route::<EventsRouteHook>(UPDATE_ROUTE_EVENTS);
}

/// Starts a live read-only Hyperlane HTTP + SSE update server with a background pointer watcher.
///
/// # Arguments
///
/// - `UpdateServerConfig` - Store root, bind address, SSE heartbeat/replay, and poll settings.
///
/// # Returns
///
/// - `io::Result<UpdateServerHandle>` - Running server handle or startup I/O error.
#[cfg(feature = "update-server")]
pub fn start_update_server(config: UpdateServerConfig) -> io::Result<UpdateServerHandle> {
    let mut store: UpdateStore = UpdateStore::new(config.get_store_root().clone());
    store.set_max_artifact_bytes(config.get_max_artifact_bytes());
    store.init_layout()?;
    let sse_config: SseConfig = SseConfig::default()
        .with_heartbeat_ms(config.get_heartbeat_ms())
        .with_retry_ms(config.get_retry_ms())
        .with_replay_capacity(config.get_replay_capacity());
    let state: Arc<UpdateServerState> = Arc::new(
        UpdateServerState::new(store, sse_config).with_proxy_base(config.get_proxy_base().clone()),
    );
    state.sync_store_events_to_sse();
    let runtime_ref: runtime::Runtime = runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let max_attempts: usize = if config.get_port() == 0 { 8 } else { 1 };
    let mut last_err: Option<Error> = None;
    let mut bound_pair: Option<(SocketAddr, ServerControlHook)> = None;
    for _ in 0..max_attempts {
        let candidate_addr: SocketAddr = resolve_bind_addr(config.get_host(), config.get_port())?;
        register_server_state_for_addr(candidate_addr, Arc::clone(&state));
        let mut server_cfg: ServerConfig = ServerConfig::default();
        server_cfg.set_address(candidate_addr.to_string());
        let mut server: Server = Server::from(server_cfg);
        register_update_routes(&mut server, Arc::clone(&state));
        match runtime_ref.block_on(async move { server.run().await }) {
            Ok(control) => {
                bound_pair = Some((candidate_addr, control));
                break;
            }
            Err(err) => {
                unregister_server_state_for_addr(candidate_addr);
                last_err = Some(Error::other(err.to_string()));
            }
        }
    }
    let (resolved_addr, control): (SocketAddr, ServerControlHook) = match bound_pair {
        Some(pair) => pair,
        None => {
            return Err(last_err.unwrap_or_else(|| Error::from(ErrorKind::AddrInUse)));
        }
    };
    let watcher_state: Arc<UpdateServerState> = Arc::clone(&state);
    let poll_ms: u64 = config.get_watch_poll_ms().max(20);
    let _: task::JoinHandle<()> = runtime_ref.spawn(async move {
        run_pointer_watcher_task(watcher_state, poll_ms).await;
    });
    Ok(UpdateServerHandle {
        address: resolved_addr,
        state,
        control: Some(control),
        runtime: Some(runtime_ref),
    })
}

/// Runs the Hyperlane HTTP + SSE update server in blocking CLI mode (or exits immediately when `--once` is set).
///
/// # Arguments
///
/// - `UpdateServerConfig` - Server configuration.
///
/// # Returns
///
/// - `io::Result<UpdateServerReport>` - Machine-readable server startup report.
#[cfg(feature = "update-server")]
pub fn run_update_server_blocking(config: UpdateServerConfig) -> io::Result<UpdateServerReport> {
    let once: bool = config.get_once();
    let mut handle: UpdateServerHandle = start_update_server(config)?;
    let report: UpdateServerReport = handle.report(once);
    if once {
        handle.shutdown();
        return Ok(report);
    }
    eprintln!(
        "[euv-update] serving store={} url={} manifest={} blobs={} events={}",
        report.get_store_root(),
        report.get_url(),
        report.get_manifest_route(),
        report.get_blob_route(),
        report.get_events_route()
    );
    while handle.is_running() {
        thread::sleep(Duration::from_millis(250));
    }
    handle.shutdown();
    Ok(report)
}

/// Returns a clear feature error when `euv update serve` is invoked without the `update-server` feature enabled.
///
/// # Arguments
///
/// - `UpdateServerConfig` - Unused server configuration.
///
/// # Returns
///
/// - `io::Result<UpdateServerReport>` - Always returns `ErrorKind::Unsupported`.
#[cfg(not(feature = "update-server"))]
pub fn run_update_server_blocking(_config: UpdateServerConfig) -> io::Result<UpdateServerReport> {
    Err(Error::new(
        ErrorKind::Unsupported,
        ERR_UPDATE_SERVER_FEATURE_DISABLED,
    ))
}

/// Resolves a concrete `SocketAddr`, allocating an ephemeral port when `port == 0`.
///
/// # Arguments
///
/// - `&str` - Host address string.
/// - `u16` - Requested port (`0` allocates an ephemeral port).
///
/// # Returns
///
/// - `io::Result<SocketAddr>` - Resolved concrete socket address.
#[cfg(feature = "update-server")]
fn resolve_bind_addr(host: &str, port: u16) -> io::Result<SocketAddr> {
    if port != 0 {
        let raw: String = format!("{host}:{port}");
        return raw
            .parse::<SocketAddr>()
            .map_err(|err: AddrParseError| Error::new(ErrorKind::InvalidInput, err.to_string()));
    }
    let probe: TcpListener = TcpListener::bind(format!("{host}:0"))?;
    let addr: SocketAddr = probe.local_addr()?;
    drop(probe);
    Ok(addr)
}

/// Registers `state` for `addr` in the per-listener server registry.
///
/// # Arguments
///
/// - `SocketAddr` - Bound listener address.
/// - `Arc<UpdateServerState>` - Shared server state.
#[cfg(feature = "update-server")]
pub(crate) fn register_server_state_for_addr(addr: SocketAddr, state: Arc<UpdateServerState>) {
    let map: &RwLock<HashMap<SocketAddr, Arc<UpdateServerState>>> =
        UPDATE_SERVER_REGISTRY.get_or_init(|| RwLock::new(HashMap::new()));
    if let Ok(mut guard) = map.write() {
        let _: Option<Arc<UpdateServerState>> = guard.insert(addr, state);
    }
}

/// Removes `addr` from the per-listener server registry upon server shutdown.
///
/// # Arguments
///
/// - `SocketAddr` - Listener address being closed.
#[cfg(feature = "update-server")]
pub(crate) fn unregister_server_state_for_addr(addr: SocketAddr) {
    if let Some(map) = UPDATE_SERVER_REGISTRY.get()
        && let Ok(mut guard) = map.write()
    {
        let _: Option<Arc<UpdateServerState>> = guard.remove(&addr);
    }
}

/// Resolves the `UpdateServerState` associated with the incoming Hyperlane `Stream`.
///
/// # Arguments
///
/// - `&Stream` - Active Hyperlane client stream.
///
/// # Returns
///
/// - `Option<Arc<UpdateServerState>>` - Matching server state if registered.
#[cfg(feature = "update-server")]
pub(crate) fn resolve_server_state(stream: &Stream) -> Option<Arc<UpdateServerState>> {
    if let Ok(local_addr) = stream.get_local_addr()
        && let Some(map) = UPDATE_SERVER_REGISTRY.get()
        && let Ok(guard) = map.read()
        && let Some(found) = guard.get(&local_addr)
    {
        return Some(Arc::clone(found));
    }
    DEFAULT_UPDATE_SERVER_STATE
        .get()
        .and_then(|lock: &RwLock<Option<Arc<UpdateServerState>>>| lock.read().ok())
        .and_then(|guard: RwLockReadGuard<'_, Option<Arc<UpdateServerState>>>| guard.clone())
}

/// Background task polling the filesystem store pointers and event log so separate CLI `publish`/`rollback` processes trigger SSE automatically.
///
/// # Arguments
///
/// - `Arc<UpdateServerState>` - Shared server state.
/// - `u64` - Polling cadence in milliseconds.
#[cfg(feature = "update-server")]
async fn run_pointer_watcher_task(state: Arc<UpdateServerState>, poll_ms: u64) {
    let mut ticker: Interval = interval(Duration::from_millis(poll_ms));
    while state.is_running() {
        let _: Instant = ticker.tick().await;
        if !state.is_running() {
            break;
        }
        state.sync_store_events_to_sse();
    }
}

/// Streams disk-backed `Last-Event-ID` replay frames followed by live `SseSubscription` fan-out and heartbeats.
///
/// # Arguments
///
/// - `&mut Stream` - Active Hyperlane client stream.
/// - `&mut Context` - Active Hyperlane request context.
/// - `Vec<StoredReleaseEvent>` - Persisted events strictly newer than the client's `Last-Event-ID`.
/// - `SseSubscription` - Live Hyperlane SSE subscription attached before replay read.
/// - `&SseConfig` - Heartbeat and reconnect configuration.
///
/// # Returns
///
/// - `Result<(), SseError>` - Completes cleanly when the stream closes or disconnects.
#[cfg(feature = "update-server")]
pub(crate) async fn serve_release_sse_stream(
    stream: &mut Stream,
    ctx: &mut Context,
    replay_events: Vec<StoredReleaseEvent>,
    mut subscription: SseSubscription,
    config: &SseConfig,
) -> Result<(), SseError> {
    SseStream::prepare(ctx);
    apply_update_cors_headers(ctx);
    let _: &mut Response = ctx
        .get_mut_response()
        .set_header(CACHE_CONTROL, UPDATE_SSE_CACHE_CONTROL)
        .set_header(UPDATE_HDR_ACCEL_BUFFERING, UPDATE_VAL_NO_BUFFER);
    let head: ResponseData = ctx.get_mut_response().build_head();
    stream
        .try_send(&head)
        .await
        .map_err(|err: ResponseError| SseError::Transport(err.to_string()))?;
    let mut scratch: Vec<u8> = Vec::with_capacity(256);
    if config.get_retry_ms() > 0 {
        let hint: SseEvent =
            SseEvent::comment_only(UPDATE_SSE_CONNECTED_COMMENT).with_retry(config.get_retry_ms());
        SseStream::send_event_buffered(stream, &hint, &mut scratch).await?;
    }
    let mut last_sent_seq: u64 = 0;
    for rec in replay_events.into_iter() {
        if let Ok(json) = to_string(rec.get_event()) {
            let ui_event: SseEvent = SseEvent::new(json)
                .with_id(rec.get_event_id().to_string())
                .with_event(SSE_EVENT_RELEASE_ACTIVATED);
            SseStream::send_event_buffered(stream, &ui_event, &mut scratch).await?;
            if rec.get_event_id() > last_sent_seq {
                last_sent_seq = rec.get_event_id();
            }
        }
    }
    let heartbeat_ms: u64 = config.get_heartbeat_ms();
    if heartbeat_ms == 0 {
        loop {
            match subscription.recv().await {
                Ok(event) => {
                    let ev_seq: u64 = event
                        .get_id()
                        .as_deref()
                        .and_then(|text_value: &str| text_value.parse::<u64>().ok())
                        .unwrap_or(u64::MAX);
                    if ev_seq <= last_sent_seq {
                        continue;
                    }
                    SseStream::send_event_buffered(stream, &event, &mut scratch).await?;
                    if ev_seq != u64::MAX {
                        last_sent_seq = ev_seq;
                    }
                }
                Err(SseError::Lagged(_)) => continue,
                Err(SseError::ChannelClosed) => return Ok(()),
                Err(err) => return Err(err),
            }
        }
    }
    let heartbeat_frame: Vec<u8> = SseEvent::comment_only(UPDATE_SSE_HEARTBEAT_COMMENT).encode();
    let mut ticker: Interval = interval(Duration::from_millis(heartbeat_ms));
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let _: Instant = ticker.tick().await;
    loop {
        select! {
            _ = ticker.tick() => {
                stream
                    .try_send(&heartbeat_frame)
                    .await
                    .map_err(|err: ResponseError| SseError::Transport(err.to_string()))?;
            }
            next = subscription.recv() => {
                match next {
                    Ok(event) => {
                        let ev_seq: u64 = event
                            .get_id()
                            .as_deref()
                            .and_then(|s: &str| s.parse::<u64>().ok())
                            .unwrap_or(u64::MAX);
                        if ev_seq <= last_sent_seq {
                            continue;
                        }
                        SseStream::send_event_buffered(stream, &event, &mut scratch).await?;
                        if ev_seq != u64::MAX {
                            last_sent_seq = ev_seq;
                        }
                    }
                    Err(SseError::Lagged(_)) => continue,
                    Err(SseError::ChannelClosed) => return Ok(()),
                    Err(err) => return Err(err),
                }
            }
        }
    }
}

/// Sends a finalized HTTP response over a Hyperlane `Stream` using HEAD-aware `ctx.build_response()`.
///
/// # Arguments
///
/// - `&mut Stream` - Active client stream.
/// - `&mut Context` - Active Hyperlane context.
/// - `usize` - HTTP status code.
/// - `&str` - Response `Content-Type` header.
/// - `Vec<u8>` - Response body bytes.
///
/// # Returns
///
/// - `Status` - `Status::Continue` or `Status::Reject` upon transport error.
#[cfg(feature = "update-server")]
pub(crate) async fn send_hyperlane_bytes(
    stream: &mut Stream,
    ctx: &mut Context,
    status_code: usize,
    content_type: &str,
    body: Vec<u8>,
) -> Status {
    apply_update_cors_headers(ctx);
    ctx.get_mut_response()
        .set_status_code(status_code)
        .set_header(CONTENT_TYPE, content_type)
        .set_body(body);
    let data: ResponseData = ctx.build_response();
    if stream.try_send(&data).await.is_err() {
        stream.set_closed(true);
        return Status::Reject;
    }
    Status::Continue
}
