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
pub fn encode_proxy_basic_auth(raw: &str) -> String {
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
pub fn resolve_proxy_env_from<CallbackFn>(get_var: CallbackFn) -> HotUpdateProxyConfig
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
    let proxy_url: Option<String> = lookup_non_empty(&get_var, ENV_EUV_PROXY_URL)
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTPS_PROXY))
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTP_PROXY))
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTPS_PROXY_LOWER))
        .or_else(|| lookup_non_empty(&get_var, ENV_HTTP_PROXY_LOWER));
    HotUpdateProxyConfig::new(
        server_url,
        proxy_url,
        None,
        DEFAULT_HOT_UPDATE_CHANNEL.to_string(),
        true,
        DEFAULT_POLL_FALLBACK_SECS,
    )
}

/// Resolves a `HotUpdateProxyConfig` from standard process environment variables (`EUV_UPDATE_URL`, `EUV_PROXY_URL`, `HTTPS_PROXY`, `HTTP_PROXY`).
///
/// # Returns
///
/// - `HotUpdateProxyConfig` - Resolved on-device hot-update configuration.
#[must_use]
pub fn resolve_proxy_env() -> HotUpdateProxyConfig {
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
pub fn start_updates(
    config: UpdateClientConfig,
    migrator: Arc<dyn StateMigrator>,
    initial_manifest: Option<ReleaseManifest>,
) -> Result<UpdateWorkerHandle, DynamicReleaseError> {
    let initial_seq: u64 = initial_manifest
        .as_ref()
        .map(ReleaseManifest::get_release_seq)
        .unwrap_or(0);
    let mailbox: CandidateMailbox =
        CandidateMailbox::new(config.get_mailbox_capacity(), initial_seq);
    let shared: Arc<UpdateWorkerShared> = Arc::new(UpdateWorkerShared {
        config,
        mailbox,
        blob_cache: Mutex::new(HashMap::new()),
        fetched_hashes_log: Mutex::new(Vec::new()),
        last_event_id: Mutex::new(if initial_seq > 0 {
            Some(initial_seq.to_string())
        } else {
            None
        }),
        last_prepared_manifest: Mutex::new(initial_manifest),
        last_error: Mutex::new(None),
        pending_snapshot: Mutex::new(None),
        migrator,
        running: AtomicBool::new(true),
        reconcile_requested: AtomicBool::new(true),
        sse_connect_count: AtomicU64::new(0),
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

/// Parses an `http://host:port` base URL into `(host_port, base_path)`.
///
/// # Arguments
///
/// - `&str` - Base URL string.
///
/// # Returns
///
/// - `Result<(&str, &str), DynamicReleaseError>` - Host-and-port authority and normalized prefix path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parse_http_base_url(base_url: &str) -> Result<(&str, &str), DynamicReleaseError> {
    let trimmed: &str = base_url.trim().trim_end_matches('/');
    let Some(rest) = trimmed.strip_prefix(UPDATE_HTTP_SCHEME) else {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    };
    if rest.is_empty() {
        return Err(DynamicReleaseError::NetworkError(
            ERR_INVALID_HTTP_BASE_URL.to_string(),
        ));
    }
    if let Some((authority, path)) = rest.split_once('/') {
        Ok((authority, path))
    } else {
        Ok((rest, ""))
    }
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

/// Executes a single synchronous HTTP/1.1 GET request against `authority` (directly or via an explicit HTTP forward proxy) and returns `(status_code, body)`.
///
/// # Arguments
///
/// - `&str` - Target `host:port` authority.
/// - `&str` - Request path and query string.
/// - `&[(&str, &str)]` - Additional HTTP headers to include.
/// - `u64` - Connect/read timeout in milliseconds.
/// - `Option<&str>` - Optional explicit HTTP forward proxy URL (`http://proxy:port`).
/// - `Option<&str>` - Optional `Proxy-Authorization` credential string.
///
/// # Returns
///
/// - `Result<(u16, Vec<u8>), DynamicReleaseError>` - HTTP status code and decoded response body.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn http_get_once_with_proxy(
    authority: &str,
    path_and_query: &str,
    extra_headers: &[(&str, &str)],
    timeout_ms: u64,
    proxy_url: Option<&str>,
    proxy_auth: Option<&str>,
) -> Result<(u16, Vec<u8>), DynamicReleaseError> {
    let (dial_authority, request_target): (&str, String) = if let Some(raw_proxy) = proxy_url
        .map(str::trim)
        .filter(|point_val: &&str| !point_val.is_empty())
    {
        let (proxy_auth_host, _): (&str, &str) = parse_http_base_url(raw_proxy)?;
        (
            proxy_auth_host,
            format!("{UPDATE_HTTP_SCHEME}{authority}{path_and_query}"),
        )
    } else {
        (authority, path_and_query.to_string())
    };
    let addr: SocketAddr = dial_authority
        .to_socket_addrs()
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?
        .next()
        .ok_or_else(|| DynamicReleaseError::NetworkError(ERR_INVALID_HTTP_BASE_URL.to_string()))?;
    let timeout: Duration = Duration::from_millis(timeout_ms.max(100));
    let mut stream: TcpStream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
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
            let parsed: WasmParsedModule =
                parse_wasm_binary(bytes, sandbox_config).map_err(|err: WasmDynamicError| {
                    DynamicReleaseError::BrokenDependencyClosure(format!(
                        "{ERR_WASM_ARTIFACT_ABI}: {err}"
                    ))
                })?;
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
    manifest.validate_for_host(
        config_spec.get_host_abi(),
        config_spec.get_capabilities(),
        config_spec.get_delivery_mode(),
        config_spec.get_max_artifact_bytes(),
    )?;
    let prev_manifest: Option<ReleaseManifest> = shared
        .last_prepared_manifest
        .lock()
        .ok()
        .and_then(|green_val: MutexGuard<'_, Option<ReleaseManifest>>| green_val.clone());
    if let Some(prev) = prev_manifest.as_ref()
        && manifest.get_release_seq() <= prev.get_release_seq()
    {
        return Err(DynamicReleaseError::NonMonotonicRelease {
            current: prev.get_release_seq(),
            incoming: manifest.get_release_seq(),
        });
    }
    let cached_keys: HashSet<String> = shared
        .blob_cache
        .lock()
        .map(
            |text_value: MutexGuard<'_, HashMap<String, Arc<Vec<u8>>>>| {
                text_value.keys().cloned().collect()
            },
        )
        .unwrap_or_default();
    let missing_hashes: Vec<String> = manifest.missing_blob_hashes(&cached_keys);
    let mut newly_fetched_hashes: Vec<String> = Vec::with_capacity(missing_hashes.len());
    for sha in missing_hashes.iter() {
        let downloaded: Vec<u8> = transport.fetch_blob(sha, 0)?;
        let actual_sha: String = sha256_hex(&downloaded);
        if !constant_time_eq(actual_sha.as_bytes(), sha.as_bytes()) {
            return Err(DynamicReleaseError::HashMismatch {
                expected: sha.clone(),
                actual: actual_sha,
            });
        }
        if let Ok(mut cache) = shared.blob_cache.lock() {
            let _: Option<Arc<Vec<u8>>> = cache.insert(sha.clone(), Arc::new(downloaded));
        }
        if let Ok(mut log) = shared.fetched_hashes_log.lock() {
            log.push(sha.clone());
        }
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
        let blob: Arc<Vec<u8>> = shared
            .blob_cache
            .lock()
            .ok()
            .and_then(|label_str: MutexGuard<'_, HashMap<String, Arc<Vec<u8>>>>| {
                label_str.get(artifact.get_sha256()).cloned()
            })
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
    if let Ok(mut guard) = shared.last_prepared_manifest.lock() {
        *guard = Some(manifest.clone());
    }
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
    let backoff: Duration = Duration::from_millis(shared.config.get_reconnect_backoff_ms().max(25));
    while shared.running.load(Ordering::Acquire) {
        if shared.reconcile_requested.swap(false, Ordering::AcqRel) {
            reconcile_manifest_once(&shared, &transport);
        }
        let _: Result<(), DynamicReleaseError> = stream_sse_session(&shared, &transport);
        if !shared.running.load(Ordering::Acquire) {
            break;
        }
        shared.reconcile_requested.store(true, Ordering::Release);
        sleep(backoff);
    }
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
                shared.pending_snapshot.lock().ok().and_then(
                    |mut green_val: MutexGuard<'_, Option<NestedStateSnapshot>>| green_val.take(),
                );
            match prepare_release_with_shared(shared, transport, manifest, snapshot) {
                Ok(candidate) => {
                    if let Ok(mut cur) = shared.last_event_id.lock() {
                        *cur = Some(seq.to_string());
                    }
                    shared.mailbox.push_candidate(candidate);
                }
                Err(DynamicReleaseError::NonMonotonicRelease { .. }) => {}
                Err(err) => {
                    if let Ok(mut err_slot) = shared.last_error.lock() {
                        *err_slot = Some(err);
                    }
                }
            }
        }
        Err(err) => {
            if let Ok(mut err_slot) = shared.last_error.lock() {
                *err_slot = Some(err);
            }
        }
    }
}

/// Opens a persistent HTTP/1.1 SSE connection with `Last-Event-ID` and triggers background preparation on `release.activated`.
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
    let (authority, prefix): (&str, &str) = parse_http_base_url(shared.config.get_base_url())?;
    let proxy_opt: Option<&str> = shared
        .config
        .proxy_url_str()
        .map(str::trim)
        .filter(|point_val: &&str| !point_val.is_empty());
    let dial_authority: &str = if let Some(raw_proxy) = proxy_opt {
        let (proxy_host, _): (&str, &str) = parse_http_base_url(raw_proxy)?;
        proxy_host
    } else {
        authority
    };
    let addr: SocketAddr = dial_authority
        .to_socket_addrs()
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?
        .next()
        .ok_or_else(|| DynamicReleaseError::NetworkError(ERR_INVALID_HTTP_BASE_URL.to_string()))?;
    let timeout: Duration = Duration::from_millis(shared.config.get_http_timeout_ms().max(100));
    let mut stream: TcpStream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
    let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let _: Result<(), io::Error> = stream.set_write_timeout(Some(timeout));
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
    let request_target: String = if proxy_opt.is_some() {
        format!("{UPDATE_HTTP_SCHEME}{authority}{path}")
    } else {
        path
    };
    let last_id: Option<String> = shared
        .last_event_id
        .lock()
        .ok()
        .and_then(|text_value: MutexGuard<'_, Option<String>>| text_value.clone());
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
    loop {
        let mut hdr_line: String = String::new();
        let n_hdr: usize = reader
            .read_line(&mut hdr_line)
            .map_err(|err: io::Error| DynamicReleaseError::NetworkError(err.to_string()))?;
        if n_hdr == 0 || hdr_line == "\r\n" || hdr_line == "\n" {
            break;
        }
    }
    let _: u64 = shared.sse_connect_count.fetch_add(1, Ordering::AcqRel);
    reconcile_manifest_once(shared, transport);
    let mut cur_id: Option<String> = None;
    let mut cur_event: Option<String> = None;
    let mut cur_data: String = String::new();
    while shared.running.load(Ordering::Acquire) {
        if shared.reconcile_requested.swap(false, Ordering::AcqRel) {
            reconcile_manifest_once(shared, transport);
        }
        let mut line: String = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                let trimmed: &str = line.trim_end_matches(['\r', '\n']);
                if trimmed.is_empty() {
                    if !cur_data.is_empty() {
                        let ev_name: &str = cur_event.as_deref().unwrap_or("");
                        if ev_name == SSE_EVENT_RELEASE_ACTIVATED
                            && let Ok(evt) = from_str::<ReleaseActivatedEvent>(&cur_data)
                        {
                            let cursor_str: String = cur_id
                                .clone()
                                .unwrap_or_else(|| evt.get_to_release().to_string());
                            if let Ok(mut cur) = shared.last_event_id.lock() {
                                *cur = Some(cursor_str);
                            }
                            reconcile_manifest_once(shared, transport);
                        }
                    }
                    cur_id = None;
                    cur_event = None;
                    cur_data.clear();
                } else if trimmed.starts_with(':') {
                    continue;
                } else if let Some(val) = trimmed.strip_prefix(SSE_WIRE_ID_PREFIX) {
                    cur_id = Some(val.trim().to_string());
                } else if let Some(val) = trimmed.strip_prefix(SSE_WIRE_EVENT_PREFIX) {
                    cur_event = Some(val.trim().to_string());
                } else if let Some(val) = trimmed.strip_prefix(SSE_WIRE_DATA_PREFIX) {
                    if !cur_data.is_empty() {
                        cur_data.push('\n');
                    }
                    cur_data.push_str(val.trim_start());
                }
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
