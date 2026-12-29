use super::*;

/// Encodes raw proxy credentials (`"user:pass"`) into an HTTP `Basic <base64>` header value, or preserves pre-prefixed auth schemes.
///
/// # Arguments
///
/// - `&str` - Raw proxy credential string (e.g. `"dev:secret"`, `"Basic ..."`, or `"Bearer ..."`).
///
/// # Returns
///
/// - `String` - Normalized `Proxy-Authorization` header value.
#[must_use]
pub(crate) fn encode_proxy_basic_auth(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with("basic ") || lower.starts_with("bearer ") {
        return trimmed.to_string();
    }
    let bytes: &[u8] = trimmed.as_bytes();
    let mut out: String = String::with_capacity(6 + bytes.len().div_ceil(3) * 4);
    out.push_str("Basic ");
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let b0: u8 = bytes[idx];
        let b1: u8 = if idx + 1 < bytes.len() {
            bytes[idx + 1]
        } else {
            0
        };
        let b2: u8 = if idx + 2 < bytes.len() {
            bytes[idx + 2]
        } else {
            0
        };
        let triple: u32 = ((b0 as u32) << 16) | ((b1 as u32) << 8) | (b2 as u32);
        out.push(BASE64_STD_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(BASE64_STD_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if idx + 1 < bytes.len() {
            out.push(BASE64_STD_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if idx + 2 < bytes.len() {
            out.push(BASE64_STD_TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        idx += 3;
    }
    out
}

/// Resolves a `HotUpdateProxyConfig` using a caller-provided environment lookup closure (enabling deterministic tests).
///
/// # Arguments
///
/// - `CallbackFn` - Environment lookup function mapping variable name to optional value.
///
/// # Returns
///
/// - `HotUpdateProxyConfig` - Resolved hot-update server and proxy settings.
#[must_use]
pub(crate) fn resolve_proxy_env_from<CallbackFn>(get_var: CallbackFn) -> HotUpdateProxyConfig
where
    CallbackFn: Fn(&str) -> Option<String>,
{
    /// Body of the `lookup_non_empty` free function.
    ///
    /// # Arguments
    ///
    /// - `&CallbackFn` - Shared reference to a `F`.
    /// - `&str` - Shared reference to a `str`.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - `Some(...)` on success, `None` otherwise.
    fn lookup_non_empty<CallbackFn>(get_var: &CallbackFn, name: &str) -> Option<String>
    where
        CallbackFn: Fn(&str) -> Option<String>,
    {
        get_var(name)
            .map(|text_value: String| text_value.trim().to_string())
            .filter(|label_str: &String| !label_str.is_empty())
    }
    let server_url: String = lookup_non_empty(&get_var, ENV_EUV_UPDATE_URL)
        .unwrap_or_else(|| DEFAULT_HOT_UPDATE_SERVER_URL.to_string());
    let channel: String = lookup_non_empty(&get_var, ENV_EUV_UPDATE_CHANNEL)
        .unwrap_or_else(|| DEFAULT_HOT_UPDATE_CHANNEL.to_string());
    let cache_dir: Option<PathBuf> =
        lookup_non_empty(&get_var, ENV_EUV_UPDATE_CACHE_DIR).map(PathBuf::from);
    let proxy_url: Option<String> = lookup_non_empty(&get_var, ENV_EUV_PROXY_URL)
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTPS_PROXY))
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTP_PROXY))
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTPS_PROXY_LOWER))
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTP_PROXY_LOWER));
    let mut cfg: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
        server_url,
        proxy_url,
        None,
        channel,
        true,
        DEFAULT_POLL_FALLBACK_SECS,
    );
    let _: &mut HotUpdateProxyConfig = cfg.set_cache_dir(cache_dir);
    cfg
}

/// Resolves a `HotUpdateProxyConfig` from standard process environment variables (`EUV_UPDATE_URL`, `EUV_PROXY_URL`, `HTTPS_PROXY`, `HTTP_PROXY`).
///
/// # Returns
///
/// - `HotUpdateProxyConfig` - Resolved on-device hot-update configuration.
#[must_use]
pub(crate) fn resolve_proxy_env() -> HotUpdateProxyConfig {
    #[cfg(not(target_arch = "wasm32"))]
    {
        resolve_proxy_env_from(|name: &str| env::var(name).ok())
    }
    #[cfg(target_arch = "wasm32")]
    {
        resolve_proxy_env_from(|_: &str| None)
    }
}

/// Starts the dedicated background `UpdateWorker` thread with live Hyperlane SSE subscription and manifest reconciliation (Sec 11.2 / 11.8).
///
/// # Arguments
///
/// - `UpdateClientConfig` - Client connection, negotiation, verification key, and budget configuration.
/// - `Arc<dyn StateMigrator>` - Pure background state migrator.
/// - `Option<ReleaseManifest>` - Optional currently active built-in or cached manifest baseline.
///
/// # Returns
///
/// - `Result<UpdateWorkerHandle, DynamicReleaseError>` - Running handle with non-blocking candidate mailbox.
pub(crate) fn start_updates(
    config: UpdateClientConfig,
    migrator: Arc<dyn StateMigrator>,
    initial_manifest: Option<ReleaseManifest>,
) -> Result<UpdateWorkerHandle, DynamicReleaseError> {
    start_updates_with_attention(
        config,
        migrator,
        initial_manifest,
        Arc::new(AtomicBool::new(false)),
    )
}

/// Starts the dedicated background `UpdateWorker` thread bound to a shared lock-free `ui_attention_flag`.
///
/// # Arguments
///
/// - `UpdateClientConfig` - Client connection, negotiation, verification key, and budget configuration.
/// - `Arc<dyn StateMigrator>` - Pure background state migrator.
/// - `Option<ReleaseManifest>` - Optional currently active built-in or cached manifest baseline.
/// - `Arc<AtomicBool>` - Lock-free attention flag set ONLY when a new candidate arrives or error state transitions.
///
/// # Returns
///
/// - `Result<UpdateWorkerHandle, DynamicReleaseError>` - Running handle with non-blocking candidate mailbox.
pub(crate) fn start_updates_with_attention(
    config: UpdateClientConfig,
    migrator: Arc<dyn StateMigrator>,
    initial_manifest: Option<ReleaseManifest>,
    ui_attention_flag: Arc<AtomicBool>,
) -> Result<UpdateWorkerHandle, DynamicReleaseError> {
    #[cfg(not(target_arch = "wasm32"))]
    let restored_pair: Option<PersistedReleaseRestore> = if initial_manifest.is_none() {
        load_persisted_release_with_blobs(&config)
    } else {
        None
    };
    #[cfg(target_arch = "wasm32")]
    let restored_pair: Option<PersistedReleaseRestore> = None;
    let seed_manifest: Option<ReleaseManifest>;
    let seed_blobs: HashMap<String, Arc<Vec<u8>>>;
    let restored_candidate: Option<PreparedReleaseCandidate>;
    match restored_pair {
        Some(restored) => {
            seed_manifest = Some(restored.candidate.get_manifest().clone());
            seed_blobs = restored.blobs;
            restored_candidate = Some(restored.candidate);
        }
        None => {
            seed_manifest = initial_manifest;
            seed_blobs = HashMap::new();
            restored_candidate = None;
        }
    }
    let initial_seq: u64 = seed_manifest
        .as_ref()
        .map(ReleaseManifest::get_release_seq)
        .unwrap_or(0);
    let mailbox_baseline_seq: u64 = if restored_candidate.is_some() {
        0
    } else {
        initial_seq
    };
    let mailbox: CandidateMailbox =
        CandidateMailbox::new(config.get_mailbox_capacity(), mailbox_baseline_seq);
    if let Some(cand) = restored_candidate {
        mailbox.push_candidate(cand);
        ui_attention_flag.store(true, Ordering::Release);
        notify_frame_needed();
    }
    let shared: Arc<UpdateWorkerShared> = Arc::new(UpdateWorkerShared {
        config,
        mailbox,
        blob_cache: RwLock::new(seed_blobs),
        fetched_hashes_log: RwLock::new(Vec::new()),
        last_event_id: RwLock::new(if initial_seq > 0 {
            Some(initial_seq.to_string())
        } else {
            None
        }),
        last_prepared_manifest: RwLock::new(seed_manifest),
        last_error: RwLock::new(None),
        pending_snapshot: RwLock::new(None),
        migrator,
        running: AtomicBool::new(true),
        reconcile_requested: AtomicBool::new(true),
        sse_connect_count: AtomicU64::new(0),
        sse_live: AtomicBool::new(false),
        ui_attention_flag,
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        active_sse_child: Mutex::new(None),
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let worker_shared: Arc<UpdateWorkerShared> = Arc::clone(&shared);
        let worker_thread: JoinHandle<()> = Builder::new()
            .name(UPDATE_WORKER_THREAD_NAME.to_string())
            .spawn(move || {
                run_update_worker_loop(worker_shared);
            })
            .map_err(|err: io::Error| {
                DynamicReleaseError::StorageError(format!("{ERR_WORKER_SPAWN}: {err}"))
            })?;
        Ok(UpdateWorkerHandle {
            shared,
            worker_thread: Some(worker_thread),
        })
    }
    #[cfg(target_arch = "wasm32")]
    {
        Ok(UpdateWorkerHandle { shared })
    }
}

/// Formats the query parameter token for `DeliveryChannelMode`.
///
/// # Arguments
///
/// - `DeliveryChannelMode` - Client channel delivery mode.
///
/// # Returns
///
/// - `&'static str` - Query string token.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn delivery_mode_query_token(mode: DeliveryChannelMode) -> &'static str {
    match mode {
        DeliveryChannelMode::WasmComponent => QUERY_MODE_WASM,
        DeliveryChannelMode::DeclarativeData => QUERY_MODE_DATA,
    }
}

/// Canonicalizes an HTTP/HTTPS hot-update base URL into `(is_https, normalized_host, port, normalized_path)`.
///
/// # Arguments
///
/// - `&str` - Raw client or server hot-update URL string.
///
/// # Returns
///
/// - `Option<(bool, String, u16, String)>` - Canonical URL tuple when `raw` has a valid `http://` or `https://` scheme and host.
#[must_use]
pub(crate) fn canonicalize_hot_update_url(raw: &str) -> Option<(bool, String, u16, String)> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lowered_prefix: String = trimmed
        .chars()
        .take(8)
        .collect::<String>()
        .to_ascii_lowercase();
    let (is_https, rest): (bool, &str) = if lowered_prefix.starts_with(UPDATE_HTTPS_SCHEME) {
        (true, &trimmed[UPDATE_HTTPS_SCHEME.len()..])
    } else if lowered_prefix.starts_with(UPDATE_HTTP_SCHEME) {
        (false, &trimmed[UPDATE_HTTP_SCHEME.len()..])
    } else {
        return None;
    };
    let without_frag: &str = rest.split('#').next().unwrap_or("");
    let without_query: &str = without_frag.split('?').next().unwrap_or("");
    let (authority, raw_path): (&str, &str) = match without_query.split_once('/') {
        Some((auth, path)) => (auth, path),
        None => (without_query, ""),
    };
    let clean_auth: &str = authority.trim();
    if clean_auth.is_empty() {
        return None;
    }
    let default_port: u16 = if is_https {
        DEFAULT_UPDATE_HTTPS_PORT
    } else {
        DEFAULT_UPDATE_HTTP_PORT
    };
    let (host_raw, port): (&str, u16) = if let Some(bracketed) = clean_auth.strip_prefix('[') {
        let (ipv6_host, after): (&str, &str) = bracketed.split_once(']')?;
        let parsed_port: u16 = if let Some(port_str) = after.strip_prefix(':') {
            port_str.parse::<u16>().ok()?
        } else if after.is_empty() {
            default_port
        } else {
            return None;
        };
        (ipv6_host, parsed_port)
    } else if let Some((h, port_str)) = clean_auth.rsplit_once(':') {
        if let Ok(parsed_port) = port_str.parse::<u16>() {
            (h, parsed_port)
        } else {
            return None;
        }
    } else {
        (clean_auth, default_port)
    };
    let host_lower: String = host_raw.trim().to_ascii_lowercase();
    if host_lower.is_empty() {
        return None;
    }
    let norm_host: String = if host_lower == LOOPBACK_HOST_LOCALHOST
        || host_lower == LOOPBACK_HOST_IPV4
        || host_lower == LOOPBACK_HOST_IPV6
        || host_lower == LOOPBACK_HOST_ANY_IPV4
    {
        LOOPBACK_HOST_IPV4.to_string()
    } else {
        host_lower
    };
    let norm_path: String = raw_path.trim_matches('/').to_string();
    Some((is_https, norm_host, port, norm_path))
}

/// Returns `true` when `client_url` and `server_url` refer to the same canonical hot-update endpoint (normalizing scheme case, default ports, trailing slashes, and loopback host aliases).
///
/// # Arguments
///
/// - `&str` - Client configured hot-update base URL.
/// - `&str` - Running CLI update server base URL.
///
/// # Returns
///
/// - `bool` - `true` when both URLs resolve to the same hot-update server endpoint.
#[must_use]
pub(crate) fn hot_update_url_matches(client_url: &str, server_url: &str) -> bool {
    let Some(lhs) = canonicalize_hot_update_url(client_url) else {
        return false;
    };
    let Some(rhs) = canonicalize_hot_update_url(server_url) else {
        return false;
    };
    lhs == rhs
}

/// Returns `true` when `client_url` matches the emitting server identity advertised by `event` (or when `event` carries no server URL metadata).
///
/// # Arguments
///
/// - `&str` - Client configured hot-update base URL.
/// - `&ReleaseActivatedEvent` - Incoming SSE release activation notification.
///
/// # Returns
///
/// - `bool` - `true` when this client should reconcile and apply the pushed update.
#[must_use]
pub(crate) fn hot_update_url_matches_event(
    client_url: &str,
    event: &ReleaseActivatedEvent,
) -> bool {
    let primary: &str = event.get_server_url().trim();
    let advertised: &[String] = event.get_advertised_urls().as_slice();
    if primary.is_empty() && advertised.is_empty() {
        return true;
    }
    if !primary.is_empty() && hot_update_url_matches(client_url, primary) {
        return true;
    }
    advertised
        .iter()
        .any(|candidate: &String| hot_update_url_matches(client_url, candidate))
}

/// Parses a case-insensitive `http://` or `https://` base URL into `(is_https, authority, path_prefix)`.
///
/// # Arguments
///
/// - `&str` - Base URL string.
///
/// # Returns
///
/// - `Result<(bool, &str, &str), DynamicReleaseError>` - HTTPS flag, host-and-port authority, and normalized prefix path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parse_update_base_url(
    base_url: &str,
) -> Result<(bool, &str, &str), DynamicReleaseError> {
    if base_url.chars().any(char::is_control) {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    }
    let trimmed: &str = base_url.trim().trim_end_matches('/');
    if trimmed.chars().any(char::is_whitespace) {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    }
    let (is_https, rest): (bool, &str) = if trimmed
        .get(..UPDATE_HTTPS_SCHEME.len())
        .is_some_and(|prefix: &str| prefix.eq_ignore_ascii_case(UPDATE_HTTPS_SCHEME))
    {
        (true, &trimmed[UPDATE_HTTPS_SCHEME.len()..])
    } else if trimmed
        .get(..UPDATE_HTTP_SCHEME.len())
        .is_some_and(|prefix: &str| prefix.eq_ignore_ascii_case(UPDATE_HTTP_SCHEME))
    {
        (false, &trimmed[UPDATE_HTTP_SCHEME.len()..])
    } else {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    };
    let (authority, path): (&str, &str) = match rest.split_once('/') {
        Some((auth, prefix)) => (auth, prefix),
        None => (rest, ""),
    };
    if authority.is_empty() {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    }
    Ok((is_https, authority, path))
}

/// Resolves an update authority (`host`, `host:port`, or `[ipv6]:port`) into all matching `SocketAddr` entries, falling back to `default_port`.
///
/// # Arguments
///
/// - `&str` - Authority slice extracted from `parse_update_base_url`.
/// - `u16` - Default port applied when `authority` omits an explicit `:port`.
///
/// # Returns
///
/// - `Result<Vec<SocketAddr>, DynamicReleaseError>` - All resolved TCP socket addresses (IPv4 and IPv6) or network error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn resolve_http_socket_addrs(
    authority: &str,
    default_port: u16,
) -> Result<Vec<SocketAddr>, DynamicReleaseError> {
    let trimmed: &str = authority.trim();
    let has_port: bool = if trimmed.starts_with('[') {
        trimmed.contains("]:")
    } else {
        trimmed.matches(':').count() == 1
    };
    let host_port: Cow<'_, str> = if has_port {
        Cow::Borrowed(trimmed)
    } else if trimmed.contains(':') && !trimmed.starts_with('[') {
        Cow::Owned(format!("[{trimmed}]:{default_port}"))
    } else {
        Cow::Owned(format!("{trimmed}:{default_port}"))
    };
    let addrs: Vec<SocketAddr> = host_port
        .as_ref()
        .to_socket_addrs()
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?
        .collect();
    if addrs.is_empty() {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    }
    Ok(addrs)
}

/// Connects to the first reachable resolved TCP address for `authority`, ensuring dual-stack `localhost` (`::1` + `127.0.0.1`) succeeds against IPv4-only or IPv6-only servers.
///
/// # Arguments
///
/// - `&str` - Authority slice (`host` or `host:port`).
/// - `Duration` - Per-attempt TCP connection timeout.
///
/// # Returns
///
/// - `Result<TcpStream, DynamicReleaseError>` - Connected TCP stream or the last connection error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn connect_http_authority(
    authority: &str,
    timeout: Duration,
) -> Result<TcpStream, DynamicReleaseError> {
    let addrs: Vec<SocketAddr> = resolve_http_socket_addrs(authority, DEFAULT_UPDATE_HTTP_PORT)?;
    let mut last_err: Option<io::Error> = None;
    for addr in addrs.into_iter() {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(stream) => return Ok(stream),
            Err(err) => last_err = Some(err),
        }
    }
    let detail: String = last_err
        .map(|err: io::Error| err.to_string())
        .unwrap_or_else(|| ERR_INVALID_HTTP_BASE_URL.to_string());
    Err(DynamicReleaseError::NetworkError(detail))
}

/// Computes the on-disk content-addressed blob cache path for `sha256` under `cache_dir`.
///
/// # Arguments
///
/// - `&Path` - Root hot-update cache directory.
/// - `&str` - Lowercase 64-character SHA-256 hex digest.
///
/// # Returns
///
/// - `PathBuf` - Destination blob file path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn cache_blob_path(cache_dir: &Path, sha256: &str) -> PathBuf {
    cache_dir.join(HOT_UPDATE_CACHE_BLOBS_DIR).join(sha256)
}

/// Atomically persists a verified SHA-256 blob into `cache_dir/blobs/<sha256>`.
///
/// # Arguments
///
/// - `&Path` - Root hot-update cache directory.
/// - `&str` - Verified lowercase 64-character SHA-256 hex digest.
/// - `&[u8]` - Raw blob payload bytes.
#[cfg(not(target_arch = "wasm32"))]
fn persist_verified_blob(cache_dir: &Path, sha256: &str, bytes: &[u8]) {
    if !is_valid_sha256_hex(sha256) {
        return;
    }
    let blobs_dir: PathBuf = cache_dir.join(HOT_UPDATE_CACHE_BLOBS_DIR);
    if fs::create_dir_all(&blobs_dir).is_err() {
        return;
    }
    let target: PathBuf = cache_blob_path(cache_dir, sha256);
    if let Ok(meta) = fs::metadata(&target)
        && meta.len() == bytes.len() as u64
        && let Ok(existing) = fs::read(&target)
        && constant_time_eq(sha256_hex(&existing).as_bytes(), sha256.as_bytes())
    {
        return;
    }
    let tmp: PathBuf = blobs_dir.join(format!("{sha256}{HOT_UPDATE_CACHE_TMP_SUFFIX}"));
    let wrote_synced: bool = match File::create(&tmp) {
        Ok(mut file) => file.write_all(bytes).is_ok() && file.sync_all().is_ok(),
        Err(_) => false,
    };
    if wrote_synced {
        if fs::rename(&tmp, &target).is_err() {
            let _: io::Result<()> = fs::remove_file(&tmp);
        }
    } else {
        let _: io::Result<()> = fs::remove_file(&tmp);
    }
}

/// Loads and re-verifies a content-addressed blob from `cache_dir/blobs/<sha256>`.
///
/// # Arguments
///
/// - `&Path` - Root hot-update cache directory.
/// - `&str` - Expected lowercase 64-character SHA-256 hex digest.
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Verified bytes when present and digest-matching, `None` otherwise.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn load_verified_blob(cache_dir: &Path, sha256: &str) -> Option<Vec<u8>> {
    if !is_valid_sha256_hex(sha256) {
        return None;
    }
    let bytes: Vec<u8> = fs::read(cache_blob_path(cache_dir, sha256)).ok()?;
    let actual_sha: String = sha256_hex(&bytes);
    if constant_time_eq(actual_sha.as_bytes(), sha256.as_bytes()) {
        Some(bytes)
    } else {
        None
    }
}

/// Atomically persists the active `ReleaseManifest` to `active_manifest.json`, preserving any prior manifest in `previous_manifest.json`.
///
/// # Arguments
///
/// - `&Path` - Root hot-update cache directory.
/// - `&ReleaseManifest` - Verified applied release manifest.
///
/// # Returns
///
/// - `Result<(), DynamicReleaseError>` - Persistence outcome.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn persist_active_manifest(
    cache_dir: &Path,
    manifest: &ReleaseManifest,
) -> Result<(), DynamicReleaseError> {
    fs::create_dir_all(cache_dir)
        .map_err(|err: io::Error| DynamicReleaseError::StorageError(err.to_string()))?;
    let serialized: String = to_string_pretty(manifest).map_err(|err: serde_json::Error| {
        DynamicReleaseError::StorageError(format!("{ERR_MANIFEST_SERIALIZE}: {err}"))
    })?;
    let active_path: PathBuf = cache_dir.join(HOT_UPDATE_CACHE_ACTIVE_MANIFEST);
    let prev_path: PathBuf = cache_dir.join(HOT_UPDATE_CACHE_PREV_MANIFEST);
    if let Ok(existing) = fs::read_to_string(&active_path)
        && existing != serialized
    {
        let prev_tmp: PathBuf = cache_dir.join(format!(
            "{HOT_UPDATE_CACHE_PREV_MANIFEST}{HOT_UPDATE_CACHE_TMP_SUFFIX}"
        ));
        if fs::write(&prev_tmp, existing.as_bytes()).is_ok() {
            let _: io::Result<()> = fs::rename(&prev_tmp, &prev_path);
        }
    }
    let active_tmp: PathBuf = cache_dir.join(format!(
        "{HOT_UPDATE_CACHE_ACTIVE_MANIFEST}{HOT_UPDATE_CACHE_TMP_SUFFIX}"
    ));
    fs::write(&active_tmp, serialized.as_bytes())
        .map_err(|err: io::Error| DynamicReleaseError::StorageError(err.to_string()))?;
    fs::rename(&active_tmp, &active_path)
        .map_err(|err: io::Error| DynamicReleaseError::StorageError(err.to_string()))
}

/// Attempts to load, verify, and warm a single persisted manifest file and all of its cached SHA-256 blobs.
///
/// # Arguments
///
/// - `&Path` - Root hot-update cache directory.
/// - `&Path` - Path to `active_manifest.json` or `previous_manifest.json`.
/// - `&UpdateClientConfig` - Client verification key, ABI, delivery mode, and sandbox ceilings.
///
/// # Returns
///
/// - `Option<PersistedReleaseRestore>` - Warmed candidate and loaded blobs when valid.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn load_manifest_candidate_from_file(
    cache_dir: &Path,
    manifest_path: &Path,
    config: &UpdateClientConfig,
) -> Option<PersistedReleaseRestore> {
    let raw: String = fs::read_to_string(manifest_path).ok()?;
    let manifest: ReleaseManifest = from_str::<ReleaseManifest>(&raw).ok()?;
    if manifest.get_project() != config.get_project()
        || manifest.get_channel() != config.get_channel()
    {
        return None;
    }
    manifest.verify_signature(config.get_verify_key()).ok()?;
    manifest
        .validate_for_host(
            config.get_host_abi(),
            config.get_capabilities(),
            config.get_delivery_mode(),
            config.get_max_artifact_bytes(),
        )
        .ok()?;
    let mut blobs: HashMap<String, Arc<Vec<u8>>> = HashMap::new();
    let mut reused_hashes: Vec<String> = Vec::new();
    for sha in manifest.all_blob_hashes().into_iter() {
        let bytes: Vec<u8> = load_verified_blob(cache_dir, &sha)?;
        let _: Option<Arc<Vec<u8>>> = blobs.insert(sha.clone(), Arc::new(bytes));
        reused_hashes.push(sha);
    }
    let mut warmed_artifacts: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    for (art_key, artifact) in manifest.get_artifacts().iter() {
        let blob: &Arc<Vec<u8>> = blobs.get(artifact.get_sha256())?;
        let warmed: WarmedArtifact = warm_verified_artifact(
            artifact,
            blob.as_slice(),
            config.get_host_abi(),
            &config.get_sandbox_config(),
        )
        .ok()?;
        let _: Option<WarmedArtifact> = warmed_artifacts.insert(art_key.clone(), warmed);
    }
    let manifest_sha256: String = manifest.manifest_sha256().ok()?;
    let affected_routes: Vec<String> = manifest.affected_routes_since(None);
    let candidate: PreparedReleaseCandidate = PreparedReleaseCandidate {
        manifest,
        manifest_sha256,
        warmed_artifacts,
        affected_routes,
        newly_fetched_hashes: Vec::new(),
        reused_cached_hashes: reused_hashes,
        migrated_ui_states: BTreeMap::new(),
        snapshot_business_revision: 0,
        snapshot_entity_revisions: BTreeMap::new(),
        prepared_on_thread: UPDATE_CACHE_RESTORE_SOURCE.to_string(),
    };
    Some(PersistedReleaseRestore { candidate, blobs })
}

/// Restores the active verified hot-update release from `config.cache_dir`, falling back to `previous_manifest.json` on corruption.
///
/// # Arguments
///
/// - `&UpdateClientConfig` - Client configuration carrying `cache_dir`, `verify_key`, and host constraints.
///
/// # Returns
///
/// - `Option<PersistedReleaseRestore>` - Verified restored candidate and cached blobs, if present.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_persisted_release_with_blobs(
    config: &UpdateClientConfig,
) -> Option<PersistedReleaseRestore> {
    let cache_dir: &Path = config.cache_dir_path()?;
    let active_path: PathBuf = cache_dir.join(HOT_UPDATE_CACHE_ACTIVE_MANIFEST);
    if let Some(restored) = load_manifest_candidate_from_file(cache_dir, &active_path, config) {
        return Some(restored);
    }
    let prev_path: PathBuf = cache_dir.join(HOT_UPDATE_CACHE_PREV_MANIFEST);
    load_manifest_candidate_from_file(cache_dir, &prev_path, config)
}

/// Decodes an HTTP/1.1 `Transfer-Encoding: chunked` body into contiguous bytes.
///
/// # Arguments
///
/// - `&[u8]` - Raw chunked response body bytes.
///
/// # Returns
///
/// - `Result<Vec<u8>, DynamicReleaseError>` - Decoded payload bytes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn decode_chunked_body(raw: &[u8]) -> Result<Vec<u8>, DynamicReleaseError> {
    let mut out: Vec<u8> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < raw.len() {
        let Some(rel_end) = raw[cursor..]
            .windows(2)
            .position(|width_val: &[u8]| width_val == b"\r\n")
        else {
            return Err(DynamicReleaseError::NetworkError(
                ERR_MALFORMED_HTTP_RESP.to_string(),
            ));
        };
        let size_line: &str = from_utf8(&raw[cursor..cursor + rel_end])
            .map_err(|_| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
        let hex_part: &str = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len: usize = usize::from_str_radix(hex_part, 16)
            .map_err(|_| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
        cursor += rel_end + 2;
        if chunk_len == 0 {
            break;
        }
        let end: usize = cursor.saturating_add(chunk_len);
        if end + 2 > raw.len() {
            return Err(DynamicReleaseError::NetworkError(
                ERR_MALFORMED_HTTP_RESP.to_string(),
            ));
        }
        out.extend_from_slice(&raw[cursor..end]);
        cursor = end + 2;
    }
    Ok(out)
}

/// Returns `true` when `raw` contains no CR, LF, or NUL bytes that could inject HTTP headers or corrupt CLI arguments.
///
/// # Arguments
///
/// - `&str` - Candidate header name, header value, cursor, or credential slice.
///
/// # Returns
///
/// - `bool` - `true` when free of `\r`, `\n`, and `\0`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn is_safe_ota_header_value(raw: &str) -> bool {
    !raw.bytes().any(|b: u8| b == b'\r' || b == b'\n' || b == 0)
}

/// Builds validated `curl` CLI arguments for a single synchronous HTTPS OTA `GET` request.
///
/// # Arguments
///
/// - `&str` - Target validated `http://` or `https://` URL.
/// - `&[(&str, &str)]` - Additional HTTP headers such as `Range`.
/// - `u64` - Connect and total transfer timeout in milliseconds.
/// - `Option<&str>` - Optional explicit forward proxy URL (`http://` or `https://`).
/// - `Option<&str>` - Optional `Proxy-Authorization` credential string.
///
/// # Returns
///
/// - `Result<Vec<String>, DynamicReleaseError>` - Ordered argument list for `curl` or validation error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_ota_curl_get_args(
    url: &str,
    extra_headers: &[(&str, &str)],
    timeout_ms: u64,
    proxy_url: Option<&str>,
    proxy_auth: Option<&str>,
) -> Result<Vec<String>, DynamicReleaseError> {
    let _: (bool, &str, &str) = parse_update_base_url(url)?;
    let timeout_secs: String = timeout_ms.max(1_000).div_ceil(1_000).to_string();
    let mut args: Vec<String> = vec![
        OTA_CURL_FLAG_SILENT_SHOW_ERR.to_string(),
        OTA_CURL_FLAG_LOCATION.to_string(),
        OTA_CURL_FLAG_CONNECT_TIMEOUT.to_string(),
        timeout_secs.clone(),
        OTA_CURL_FLAG_MAX_TIME.to_string(),
        timeout_secs,
        OTA_CURL_FLAG_WRITE_OUT.to_string(),
        OTA_CURL_STATUS_WRITE_OUT.to_string(),
    ];
    if let Some(raw_proxy) = proxy_url
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        let _: (bool, &str, &str) = parse_update_base_url(raw_proxy)?;
        args.push(OTA_CURL_FLAG_PROXY.to_string());
        args.push(raw_proxy.to_string());
    }
    if let Some(raw_auth) = proxy_auth
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        if !is_safe_ota_header_value(raw_auth) {
            return Err(DynamicReleaseError::NetworkError(
                ERR_INVALID_HTTP_HEADER.to_string(),
            ));
        }
        let encoded: String = encode_proxy_basic_auth(raw_auth);
        if !encoded.is_empty() {
            args.push(OTA_CURL_FLAG_PROXY_HEADER.to_string());
            args.push(format!("{HDR_PROXY_AUTHORIZATION}: {encoded}"));
        }
    }
    for (name, val) in extra_headers.iter() {
        if name.trim().is_empty()
            || !is_safe_ota_header_value(name)
            || !is_safe_ota_header_value(val)
        {
            return Err(DynamicReleaseError::NetworkError(
                ERR_INVALID_HTTP_HEADER.to_string(),
            ));
        }
        args.push(OTA_CURL_FLAG_HEADER.to_string());
        args.push(format!("{name}: {val}"));
    }
    args.push(url.trim().to_string());
    Ok(args)
}

/// Parses raw `curl` stdout carrying the trailing `\n__EUV_HTTP_STATUS__:%{http_code}` marker into `(status_code, body_bytes)`.
///
/// # Arguments
///
/// - `&[u8]` - Raw stdout byte slice emitted by `curl`.
///
/// # Returns
///
/// - `Result<(u16, Vec<u8>), DynamicReleaseError>` - Valid HTTP status code (`100..=599`) and raw response body bytes.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) fn parse_curl_status_response(
    stdout: &[u8],
) -> Result<(u16, Vec<u8>), DynamicReleaseError> {
    let Some(pos) = stdout
        .windows(OTA_CURL_STATUS_MARKER_BYTES.len())
        .rposition(|window: &[u8]| window == OTA_CURL_STATUS_MARKER_BYTES)
    else {
        return Err(DynamicReleaseError::NetworkError(
            ERR_MALFORMED_HTTP_RESP.to_string(),
        ));
    };
    let status_slice: &[u8] = &stdout[pos + OTA_CURL_STATUS_MARKER_BYTES.len()..];
    let status_text: &str = from_utf8(status_slice)
        .map_err(|_| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?
        .trim();
    let status: u16 = status_text
        .parse::<u16>()
        .ok()
        .filter(|code: &u16| (100..=599).contains(code))
        .ok_or_else(|| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
    Ok((status, stdout[..pos].to_vec()))
}

/// Executes a single synchronous HTTPS `GET` request via desktop `curl` or a registered mobile `EXTERNAL_RELEASE_HTTP_HANDLER`.
///
/// # Arguments
///
/// - `&str` - Target `host[:port]` authority.
/// - `&str` - Request path and query string.
/// - `&[(&str, &str)]` - Additional HTTP headers to include.
/// - `u64` - Connect and total transfer timeout in milliseconds.
/// - `Option<&str>` - Optional explicit forward proxy URL.
/// - `Option<&str>` - Optional `Proxy-Authorization` credential string.
///
/// # Returns
///
/// - `Result<(u16, Vec<u8>), DynamicReleaseError>` - HTTP status code and decoded response body.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn https_get_once_with_proxy(
    authority: &str,
    path_and_query: &str,
    extra_headers: &[(&str, &str)],
    timeout_ms: u64,
    proxy_url: Option<&str>,
    proxy_auth: Option<&str>,
) -> Result<(u16, Vec<u8>), DynamicReleaseError> {
    let url: String = format!("{UPDATE_HTTPS_SCHEME}{authority}{path_and_query}");
    let args: Vec<String> =
        build_ota_curl_get_args(&url, extra_headers, timeout_ms, proxy_url, proxy_auth)?;
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    {
        let output: Output = Command::new(OTA_CMD_CURL)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|err: io::Error| {
                if err.kind() == ErrorKind::NotFound {
                    DynamicReleaseError::NetworkError(format!(
                        "{ERR_HTTPS_TRANSPORT_UNAVAILABLE}: {err}"
                    ))
                } else {
                    DynamicReleaseError::NetworkError(err.to_string())
                }
            })?;
        if !output.status.success() {
            let stderr_msg: String = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let detail: String = if stderr_msg.is_empty() {
                format!("{ERR_HTTP_NON_OK}: curl exited {:?}", output.status.code())
            } else {
                stderr_msg
            };
            return Err(DynamicReleaseError::NetworkError(detail));
        }
        parse_curl_status_response(&output.stdout)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: Vec<String> = args;
        let custom_opt: Option<ReleaseHttpHandler> =
            safe_rwlock_read(&EXTERNAL_RELEASE_HTTP_HANDLER)
                .and_then(|guard: RwLockReadGuard<'_, Option<ReleaseHttpHandler>>| guard.clone());
        if let Some(handler) = custom_opt {
            let cancel: AtomicBool = AtomicBool::new(false);
            return match handler(&url, None, &|_: u64, _: u64| {}, &cancel) {
                Ok(body) => Ok((200, body)),
                Err(err_msg) => {
                    if let Some(status_code) = parse_mobile_handler_http_status(&err_msg) {
                        Ok((status_code, err_msg.into_bytes()))
                    } else {
                        Err(DynamicReleaseError::NetworkError(err_msg))
                    }
                }
            };
        }
        Err(DynamicReleaseError::NetworkError(
            ERR_HTTPS_TRANSPORT_UNAVAILABLE.to_string(),
        ))
    }
}

/// Extracts an HTTP status code (such as `304`, `404`, `409`, or `416`) from a mobile native HTTP handler error string.
///
/// # Arguments
///
/// - `&str` - Error diagnostic string returned by a mobile `ReleaseHttpHandler`.
///
/// # Returns
///
/// - `Option<u16>` - Parsed 3-digit HTTP status code in `100..=599`, or `None` when absent.
#[cfg(any(
    test,
    not(any(
        target_arch = "wasm32",
        target_os = "macos",
        target_os = "linux",
        target_os = "windows"
    ))
))]
#[must_use]
pub(crate) fn parse_mobile_handler_http_status(err_msg: &str) -> Option<u16> {
    let pos: usize = err_msg.find(OTA_HTTP_ERR_PREFIX)?;
    let rest: &str = err_msg[pos + OTA_HTTP_ERR_PREFIX.len()..].trim_start();
    let digits: &str = rest
        .split(|ch: char| !ch.is_ascii_digit())
        .next()
        .unwrap_or("");
    if digits.len() != 3 {
        return None;
    }
    let code: u16 = digits.parse::<u16>().ok()?;
    (100..=599).contains(&code).then_some(code)
}

/// Executes a single synchronous HTTP/1.1 or HTTPS GET request against `authority` (directly or via proxy) and returns `(status_code, body)`.
///
/// # Arguments
///
/// - `bool` - Whether the target update server uses HTTPS (`true`) or plaintext HTTP (`false`).
/// - `&str` - Target `host:port` authority.
/// - `&str` - Request path and query string.
/// - `&[(&str, &str)]` - Additional HTTP headers to include.
/// - `u64` - Connect/read timeout in milliseconds.
/// - `Option<&str>` - Optional explicit forward proxy URL (`http://proxy:port` or `https://proxy:port`).
/// - `Option<&str>` - Optional `Proxy-Authorization` credential string.
///
/// # Returns
///
/// - `Result<(u16, Vec<u8>), DynamicReleaseError>` - HTTP status code and decoded response body.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn http_get_once_with_proxy(
    is_https: bool,
    authority: &str,
    path_and_query: &str,
    extra_headers: &[(&str, &str)],
    timeout_ms: u64,
    proxy_url: Option<&str>,
    proxy_auth: Option<&str>,
) -> Result<(u16, Vec<u8>), DynamicReleaseError> {
    if is_https {
        return https_get_once_with_proxy(
            authority,
            path_and_query,
            extra_headers,
            timeout_ms,
            proxy_url,
            proxy_auth,
        );
    }
    let (dial_authority, request_target): (&str, String) = if let Some(raw_proxy) = proxy_url
        .map(str::trim)
        .filter(|point_val: &&str| !point_val.is_empty())
    {
        let (_, proxy_auth_host, _): (bool, &str, &str) = parse_update_base_url(raw_proxy)?;
        (
            proxy_auth_host,
            format!("{UPDATE_HTTP_SCHEME}{authority}{path_and_query}"),
        )
    } else {
        (authority, path_and_query.to_string())
    };
    let timeout: Duration = Duration::from_millis(timeout_ms.max(100));
    let mut stream: TcpStream = connect_http_authority(dial_authority, timeout)?;
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(timeout));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
    let mut req: String =
        format!("GET {request_target} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n");
    if let Some(auth) = proxy_auth
        .map(str::trim)
        .filter(|alpha_val: &&str| !alpha_val.is_empty())
    {
        let encoded: String = encode_proxy_basic_auth(auth);
        if !encoded.is_empty() {
            req.push_str(HDR_PROXY_AUTHORIZATION);
            req.push_str(": ");
            req.push_str(&encoded);
            req.push_str("\r\n");
        }
    }
    for (entry_index, item_val) in extra_headers.iter() {
        req.push_str(entry_index);
        req.push_str(": ");
        req.push_str(item_val);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
    let _: Result<(), io::Error> = stream.flush();
    let mut raw: Vec<u8> = Vec::with_capacity(4096);
    let _: usize = stream
        .read_to_end(&mut raw)
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
    let Some(head_end) = raw
        .windows(HTTP_HEADER_END_MARKER.len())
        .position(|width_val: &[u8]| width_val == HTTP_HEADER_END_MARKER)
    else {
        return Err(DynamicReleaseError::NetworkError(
            ERR_MALFORMED_HTTP_RESP.to_string(),
        ));
    };
    let head_str: &str = from_utf8(&raw[..head_end])
        .map_err(|_| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
    let mut lines: Lines<'_> = head_str.lines();
    let status_line: &str = lines.next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|text_value: &str| text_value.parse::<u16>().ok())
        .ok_or_else(|| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
    let mut is_chunked: bool = false;
    let mut content_length: Option<usize> = None;
    for line in lines {
        if let Some((axis_index, tex_v)) = line.split_once(':') {
            let key_lower: String = axis_index.trim().to_ascii_lowercase();
            let val_trimmed: &str = tex_v.trim();
            if key_lower == HDR_TRANSFER_ENCODING_KEY
                && val_trimmed
                    .to_ascii_lowercase()
                    .contains(HDR_TRANSFER_ENCODING_CHUNKED)
            {
                is_chunked = true;
            } else if key_lower == HDR_CONTENT_LENGTH_KEY {
                content_length = val_trimmed.parse::<usize>().ok();
            }
        }
    }
    let body_slice: &[u8] = &raw[head_end + HTTP_HEADER_END_MARKER.len()..];
    let body: Vec<u8> = if is_chunked {
        decode_chunked_body(body_slice)?
    } else if let Some(cl) = content_length {
        body_slice[..cl.min(body_slice.len())].to_vec()
    } else {
        body_slice.to_vec()
    };
    Ok((status, body))
}

/// Parses a JSON-encoded `ReleaseManifest` payload (used by both native transports and `wasm32` browser `fetch` clients).
///
/// # Arguments
///
/// - `&str` - Raw manifest JSON string.
///
/// # Returns
///
/// - `Result<ReleaseManifest, DynamicReleaseError>` - Parsed `ReleaseManifest` or typed storage error.
pub(crate) fn parse_release_manifest_json(
    json: &str,
) -> Result<ReleaseManifest, DynamicReleaseError> {
    from_str::<ReleaseManifest>(json).map_err(|err: serde_json::Error| {
        DynamicReleaseError::StorageError(format!("{ERR_MANIFEST_SERIALIZE}: {err}"))
    })
}

/// Verifies a signed JSON manifest and pre-fetched SHA-256 blobs, warming both declarative and WASM artifacts for immediate atomic apply.
///
/// # Arguments
///
/// - `&UpdateClientConfig` - Client verification key, ABI, capabilities, delivery mode, and sandbox limits.
/// - `&str` - Signed `ReleaseManifest` JSON payload.
/// - `&BTreeMap<String, Vec<u8>>` - Raw downloaded blob bytes keyed by lowercase 64-character SHA-256 digest.
///
/// # Returns
///
/// - `Result<PreparedReleaseCandidate, DynamicReleaseError>` - Verified, warmed candidate ready for `DynamicUpdateHub::apply_prepared_release`.
pub(crate) fn prepare_verified_release_from_blobs(
    config: &UpdateClientConfig,
    manifest_json: &str,
    blobs: &BTreeMap<String, Vec<u8>>,
) -> Result<PreparedReleaseCandidate, DynamicReleaseError> {
    let manifest: ReleaseManifest = UpdateClientConfig::parse_release_manifest_json(manifest_json)?;
    manifest.verify_signature(config.get_verify_key())?;
    manifest.validate_for_host(
        config.get_host_abi(),
        config.get_capabilities(),
        config.get_delivery_mode(),
        config.get_max_artifact_bytes(),
    )?;
    let mut warmed_artifacts: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    let mut newly_fetched_hashes: Vec<String> = Vec::new();
    for sha in manifest.all_blob_hashes().into_iter() {
        let Some(bytes) = blobs.get(&sha) else {
            return Err(DynamicReleaseError::BlobMissing(sha));
        };
        let actual_sha: String = sha256_hex(bytes);
        if !constant_time_eq(actual_sha.as_bytes(), sha.as_bytes()) {
            return Err(DynamicReleaseError::HashMismatch {
                expected: sha,
                actual: actual_sha,
            });
        }
        newly_fetched_hashes.push(sha);
    }
    for (art_key, artifact) in manifest.get_artifacts().iter() {
        let Some(bytes) = blobs.get(artifact.get_sha256()) else {
            return Err(DynamicReleaseError::BlobMissing(
                artifact.get_sha256().clone(),
            ));
        };
        let warmed: WarmedArtifact = warm_verified_artifact(
            artifact,
            bytes.as_slice(),
            config.get_host_abi(),
            &config.get_sandbox_config(),
        )?;
        let _: Option<WarmedArtifact> = warmed_artifacts.insert(art_key.clone(), warmed);
    }
    let manifest_sha256: String = manifest.manifest_sha256()?;
    let affected_routes: Vec<String> = manifest.affected_routes_since(None);
    Ok(PreparedReleaseCandidate {
        manifest,
        manifest_sha256,
        warmed_artifacts,
        affected_routes,
        newly_fetched_hashes,
        reused_cached_hashes: Vec::new(),
        migrated_ui_states: BTreeMap::new(),
        snapshot_business_revision: 0,
        snapshot_entity_revisions: BTreeMap::new(),
        prepared_on_thread: UPDATE_WORKER_THREAD_NAME.to_string(),
    })
}

/// Validates, warms up, and compiles a verified blob into a `WarmedArtifact` off the UI thread.
///
/// # Arguments
///
/// - `&BlobArtifact` - Artifact metadata from the verified signed manifest.
/// - `&[u8]` - Raw blob bytes verified against `artifact.sha256`.
/// - `u32` - Running host ABI version.
/// - `&WasmSandboxConfig` - Wasm sandbox ceilings.
///
/// # Returns
///
/// - `Result<WarmedArtifact, DynamicReleaseError>` - Warmed executable or declarative artifact.
pub(crate) fn warm_verified_artifact(
    artifact: &BlobArtifact,
    bytes: &[u8],
    host_abi: u32,
    sandbox_config: &WasmSandboxConfig,
) -> Result<WarmedArtifact, DynamicReleaseError> {
    let actual_sha: String = sha256_hex(bytes);
    if !constant_time_eq(actual_sha.as_bytes(), artifact.get_sha256().as_bytes()) {
        return Err(DynamicReleaseError::HashMismatch {
            expected: artifact.get_sha256().clone(),
            actual: actual_sha,
        });
    }
    match artifact.get_kind() {
        ArtifactKind::WasmComponent => {
            let inflated_opt: Option<Vec<u8>> = if bytes.starts_with(OTA_GZIP_MAGIC) {
                let raw: Vec<u8> = inflate_gzip(bytes).map_err(|err: String| {
                    DynamicReleaseError::BrokenDependencyClosure(format!(
                        "{ERR_GZIP_INFLATE}: {err}"
                    ))
                })?;
                Some(raw)
            } else {
                None
            };
            let wasm_slice: &[u8] = inflated_opt.as_deref().unwrap_or(bytes);
            if wasm_exports_symbol(wasm_slice, GUEST_EXPORT_ABI_VERSION) {
                let owned: Vec<u8> = inflated_opt.unwrap_or_else(|| bytes.to_vec());
                return Ok(WarmedArtifact::GuestApp(Arc::new(owned)));
            }
            let parsed: WasmParsedModule = parse_wasm_binary(wasm_slice, sandbox_config).map_err(
                |err: WasmDynamicError| {
                    DynamicReleaseError::BrokenDependencyClosure(format!(
                        "{ERR_WASM_ARTIFACT_ABI}: {err}"
                    ))
                },
            )?;
            let abi_out: WasmExecutionOutput =
                execute_wasm_export(&parsed, WASM_EXPORT_ABI, &[], sandbox_config).map_err(
                    |err: WasmDynamicError| {
                        DynamicReleaseError::BrokenDependencyClosure(format!(
                            "{ERR_WASM_ARTIFACT_ABI}: {err}"
                        ))
                    },
                )?;
            let mod_abi: u32 = abi_out.get_return_value().max(0) as u32;
            if mod_abi != host_abi {
                return Err(DynamicReleaseError::AbiIncompatible {
                    host_abi,
                    min_abi: mod_abi,
                    max_abi: mod_abi,
                });
            }
            let entry: &str = if artifact.get_entrypoint().is_empty() {
                WASM_EXPORT_RENDER
            } else {
                artifact.get_entrypoint().as_str()
            };
            if !parsed.get_exports().contains_key(entry) {
                return Err(DynamicReleaseError::BrokenDependencyClosure(format!(
                    "{ERR_WASM_ARTIFACT_ABI}: missing export `{entry}`"
                )));
            }
            Ok(WarmedArtifact::Wasm(Arc::new(parsed)))
        }
        ArtifactKind::DeclarativeSpec => {
            let text: &str = from_utf8(bytes)
                .map_err(|_| DynamicReleaseError::StorageError(ERR_DECLARATIVE_JSON.to_string()))?;
            let spec: DynamicNodeSpec = match from_str::<DynamicNodeSpec>(text) {
                Ok(parsed) => parsed,
                Err(err) => {
                    return Err(DynamicReleaseError::StorageError(format!(
                        "{ERR_DECLARATIVE_JSON}: {err}"
                    )));
                }
            };
            Ok(WarmedArtifact::Declarative(spec))
        }
        ArtifactKind::AssetBundle => Ok(WarmedArtifact::Asset(Arc::new(bytes.to_vec()))),
    }
}

/// Prepares a signed manifest off the UI thread: verifies signature/ABI/closure, fetches missing SHA-256 blobs incrementally, warms modules, and runs pure state migration.
///
/// # Arguments
///
/// - `&UpdateWorkerShared` - Shared worker configuration, verified cache, and migrator.
/// - `&dyn ReleaseTransport` - Release manifest and blob transport.
/// - `ReleaseManifest` - Signed target release manifest.
/// - `Option<NestedStateSnapshot>` - Optional captured route UI state snapshot at revision `R`.
///
/// # Returns
///
/// - `Result<PreparedReleaseCandidate, DynamicReleaseError>` - Ready candidate or typed error.
pub(crate) fn prepare_release_with_shared(
    shared: &UpdateWorkerShared,
    transport: &dyn ReleaseTransport,
    manifest: ReleaseManifest,
    snapshot: Option<NestedStateSnapshot>,
) -> Result<PreparedReleaseCandidate, DynamicReleaseError> {
    let config_spec: &UpdateClientConfig = &shared.config;
    manifest.verify_signature(config_spec.get_verify_key())?;
    let validate_res: Result<(), DynamicReleaseError> = manifest.validate_for_host(
        config_spec.get_host_abi(),
        config_spec.get_capabilities(),
        config_spec.get_delivery_mode(),
        config_spec.get_max_artifact_bytes(),
    );
    if let Err(err) = validate_res {
        let compat_v1_on_v2: bool = matches!(
            err,
            DynamicReleaseError::AbiIncompatible {
                host_abi,
                min_abi,
                max_abi,
            } if host_abi >= GUEST_APP_ABI_VERSION
                && min_abi <= DYNAMIC_HOST_ABI_V1
                && max_abi >= DYNAMIC_HOST_ABI_V1
        );
        if !compat_v1_on_v2 {
            return Err(err);
        }
        manifest.validate_for_host(
            DYNAMIC_HOST_ABI_V1,
            config_spec.get_capabilities(),
            config_spec.get_delivery_mode(),
            config_spec.get_max_artifact_bytes(),
        )?;
    }
    let prev_manifest: Option<ReleaseManifest> = {
        let Some(guard) = safe_rwlock_read(&shared.last_prepared_manifest) else {
            return Err(DynamicReleaseError::StorageError(
                ERR_STATE_STORE_UNAVAILABLE.to_string(),
            ));
        };
        let guard: RwLockReadGuard<'_, Option<ReleaseManifest>> = guard;
        guard.clone()
    };
    if let Some(prev) = prev_manifest.as_ref()
        && manifest.get_release_seq() <= prev.get_release_seq()
    {
        return Err(DynamicReleaseError::NonMonotonicRelease {
            current: prev.get_release_seq(),
            incoming: manifest.get_release_seq(),
        });
    }
    let cached_keys: HashSet<String> = safe_rwlock_read(&shared.blob_cache)
        .map(
            |guard: RwLockReadGuard<'_, HashMap<String, Arc<Vec<u8>>>>| {
                guard.keys().cloned().collect()
            },
        )
        .unwrap_or_default();
    let missing_hashes: Vec<String> = manifest.missing_blob_hashes(&cached_keys);
    let mut newly_fetched_hashes: Vec<String> = Vec::with_capacity(missing_hashes.len());
    for sha in missing_hashes.iter() {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(cache_dir) = config_spec.cache_dir_path()
            && let Some(disk_bytes) = load_verified_blob(cache_dir, sha)
        {
            let Some(mut cache) = safe_rwlock_write(&shared.blob_cache) else {
                return Err(DynamicReleaseError::StorageError(
                    ERR_STATE_STORE_UNAVAILABLE.to_string(),
                ));
            };
            let _: Option<Arc<Vec<u8>>> = cache.insert(sha.clone(), Arc::new(disk_bytes));
            continue;
        }
        let downloaded: Vec<u8> = transport.fetch_blob(sha, 0)?;
        let actual_sha: String = sha256_hex(&downloaded);
        if !constant_time_eq(actual_sha.as_bytes(), sha.as_bytes()) {
            return Err(DynamicReleaseError::HashMismatch {
                expected: sha.clone(),
                actual: actual_sha,
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(cache_dir) = config_spec.cache_dir_path() {
            persist_verified_blob(cache_dir, sha, &downloaded);
        }
        let Some(mut log) = safe_rwlock_write(&shared.fetched_hashes_log) else {
            return Err(DynamicReleaseError::StorageError(
                ERR_STATE_STORE_UNAVAILABLE.to_string(),
            ));
        };
        let Some(mut cache) = safe_rwlock_write(&shared.blob_cache) else {
            return Err(DynamicReleaseError::StorageError(
                ERR_STATE_STORE_UNAVAILABLE.to_string(),
            ));
        };
        let _: Option<Arc<Vec<u8>>> = cache.insert(sha.clone(), Arc::new(downloaded));
        log.push(sha.clone());
        newly_fetched_hashes.push(sha.clone());
    }
    let all_hashes: BTreeSet<String> = manifest.all_blob_hashes();
    let reused_cached_hashes: Vec<String> = all_hashes
        .iter()
        .filter(|sha: &&String| !newly_fetched_hashes.contains(*sha))
        .cloned()
        .collect();
    let mut warmed_artifacts: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    for (art_key, artifact) in manifest.get_artifacts().iter() {
        let blob: Arc<Vec<u8>> = safe_rwlock_read(&shared.blob_cache)
            .and_then(
                |guard: RwLockReadGuard<'_, HashMap<String, Arc<Vec<u8>>>>| {
                    guard.get(artifact.get_sha256()).cloned()
                },
            )
            .ok_or_else(|| DynamicReleaseError::BlobMissing(artifact.get_sha256().clone()))?;
        let warmed: WarmedArtifact = warm_verified_artifact(
            artifact,
            blob.as_slice(),
            config_spec.get_host_abi(),
            &config_spec.get_sandbox_config(),
        )?;
        let _: Option<WarmedArtifact> = warmed_artifacts.insert(art_key.clone(), warmed);
    }
    let affected_routes: Vec<String> = manifest.affected_routes_since(prev_manifest.as_ref());
    let mut migrated_ui_states: BTreeMap<String, ComponentUiStateSnapshot> = BTreeMap::new();
    let mut snap_rev: u64 = 0;
    let mut snap_entity_revs: BTreeMap<String, u64> = BTreeMap::new();
    if let Some(snap) = snapshot {
        snap_rev = snap.get_business_revision();
        for (eid, (erev, _)) in snap.get_entity_snapshots().iter() {
            let _: Option<u64> = snap_entity_revs.insert(eid.clone(), *erev);
        }
        let target_route_opt: Option<&RouteManifest> = manifest.get_routes().get(snap.get_route());
        for (addr_key, ui_snap) in snap.get_ui_states().iter() {
            let slot_name: &str = ui_snap.get_address().get_slot_key().as_str();
            let target_schema: u32 = target_route_opt
                .and_then(|rm: &RouteManifest| rm.get_slot_bindings().get(slot_name))
                .and_then(|ak: &String| manifest.get_artifacts().get(ak))
                .map(BlobArtifact::get_state_schema_version)
                .unwrap_or_else(|| ui_snap.get_schema_version());
            let migrated: ComponentUiStateSnapshot =
                shared
                    .migrator
                    .migrate(ui_snap.get_schema_version(), target_schema, ui_snap)?;
            let _: Option<ComponentUiStateSnapshot> =
                migrated_ui_states.insert(addr_key.clone(), migrated);
        }
    }
    let manifest_sha256: String = manifest.manifest_sha256()?;
    let thread_name: String = {
        #[cfg(not(target_arch = "wasm32"))]
        {
            current()
                .name()
                .unwrap_or(UPDATE_WORKER_THREAD_NAME)
                .to_string()
        }
        #[cfg(target_arch = "wasm32")]
        {
            UPDATE_WORKER_THREAD_NAME.to_string()
        }
    };
    let Some(mut guard) = safe_rwlock_write(&shared.last_prepared_manifest) else {
        return Err(DynamicReleaseError::StorageError(
            ERR_STATE_STORE_UNAVAILABLE.to_string(),
        ));
    };
    *guard = Some(manifest.clone());
    Ok(PreparedReleaseCandidate {
        manifest,
        manifest_sha256,
        warmed_artifacts,
        affected_routes,
        newly_fetched_hashes,
        reused_cached_hashes,
        migrated_ui_states,
        snapshot_business_revision: snap_rev,
        snapshot_entity_revisions: snap_entity_revs,
        prepared_on_thread: thread_name,
    })
}

/// Updates `shared.sse_live` and signals `ui_attention_flag` ONLY when live connectivity actually transitions.
///
/// # Arguments
///
/// - `&UpdateWorkerShared` - Shared background worker state.
/// - `bool` - Whether the SSE stream currently holds a live HTTP 200 connection.
#[cfg(not(target_arch = "wasm32"))]
fn set_worker_sse_live(shared: &UpdateWorkerShared, live: bool) {
    if shared.sse_live.swap(live, Ordering::AcqRel) != live {
        shared.ui_attention_flag.store(true, Ordering::Release);
        notify_frame_needed();
    }
}

/// Runs the dedicated background `UpdateWorker` SSE + manifest reconciliation loop until stopped.
///
/// # Arguments
///
/// - `Arc<UpdateWorkerShared>` - Shared worker coordination state.
#[cfg(not(target_arch = "wasm32"))]
fn run_update_worker_loop(shared: Arc<UpdateWorkerShared>) {
    let mut transport: HttpReleaseTransport = HttpReleaseTransport::new(
        shared.config.get_base_url().clone(),
        shared.config.get_http_timeout_ms(),
    );
    if let Some(proxy) = shared.config.proxy_url_str() {
        let _: &mut HttpReleaseTransport = transport.set_proxy_url(Some(proxy.to_string()));
    }
    if let Some(auth) = shared.config.proxy_auth_str() {
        let _: &mut HttpReleaseTransport = transport.set_proxy_auth(Some(auth.to_string()));
    }
    let backoff_ms: u64 = shared.config.get_reconnect_backoff_ms().max(25);
    while shared.running.load(Ordering::Acquire) {
        if shared.reconcile_requested.swap(false, Ordering::AcqRel) {
            reconcile_manifest_once(&shared, &transport);
        }
        if let Err(err) = stream_sse_session(&shared, &transport)
            && shared.running.load(Ordering::Acquire)
        {
            record_worker_error(&shared, Some(err));
        }
        set_worker_sse_live(&shared, false);
        if !shared.running.load(Ordering::Acquire) {
            break;
        }
        shared.reconcile_requested.store(true, Ordering::Release);
        let mut remaining_ms: u64 = backoff_ms;
        while remaining_ms > 0 && shared.running.load(Ordering::Acquire) {
            let slice_ms: u64 = remaining_ms.min(OTA_BACKOFF_SLICE_MS);
            sleep(Duration::from_millis(slice_ms));
            remaining_ms = remaining_ms.saturating_sub(slice_ms);
        }
    }
}

/// Updates `shared.last_error` and signals `ui_attention_flag` ONLY when the error state actually changed.
///
/// # Arguments
///
/// - `&UpdateWorkerShared` - Shared background worker state.
/// - `Option<DynamicReleaseError>` - New error value or `None` when healthy.
#[cfg(not(target_arch = "wasm32"))]
fn record_worker_error(shared: &UpdateWorkerShared, next_err: Option<DynamicReleaseError>) {
    let Some(mut err_slot): Option<RwLockWriteGuard<'_, Option<DynamicReleaseError>>> =
        safe_rwlock_write(&shared.last_error)
    else {
        return;
    };
    if *err_slot == next_err {
        return;
    }
    *err_slot = next_err;
    drop(err_slot);
    shared.ui_attention_flag.store(true, Ordering::Release);
    notify_frame_needed();
}

/// Reconciles the current channel manifest on startup, reconnect, or after an SSE gap.
///
/// # Arguments
///
/// - `&UpdateWorkerShared` - Shared worker state.
/// - `&HttpReleaseTransport` - Active HTTP transport.
#[cfg(not(target_arch = "wasm32"))]
fn reconcile_manifest_once(shared: &UpdateWorkerShared, transport: &HttpReleaseTransport) {
    let negotiation: ClientNegotiation = shared.config.negotiation();
    match transport.fetch_manifest(
        shared.config.get_project(),
        shared.config.get_channel(),
        &negotiation,
    ) {
        Ok(manifest) => {
            let seq: u64 = manifest.get_release_seq();
            let snapshot: Option<NestedStateSnapshot> =
                match safe_rwlock_write(&shared.pending_snapshot) {
                    Some(mut slot) => slot.take(),
                    None => None,
                };
            match prepare_release_with_shared(shared, transport, manifest, snapshot) {
                Ok(candidate) => {
                    if let Some(mut cur) = safe_rwlock_write(&shared.last_event_id) {
                        *cur = Some(seq.to_string());
                    }
                    if let Some(mut err_slot) = safe_rwlock_write(&shared.last_error) {
                        *err_slot = None;
                    }
                    shared.mailbox.push_candidate(candidate);
                    shared.ui_attention_flag.store(true, Ordering::Release);
                    notify_frame_needed();
                }
                Err(DynamicReleaseError::NonMonotonicRelease { .. }) => {
                    record_worker_error(shared, None);
                }
                Err(err) => {
                    record_worker_error(shared, Some(err));
                }
            }
        }
        Err(DynamicReleaseError::RouteNotFound(_)) => {
            record_worker_error(shared, None);
        }
        Err(err) => {
            record_worker_error(shared, Some(err));
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
unsafe extern "C" {
    /// Polls POSIX file descriptors with a millisecond timeout for HTTPS SSE pipes.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Pointer to `OtaPollFd` descriptor array.
    /// - `usize` - Number of descriptors.
    /// - `i32` - Timeout in milliseconds.
    ///
    /// # Returns
    ///
    /// - `i32` - Ready descriptor count, `0` on timeout, or `-1` on error.
    fn poll(fds: *mut c_void, nfds: usize, timeout: i32) -> i32;
}

/// Processes one decoded SSE wire line and returns `(cursor, ReleaseActivatedEvent)` when a matching event frame completes.
///
/// # Arguments
///
/// - `&str` - Single decoded SSE wire line (with or without trailing `\r\n`).
/// - `&str` - Configured client base URL used to validate event origin matching.
/// - `&mut Option<String>` - Accumulated `id:` field for the in-progress SSE event frame.
/// - `&mut Option<String>` - Accumulated `event:` type for the in-progress SSE event frame.
/// - `&mut String` - Accumulated `data:` payload buffer for the in-progress SSE event frame.
///
/// # Returns
///
/// - `Option<(String, ReleaseActivatedEvent)>` - Matching cursor and parsed event when a blank-line delimiter completes a `release.activated` frame.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn process_sse_wire_line(
    line: &str,
    base_url: &str,
    cur_id: &mut Option<String>,
    cur_event: &mut Option<String>,
    cur_data: &mut String,
) -> Option<(String, ReleaseActivatedEvent)> {
    let trimmed: &str = line.trim_end_matches(['\r', '\n']);
    if trimmed.is_empty() {
        let matched: Option<(String, ReleaseActivatedEvent)> = if !cur_data.is_empty() {
            let ev_name: &str = cur_event.as_deref().unwrap_or("");
            if ev_name == SSE_EVENT_RELEASE_ACTIVATED
                && let Ok(evt) = from_str::<ReleaseActivatedEvent>(cur_data)
                && hot_update_url_matches_event(base_url, &evt)
            {
                let cursor_str: String = cur_id
                    .clone()
                    .unwrap_or_else(|| evt.get_to_release().to_string());
                Some((cursor_str, evt))
            } else {
                None
            }
        } else {
            None
        };
        *cur_id = None;
        *cur_event = None;
        cur_data.clear();
        return matched;
    }
    if trimmed.starts_with(':') {
        return None;
    }
    if let Some(val) = trimmed.strip_prefix(SSE_WIRE_ID_PREFIX) {
        *cur_id = Some(val.trim().to_string());
    } else if let Some(val) = trimmed.strip_prefix(SSE_WIRE_EVENT_PREFIX) {
        *cur_event = Some(val.trim().to_string());
    } else if let Some(val) = trimmed.strip_prefix(SSE_WIRE_DATA_PREFIX) {
        if !cur_data.is_empty() {
            cur_data.push('\n');
        }
        cur_data.push_str(val.trim_start());
    }
    None
}

/// Builds validated `curl` CLI arguments for a persistent unbuffered HTTPS SSE event stream.
///
/// # Arguments
///
/// - `&str` - Validated SSE stream URL (`http://` or `https://`).
/// - `Option<&str>` - Optional `Last-Event-ID` resume cursor.
/// - `u64` - Connection timeout in milliseconds.
/// - `Option<&str>` - Optional explicit forward proxy URL.
/// - `Option<&str>` - Optional `Proxy-Authorization` credential string.
///
/// # Returns
///
/// - `Result<Vec<String>, DynamicReleaseError>` - Ordered `curl` argument vector or validation error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn build_ota_curl_sse_args(
    url: &str,
    last_event_id: Option<&str>,
    connect_timeout_ms: u64,
    proxy_url: Option<&str>,
    proxy_auth: Option<&str>,
) -> Result<Vec<String>, DynamicReleaseError> {
    let _: (bool, &str, &str) = parse_update_base_url(url)?;
    let connect_secs: String = connect_timeout_ms.max(1_000).div_ceil(1_000).to_string();
    let mut args: Vec<String> = vec![
        OTA_CURL_FLAG_SILENT_SHOW_ERR.to_string(),
        OTA_CURL_FLAG_INCLUDE.to_string(),
        OTA_CURL_FLAG_NO_BUFFER_SHORT.to_string(),
        OTA_CURL_FLAG_NO_BUFFER_LONG.to_string(),
        OTA_CURL_FLAG_LOCATION.to_string(),
        OTA_CURL_FLAG_CONNECT_TIMEOUT.to_string(),
        connect_secs,
        OTA_CURL_FLAG_HEADER.to_string(),
        OTA_SSE_ACCEPT_HEADER.to_string(),
        OTA_CURL_FLAG_HEADER.to_string(),
        OTA_SSE_CACHE_CONTROL_HEADER.to_string(),
    ];
    if let Some(cursor) = last_event_id
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        if !is_safe_ota_header_value(cursor) {
            return Err(DynamicReleaseError::NetworkError(
                ERR_INVALID_HTTP_HEADER.to_string(),
            ));
        }
        args.push(OTA_CURL_FLAG_HEADER.to_string());
        args.push(format!("{HDR_LAST_EVENT_ID}: {cursor}"));
    }
    if let Some(raw_proxy) = proxy_url
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        let _: (bool, &str, &str) = parse_update_base_url(raw_proxy)?;
        args.push(OTA_CURL_FLAG_PROXY.to_string());
        args.push(raw_proxy.to_string());
    }
    if let Some(raw_auth) = proxy_auth
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    {
        if !is_safe_ota_header_value(raw_auth) {
            return Err(DynamicReleaseError::NetworkError(
                ERR_INVALID_HTTP_HEADER.to_string(),
            ));
        }
        let encoded: String = encode_proxy_basic_auth(raw_auth);
        if !encoded.is_empty() {
            args.push(OTA_CURL_FLAG_PROXY_HEADER.to_string());
            args.push(format!("{HDR_PROXY_AUTHORIZATION}: {encoded}"));
        }
    }
    args.push(url.trim().to_string());
    Ok(args)
}

/// Applies a decoded SSE wire line against `shared` worker state, triggering reconciliation on matching `release.activated` frames.
///
/// # Arguments
///
/// - `&str` - Single decoded SSE wire line.
/// - `&UpdateWorkerShared` - Shared background worker state.
/// - `&HttpReleaseTransport` - Active OTA transport for manifest/blob fetches.
/// - `&mut Option<String>` - Accumulated `id:` cursor field.
/// - `&mut Option<String>` - Accumulated `event:` field.
/// - `&mut String` - Accumulated `data:` payload buffer.
#[cfg(not(target_arch = "wasm32"))]
fn handle_sse_wire_line(
    line: &str,
    shared: &UpdateWorkerShared,
    transport: &HttpReleaseTransport,
    cur_id: &mut Option<String>,
    cur_event: &mut Option<String>,
    cur_data: &mut String,
) {
    if let Some((cursor_str, _)) = process_sse_wire_line(
        line,
        shared.config.get_base_url(),
        cur_id,
        cur_event,
        cur_data,
    ) {
        if let Some(mut cur) = safe_rwlock_write(&shared.last_event_id) {
            *cur = Some(cursor_str);
        }
        reconcile_manifest_once(shared, transport);
    }
}

/// Parses one leading HTTP response header block emitted by `curl -i` into `(consumed_bytes, status_code, is_intermediate_hop)`.
///
/// # Arguments
///
/// - `&[u8]` - Accumulated leading bytes from `curl -i` stdout.
///
/// # Returns
///
/// - `Result<Option<(usize, u16, bool)>, DynamicReleaseError>` - `Ok(None)` when header terminator has not arrived yet, `Ok(Some((end_offset, status, intermediate)))` once parsed, or `Err` on malformed HTTP status line.
#[cfg(any(test, target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) fn parse_sse_http_header_block(
    buf: &[u8],
) -> Result<Option<(usize, u16, bool)>, DynamicReleaseError> {
    let sep_pos: Option<(usize, usize)> = buf
        .windows(HTTP_HEADER_END_MARKER.len())
        .position(|w: &[u8]| w == HTTP_HEADER_END_MARKER)
        .map(|p: usize| (p, HTTP_HEADER_END_MARKER.len()))
        .or_else(|| {
            buf.windows(OTA_HEADER_END_LF.len())
                .position(|w: &[u8]| w == OTA_HEADER_END_LF)
                .map(|p: usize| (p, OTA_HEADER_END_LF.len()))
        });
    let Some((header_end, sep_len)) = sep_pos else {
        return Ok(None);
    };
    let head_str: &str = from_utf8(&buf[..header_end])
        .map_err(|_| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
    let status_line: &str = head_str
        .lines()
        .find(|line: &&str| !line.trim().is_empty())
        .ok_or_else(|| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
    let status_code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|tok: &str| tok.parse::<u16>().ok())
        .ok_or_else(|| DynamicReleaseError::NetworkError(ERR_MALFORMED_HTTP_RESP.to_string()))?;
    let is_proxy_connect: bool = status_code == 200
        && status_line
            .to_ascii_lowercase()
            .contains(OTA_PROXY_ESTABLISHED_LOWER);
    let is_redirect: bool = [301_u16, 302, 303, 307, 308].contains(&status_code);
    let is_informational: bool = (100..200).contains(&status_code);
    let is_intermediate: bool = if is_proxy_connect {
        true
    } else {
        is_redirect || is_informational
    };
    Ok(Some((header_end + sep_len, status_code, is_intermediate)))
}

/// Opens a persistent HTTPS SSE stream via unbuffered `curl -sS -i -N --no-buffer` verifying HTTP 200 before going live.
///
/// # Arguments
///
/// - `&UpdateWorkerShared` - Shared worker state.
/// - `&HttpReleaseTransport` - Active transport for manifest/blob fetches.
/// - `&str` - Target HTTPS `host[:port]` authority.
/// - `&str` - Normalized SSE request path and query string.
/// - `Option<&str>` - Optional `Last-Event-ID` resume cursor.
///
/// # Returns
///
/// - `Result<(), DynamicReleaseError>` - Returns cleanly on stop/EOF or network error.
#[cfg(not(target_arch = "wasm32"))]
fn stream_https_sse_session(
    shared: &UpdateWorkerShared,
    transport: &HttpReleaseTransport,
    authority: &str,
    path: &str,
    last_id: Option<&str>,
) -> Result<(), DynamicReleaseError> {
    let url: String = format!("{UPDATE_HTTPS_SCHEME}{authority}{path}");
    let args: Vec<String> = build_ota_curl_sse_args(
        &url,
        last_id,
        shared.config.get_http_timeout_ms(),
        shared.config.proxy_url_str(),
        shared.config.proxy_auth_str(),
    )?;
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    {
        let mut child: Child = Command::new(OTA_CMD_CURL)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err: io::Error| {
                if err.kind() == ErrorKind::NotFound {
                    DynamicReleaseError::NetworkError(format!(
                        "{ERR_HTTPS_TRANSPORT_UNAVAILABLE}: {err}"
                    ))
                } else {
                    DynamicReleaseError::NetworkError(err.to_string())
                }
            })?;
        let Some(mut stdout_pipe) = child.stdout.take() else {
            let _: io::Result<()> = child.kill();
            let _: io::Result<ExitStatus> = child.wait();
            return Err(DynamicReleaseError::NetworkError(
                ERR_MALFORMED_HTTP_RESP.to_string(),
            ));
        };
        {
            let mut slot: MutexGuard<'_, Option<Child>> = shared.active_sse_child.blocking_lock();
            *slot = Some(child);
        }
        let mut cur_id: Option<String> = None;
        let mut cur_event: Option<String> = None;
        let mut cur_data: String = String::new();
        let mut pending_bytes: Vec<u8> = Vec::with_capacity(512);
        let mut scratch: [u8; 2048] = [0u8; 2048];
        let mut headers_verified: bool = false;
        let mut session_res: Result<(), DynamicReleaseError> = Ok(());
        while shared.running.load(Ordering::Acquire) {
            if headers_verified && shared.reconcile_requested.swap(false, Ordering::AcqRel) {
                reconcile_manifest_once(shared, transport);
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            {
                let mut pfd: OtaPollFd = OtaPollFd {
                    fd: stdout_pipe.as_raw_fd(),
                    events: OTA_UNIX_POLLIN,
                    revents: 0,
                };
                let ready: i32 = unsafe {
                    poll(
                        (&mut pfd as *mut OtaPollFd).cast::<c_void>(),
                        1,
                        OTA_SSE_POLL_TIMEOUT_MS,
                    )
                };
                if ready == 0 {
                    continue;
                }
                if ready < 0 {
                    if io::Error::last_os_error().kind() == ErrorKind::Interrupted {
                        continue;
                    }
                    session_res = Err(DynamicReleaseError::NetworkError(
                        io::Error::last_os_error().to_string(),
                    ));
                    break;
                }
            }
            match stdout_pipe.read(&mut scratch) {
                Ok(0) => {
                    if headers_verified && !pending_bytes.is_empty() {
                        let tail: Vec<u8> = take(&mut pending_bytes);
                        let line: String = String::from_utf8_lossy(&tail).into_owned();
                        handle_sse_wire_line(
                            &line,
                            shared,
                            transport,
                            &mut cur_id,
                            &mut cur_event,
                            &mut cur_data,
                        );
                    }
                    break;
                }
                Ok(n) => {
                    pending_bytes.extend_from_slice(&scratch[..n]);
                    if !headers_verified {
                        loop {
                            match parse_sse_http_header_block(&pending_bytes) {
                                Ok(None) => break,
                                Ok(Some((consumed, status_code, is_intermediate))) => {
                                    let _: Vec<u8> = pending_bytes.drain(..consumed).collect();
                                    if is_intermediate {
                                        continue;
                                    }
                                    if status_code != 200 {
                                        session_res = Err(DynamicReleaseError::NetworkError(
                                            format!("{ERR_HTTP_NON_OK}: HTTP {status_code}"),
                                        ));
                                        break;
                                    }
                                    headers_verified = true;
                                    let _: u64 =
                                        shared.sse_connect_count.fetch_add(1, Ordering::AcqRel);
                                    set_worker_sse_live(shared, true);
                                    reconcile_manifest_once(shared, transport);
                                    break;
                                }
                                Err(err) => {
                                    session_res = Err(err);
                                    break;
                                }
                            }
                        }
                        if session_res.is_err() {
                            break;
                        }
                        if !headers_verified {
                            continue;
                        }
                    }
                    while let Some(nl_pos) = pending_bytes.iter().position(|b: &u8| *b == b'\n') {
                        let line_bytes: Vec<u8> = pending_bytes.drain(..=nl_pos).collect();
                        let line: String = String::from_utf8_lossy(&line_bytes).into_owned();
                        handle_sse_wire_line(
                            &line,
                            shared,
                            transport,
                            &mut cur_id,
                            &mut cur_event,
                            &mut cur_data,
                        );
                    }
                }
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) => {
                    session_res = Err(DynamicReleaseError::NetworkError(err.to_string()));
                    break;
                }
            }
        }
        drop(stdout_pipe);
        let child_opt: Option<Child> = {
            let mut slot: MutexGuard<'_, Option<Child>> = shared.active_sse_child.blocking_lock();
            slot.take()
        };
        let mut stderr_text: String = String::new();
        let exit_status: Option<ExitStatus> = if let Some(mut active_child) = child_opt {
            if !shared.running.load(Ordering::Acquire) || session_res.is_err() || headers_verified {
                let _: io::Result<()> = active_child.kill();
            }
            let wait_res: Option<ExitStatus> = active_child.wait().ok();
            if let Some(mut err_pipe) = active_child.stderr.take() {
                let _: io::Result<usize> = err_pipe.read_to_string(&mut stderr_text);
            }
            wait_res
        } else {
            None
        };
        if session_res.is_ok() && !headers_verified && shared.running.load(Ordering::Acquire) {
            let detail: String = stderr_text.trim().to_string();
            let err_msg: String = if !detail.is_empty() {
                detail
            } else if let Some(status) = exit_status {
                format!("{ERR_HTTP_NON_OK}: curl exited {:?}", status.code())
            } else {
                ERR_MALFORMED_HTTP_RESP.to_string()
            };
            session_res = Err(DynamicReleaseError::NetworkError(err_msg));
        }
        session_res
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: (&HttpReleaseTransport, Vec<String>) = (transport, args);
        Err(DynamicReleaseError::NetworkError(
            ERR_HTTPS_TRANSPORT_UNAVAILABLE.to_string(),
        ))
    }
}

/// Opens a persistent HTTP/1.1 or HTTPS SSE connection with `Last-Event-ID` and triggers background preparation on `release.activated`.
///
/// # Arguments
///
/// - `&UpdateWorkerShared` - Shared worker state.
/// - `&HttpReleaseTransport` - Active HTTP transport for manifest/blob fetches.
///
/// # Returns
///
/// - `Result<(), DynamicReleaseError>` - Returns when disconnected or stopped.
#[cfg(not(target_arch = "wasm32"))]
fn stream_sse_session(
    shared: &UpdateWorkerShared,
    transport: &HttpReleaseTransport,
) -> Result<(), DynamicReleaseError> {
    let (is_https, authority, prefix): (bool, &str, &str) =
        parse_update_base_url(shared.config.get_base_url())?;
    let mode_tok: &str = delivery_mode_query_token(shared.config.get_delivery_mode());
    let base_prefix: String = if prefix.is_empty() {
        String::new()
    } else {
        format!("/{prefix}")
    };
    let path: String = format!(
        "{base_prefix}/v1/projects/{}/channels/{}/events?protocol={DYNAMIC_PROTOCOL_VERSION_V1}&abi={}&mode={mode_tok}",
        shared.config.get_project(),
        shared.config.get_channel(),
        shared.config.get_host_abi()
    );
    let last_id: Option<String> = match safe_rwlock_read(&shared.last_event_id) {
        Some(guard) => guard.clone(),
        None => None,
    };
    if is_https {
        return stream_https_sse_session(shared, transport, authority, &path, last_id.as_deref());
    }
    let proxy_opt: Option<&str> = shared
        .config
        .proxy_url_str()
        .map(str::trim)
        .filter(|point_val: &&str| !point_val.is_empty());
    let dial_authority: &str = if let Some(raw_proxy) = proxy_opt {
        let (_, proxy_host, _): (bool, &str, &str) = parse_update_base_url(raw_proxy)?;
        proxy_host
    } else {
        authority
    };
    let timeout: Duration = Duration::from_millis(shared.config.get_http_timeout_ms().max(100));
    let mut stream: TcpStream = connect_http_authority(dial_authority, timeout)?;
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
    let request_target: String = if proxy_opt.is_some() {
        format!("{UPDATE_HTTP_SCHEME}{authority}{path}")
    } else {
        path
    };
    let mut req: String = format!(
        "GET {request_target} HTTP/1.1\r\nHost: {authority}\r\nAccept: text/event-stream\r\nCache-Control: no-cache\r\n"
    );
    if proxy_opt.is_some() {
        req.push_str(&format!("{HDR_PROXY_CONNECTION}: keep-alive\r\n"));
        if let Some(auth) = shared
            .config
            .proxy_auth_str()
            .map(str::trim)
            .filter(|alpha_val: &&str| !alpha_val.is_empty())
        {
            let encoded: String = encode_proxy_basic_auth(auth);
            if !encoded.is_empty() {
                req.push_str(&format!("{HDR_PROXY_AUTHORIZATION}: {encoded}\r\n"));
            }
        }
    }
    if let Some(cursor) = last_id.as_deref() {
        req.push_str(&format!("{HDR_LAST_EVENT_ID}: {cursor}\r\n"));
    }
    req.push_str("\r\n");
    stream
        .write_all(req.as_bytes())
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
    let _: Result<(), io::Error> = stream.flush();
    let mut reader: BufReader<TcpStream> = BufReader::new(stream);
    let mut status_line: String = String::new();
    let n_status: usize = reader
        .read_line(&mut status_line)
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
    if n_status == 0 || !status_line.contains("200") {
        return Err(DynamicReleaseError::NetworkError(format!(
            "{ERR_HTTP_NON_OK}: {status_line}"
        )));
    }
    let mut is_chunked: bool = false;
    loop {
        let mut hdr_line: String = String::new();
        let n_hdr: usize = reader
            .read_line(&mut hdr_line)
            .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
        if n_hdr == 0 || hdr_line == "\r\n" || hdr_line == "\n" {
            break;
        }
        if let Some((k, v)) = hdr_line.split_once(':')
            && k.trim().eq_ignore_ascii_case(HDR_TRANSFER_ENCODING_KEY)
            && v.trim()
                .to_ascii_lowercase()
                .contains(HDR_TRANSFER_ENCODING_CHUNKED)
        {
            is_chunked = true;
        }
    }
    let _: u64 = shared.sse_connect_count.fetch_add(1, Ordering::AcqRel);
    set_worker_sse_live(shared, true);
    reconcile_manifest_once(shared, transport);
    let mut cur_id: Option<String> = None;
    let mut cur_event: Option<String> = None;
    let mut cur_data: String = String::new();
    let mut chunk_remaining: usize = 0;
    let mut expect_chunk_crlf: bool = false;
    let mut pending_sse_bytes: Vec<u8> = Vec::with_capacity(256);
    while shared.running.load(Ordering::Acquire) {
        if shared.reconcile_requested.swap(false, Ordering::AcqRel) {
            reconcile_manifest_once(shared, transport);
        }
        match read_next_sse_line(
            &mut reader,
            is_chunked,
            &mut chunk_remaining,
            &mut expect_chunk_crlf,
            &mut pending_sse_bytes,
        ) {
            Ok(None) => break,
            Ok(Some(line)) => {
                handle_sse_wire_line(
                    &line,
                    shared,
                    transport,
                    &mut cur_id,
                    &mut cur_event,
                    &mut cur_data,
                );
            }
            Err(err)
                if err.kind() == io::ErrorKind::WouldBlock
                    || err.kind() == io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(err) => {
                return Err(DynamicReleaseError::NetworkError(err.to_string()));
            }
        }
    }
    Ok(())
}

/// Reads the next `\n`-terminated SSE line from `reader`, transparently decoding HTTP/1.1 chunked framing when active.
///
/// # Arguments
///
/// - `&mut BufReader<TcpStream>` - Active SSE socket reader.
/// - `bool` - Whether `Transfer-Encoding: chunked` was negotiated in the HTTP response head.
/// - `&mut usize` - Remaining unread byte count inside the active chunk.
/// - `&mut bool` - Whether the trailing `\r\n` terminator of a finished chunk must be consumed next.
/// - `&mut Vec<u8>` - Incremental decoded byte buffer preserving partial lines across read timeouts.
///
/// # Returns
///
/// - `io::Result<Option<String>>` - Next decoded line (`Some`), clean EOF (`None`), or I/O error (`WouldBlock`/`TimedOut`).
#[cfg(not(target_arch = "wasm32"))]
fn read_next_sse_line(
    reader: &mut BufReader<TcpStream>,
    is_chunked: bool,
    chunk_remaining: &mut usize,
    expect_chunk_crlf: &mut bool,
    pending_bytes: &mut Vec<u8>,
) -> io::Result<Option<String>> {
    loop {
        if let Some(nl_pos) = pending_bytes.iter().position(|b: &u8| *b == b'\n') {
            let line_bytes: Vec<u8> = pending_bytes.drain(..=nl_pos).collect();
            let text: String = String::from_utf8_lossy(&line_bytes).into_owned();
            return Ok(Some(text));
        }
        if !is_chunked {
            let mut raw_line: String = String::new();
            let n: usize = reader.read_line(&mut raw_line)?;
            if n == 0 {
                if pending_bytes.is_empty() {
                    return Ok(None);
                }
                let tail: Vec<u8> = take(pending_bytes);
                return Ok(Some(String::from_utf8_lossy(&tail).into_owned()));
            }
            pending_bytes.extend_from_slice(raw_line.as_bytes());
            continue;
        }
        if *expect_chunk_crlf {
            let mut crlf: String = String::new();
            let n: usize = reader.read_line(&mut crlf)?;
            if n == 0 {
                return Ok(None);
            }
            *expect_chunk_crlf = false;
        }
        if *chunk_remaining == 0 {
            let mut size_line: String = String::new();
            let n: usize = reader.read_line(&mut size_line)?;
            if n == 0 {
                return Ok(None);
            }
            let hex_part: &str = size_line
                .trim_end_matches(['\r', '\n'])
                .split(';')
                .next()
                .unwrap_or("")
                .trim();
            let chunk_len: usize = usize::from_str_radix(hex_part, 16)
                .map_err(|_| io::Error::new(ErrorKind::InvalidData, ERR_MALFORMED_HTTP_RESP))?;
            if chunk_len == 0 {
                return Ok(None);
            }
            *chunk_remaining = chunk_len;
        }
        let mut scratch: [u8; 2048] = [0; 2048];
        let to_read: usize = (*chunk_remaining).min(scratch.len());
        let n: usize = reader.read(&mut scratch[..to_read])?;
        if n == 0 {
            return Ok(None);
        }
        pending_bytes.extend_from_slice(&scratch[..n]);
        *chunk_remaining = chunk_remaining.saturating_sub(n);
        if *chunk_remaining == 0 {
            *expect_chunk_crlf = true;
        }
    }
}
