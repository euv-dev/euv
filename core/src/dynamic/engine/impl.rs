use super::*;

/// Production defaults for `HotUpdateProxyConfig`.
impl Default for HotUpdateProxyConfig {
    /// Returns default local hot-update server and direct connection settings.
    ///
    /// # Returns
    ///
    /// - `Self` - Default hot-update proxy configuration.
    fn default() -> Self {
        Self {
            server_url: DEFAULT_HOT_UPDATE_SERVER_URL.to_string(),
            proxy_url: None,
            proxy_auth: None,
            channel: DEFAULT_HOT_UPDATE_CHANNEL.to_string(),
            auto_apply: true,
            poll_fallback_secs: DEFAULT_POLL_FALLBACK_SECS,
            cache_dir: None,
        }
    }
}

/// Construction, proxy helpers, and client conversion on `HotUpdateProxyConfig`.
impl HotUpdateProxyConfig {
    /// Constructs a `HotUpdateProxyConfig` with explicit server, proxy, channel, and polling policy.
    ///
    /// # Arguments
    ///
    /// - `String` - Target update server base URL (direct or reverse-proxy prefix).
    /// - `Option<String>` - Optional explicit HTTP forward proxy URL.
    /// - `Option<String>` - Optional `Proxy-Authorization` credential string.
    /// - `String` - Target release channel name.
    /// - `bool` - Whether verified updates apply automatically.
    /// - `u64` - Fallback manifest polling cadence in seconds.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured hot-update proxy settings.
    #[must_use]
    pub fn new(
        server_url: String,
        proxy_url: Option<String>,
        proxy_auth: Option<String>,
        channel: String,
        auto_apply: bool,
        poll_fallback_secs: u64,
    ) -> Self {
        let clean_server: String = server_url.trim().trim_end_matches('/').to_string();
        let clean_proxy: Option<String> = proxy_url
            .map(|text_value: String| text_value.trim().trim_end_matches('/').to_string())
            .filter(|label_str: &String| !label_str.is_empty());
        let clean_auth: Option<String> = proxy_auth
            .map(|content_text: String| content_text.trim().to_string())
            .filter(|alpha_val: &String| !alpha_val.is_empty());
        let clean_channel: String = if channel.trim().is_empty() {
            DEFAULT_HOT_UPDATE_CHANNEL.to_string()
        } else {
            channel.trim().to_string()
        };
        Self {
            server_url: if clean_server.is_empty() {
                DEFAULT_HOT_UPDATE_SERVER_URL.to_string()
            } else {
                clean_server
            },
            proxy_url: clean_proxy,
            proxy_auth: clean_auth,
            channel: clean_channel,
            auto_apply,
            poll_fallback_secs: poll_fallback_secs.max(1),
            cache_dir: None,
        }
    }

    /// Returns the optional persistent on-device cache directory path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Proxy configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Configured cache directory path when set.
    #[must_use]
    pub fn cache_dir_path(&self) -> Option<&Path> {
        let Self { cache_dir, .. } = self;
        cache_dir.as_deref()
    }

    /// Returns the optional configured HTTP forward proxy URL.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Proxy configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Forward proxy URL when configured.
    #[must_use]
    pub fn proxy_url_str(&self) -> Option<&str> {
        let Self { proxy_url, .. } = self;
        proxy_url.as_deref()
    }

    /// Returns the optional configured `Proxy-Authorization` credential string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Proxy configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Proxy credential string when configured.
    #[must_use]
    pub fn proxy_auth_str(&self) -> Option<&str> {
        let Self { proxy_auth, .. } = self;
        proxy_auth.as_deref()
    }

    /// Resolves the effective base URL for Web `fetch` / `EventSource` clients (preferring a reverse-proxy base when provided).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Proxy configuration reference.
    ///
    /// # Returns
    ///
    /// - `String` - Normalized browser-reachable base URL without trailing slash.
    #[must_use]
    pub fn effective_web_base_url(&self) -> String {
        if let Some(proxy) = self.proxy_url_str() {
            let trimmed: &str = proxy.trim().trim_end_matches('/');
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
        self.get_server_url()
            .trim()
            .trim_end_matches('/')
            .to_string()
    }

    /// Resolves the canonical `DeliveryChannelMode` permitted on `platform` (`DeclarativeData` on JIT/Wasm-restricted containers, `WasmComponent` elsewhere).
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `DeliveryChannelMode` - Default channel delivery mode for `platform`.
    #[must_use]
    pub const fn recommended_delivery_mode(platform: PlatformKind) -> DeliveryChannelMode {
        match platform {
            PlatformKind::Ios
            | PlatformKind::IpadOs
            | PlatformKind::Wearable
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp => DeliveryChannelMode::DeclarativeData,
            PlatformKind::Web
            | PlatformKind::Android
            | PlatformKind::MacOs
            | PlatformKind::Windows
            | PlatformKind::Linux
            | PlatformKind::HarmonyOs
            | PlatformKind::Terminal
            | PlatformKind::TerminalCli
            | PlatformKind::Headless => DeliveryChannelMode::WasmComponent,
        }
    }

    /// Builds normalized capability tags advertised during manifest negotiation for `platform`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Capability tag list for `ClientNegotiation`.
    #[must_use]
    pub fn platform_capability_tags(platform: PlatformKind) -> Vec<String> {
        let capabilities: PlatformCapabilities = PlatformCapabilities::for_platform(platform);
        let mut tags: Vec<String> = vec![format!("platform:{}", platform.as_str())];
        if capabilities.get_hardware_gpu() {
            tags.push("gpu".to_string());
        }
        if capabilities.get_touch() {
            tags.push("touch".to_string());
        }
        if matches!(platform, PlatformKind::Terminal | PlatformKind::TerminalCli) {
            tags.push("terminal".to_string());
        }
        tags
    }

    /// Converts this `HotUpdateProxyConfig` into an `UpdateClientConfig` ready for `start_updates`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Proxy configuration reference.
    /// - `String` - Logical project identifier.
    /// - `Vec<u8>` - Trusted HMAC-SHA256 manifest verification key bytes.
    ///
    /// # Returns
    ///
    /// - `UpdateClientConfig` - Ready background worker client configuration.
    #[must_use]
    pub fn to_client_config(&self, project: String, verify_key: Vec<u8>) -> UpdateClientConfig {
        let mut config_spec: UpdateClientConfig = UpdateClientConfig::with_defaults(
            self.get_server_url().clone(),
            project,
            self.get_channel().clone(),
            verify_key,
        );
        if let Some(proxy) = self.proxy_url_str() {
            let _: &mut UpdateClientConfig = config_spec.set_proxy_url(Some(proxy.to_string()));
        }
        if let Some(auth) = self.proxy_auth_str() {
            let _: &mut UpdateClientConfig = config_spec.set_proxy_auth(Some(auth.to_string()));
        }
        if let Some(dir) = self.cache_dir_path() {
            let _: &mut UpdateClientConfig = config_spec.set_cache_dir(Some(dir.to_path_buf()));
        }
        config_spec
    }

    /// Converts this `HotUpdateProxyConfig` into a Full-App ABI v2 `UpdateClientConfig` accepting both ABI v2 full-app WASM and legacy ABI v1 packages.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Proxy configuration reference.
    /// - `String` - Logical project identifier.
    /// - `Vec<u8>` - Trusted HMAC-SHA256 manifest verification key bytes.
    ///
    /// # Returns
    ///
    /// - `UpdateClientConfig` - Full-App ABI v2 client configuration ready for `DynamicUpdateHub::connect_hot_updates`.
    #[must_use]
    pub fn to_full_app_client_config(
        &self,
        project: String,
        verify_key: Vec<u8>,
    ) -> UpdateClientConfig {
        let track: String =
            default_track_for(GUEST_APP_ABI_VERSION, DeliveryChannelMode::WasmComponent);
        let mut config_spec: UpdateClientConfig = self.to_client_config(project, verify_key);
        let _: &mut UpdateClientConfig = config_spec
            .set_host_abi(GUEST_APP_ABI_VERSION)
            .set_delivery_mode(DeliveryChannelMode::WasmComponent)
            .set_preferred_track(Some(track))
            .set_max_artifact_bytes(GUEST_DEFAULT_MAX_WASM_BYTES as u64);
        config_spec
    }

    /// Converts this `HotUpdateProxyConfig` into a platform-tailored `UpdateClientConfig` negotiating the platform's delivery mode, track, capabilities, and proxy credentials.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform.
    /// - `String` - Logical project identifier.
    /// - `Vec<u8>` - Trusted HMAC-SHA256 manifest verification key bytes.
    ///
    /// # Returns
    ///
    /// - `UpdateClientConfig` - Platform-configured hot-update client settings.
    #[must_use]
    pub fn to_platform_client_config(
        &self,
        platform: PlatformKind,
        project: String,
        verify_key: Vec<u8>,
    ) -> UpdateClientConfig {
        let mode: DeliveryChannelMode = Self::recommended_delivery_mode(platform);
        let track: String = default_track_for(DYNAMIC_HOST_ABI_V1, mode);
        let mut config_spec: UpdateClientConfig = self.to_client_config(project, verify_key);
        let _: &mut UpdateClientConfig = config_spec
            .set_delivery_mode(mode)
            .set_preferred_track(Some(track))
            .set_capabilities(Self::platform_capability_tags(platform));
        config_spec
    }
}

/// Safe defaults and builder helpers on `UpdateClientConfig`.
impl UpdateClientConfig {
    /// Creates a production-configured `UpdateClientConfig` with default ABI, WasmComponent mode, and budgets.
    ///
    /// # Arguments
    ///
    /// - `String` - Base HTTP server URL.
    /// - `String` - Project identifier.
    /// - `String` - Channel name.
    /// - `Vec<u8>` - Trusted HMAC-SHA256 verification key.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured update client settings.
    #[must_use]
    pub fn with_defaults(
        base_url: String,
        project: String,
        channel: String,
        verify_key: Vec<u8>,
    ) -> Self {
        let mut config_spec: Self = Self::new(base_url, project, channel, verify_key);
        config_spec
            .set_host_abi(DYNAMIC_HOST_ABI_V1)
            .set_delivery_mode(DeliveryChannelMode::WasmComponent)
            .set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES)
            .set_mailbox_capacity(DEFAULT_CANDIDATE_MAILBOX_CAPACITY)
            .set_reconnect_backoff_ms(DEFAULT_SSE_RECONNECT_MS)
            .set_http_timeout_ms(DEFAULT_UPDATE_HTTP_TIMEOUT_MS)
            .set_sandbox_config(WasmSandboxConfig::default());
        config_spec
    }

    /// Returns `true` when `client_url` and `server_url` refer to the same canonical hot-update server endpoint.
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
    pub fn hot_update_url_matches(client_url: &str, server_url: &str) -> bool {
        hot_update_url_matches(client_url, server_url)
    }

    /// Returns `true` when `client_url` matches the emitting server identity advertised by `event`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Client configured hot-update base URL.
    /// - `&ReleaseActivatedEvent` - Incoming SSE release activation notification.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the client URL matches the server that emitted `event`.
    #[must_use]
    pub fn hot_update_url_matches_event(client_url: &str, event: &ReleaseActivatedEvent) -> bool {
        hot_update_url_matches_event(client_url, event)
    }

    /// Returns the optional preferred compatibility track name.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Preferred track if set.
    #[must_use]
    pub fn preferred_track_str(&self) -> Option<&str> {
        let Self {
            preferred_track, ..
        } = self;
        preferred_track.as_deref()
    }

    /// Returns the optional explicit HTTP forward proxy URL.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Client configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Forward proxy URL when configured.
    #[must_use]
    pub fn proxy_url_str(&self) -> Option<&str> {
        let Self { proxy_url, .. } = self;
        proxy_url.as_deref()
    }

    /// Returns the optional forward-proxy `Proxy-Authorization` credential string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Client configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Proxy credential string when configured.
    #[must_use]
    pub fn proxy_auth_str(&self) -> Option<&str> {
        let Self { proxy_auth, .. } = self;
        proxy_auth.as_deref()
    }

    /// Attaches an explicit HTTP forward proxy URL and optional credential string to this client configuration.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source client configuration.
    /// - `Option<String>` - Optional HTTP forward proxy URL (`http://proxy:port`).
    /// - `Option<String>` - Optional `Proxy-Authorization` credential string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated client configuration.
    #[must_use]
    pub fn with_proxy(mut self, proxy_url: Option<String>, proxy_auth: Option<String>) -> Self {
        let _: &mut Self = self.set_proxy_url(proxy_url);
        let _: &mut Self = self.set_proxy_auth(proxy_auth);
        self
    }

    /// Returns the optional persistent on-device cache directory path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Client configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Configured cache directory path when set.
    #[must_use]
    pub fn cache_dir_path(&self) -> Option<&Path> {
        let Self { cache_dir, .. } = self;
        cache_dir.as_deref()
    }

    /// Builds a `ClientNegotiation` descriptor from this client configuration.
    ///
    /// # Returns
    ///
    /// - `ClientNegotiation` - Protocol, ABI, delivery mode, and capability declaration.
    #[must_use]
    pub fn negotiation(&self) -> ClientNegotiation {
        let mut neg: ClientNegotiation = ClientNegotiation::new(
            DYNAMIC_PROTOCOL_VERSION_V1,
            self.get_host_abi(),
            self.get_delivery_mode(),
        );
        let _: &mut ClientNegotiation = neg.set_capabilities(self.get_capabilities().clone());
        if let Some(track) = self.preferred_track_str() {
            let _: &mut ClientNegotiation = neg.set_preferred_track(Some(track.to_string()));
        }
        neg
    }
}

/// Proxy accessor helpers on `HttpReleaseTransport`.
impl HttpReleaseTransport {
    /// Builds an `HttpReleaseTransport` inheriting base URL, timeout, forward proxy URL, and proxy credentials from `config`.
    ///
    /// # Arguments
    ///
    /// - `&UpdateClientConfig` - Source update client configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Proxy-configured HTTP release transport.
    #[must_use]
    pub fn from_client_config(config: &UpdateClientConfig) -> Self {
        let mut transport: Self =
            Self::new(config.get_base_url().clone(), config.get_http_timeout_ms());
        if let Some(proxy) = config.proxy_url_str() {
            let _: &mut Self = transport.set_proxy_url(Some(proxy.to_string()));
        }
        if let Some(auth) = config.proxy_auth_str() {
            let _: &mut Self = transport.set_proxy_auth(Some(auth.to_string()));
        }
        transport
    }

    /// Returns the optional explicit HTTP forward proxy URL.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transport reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Forward proxy URL when configured.
    #[must_use]
    pub fn proxy_url_str(&self) -> Option<&str> {
        let Self { proxy_url, .. } = self;
        proxy_url.as_deref()
    }

    /// Returns the optional `Proxy-Authorization` credential string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transport reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Proxy credential string when configured.
    #[must_use]
    pub fn proxy_auth_str(&self) -> Option<&str> {
        let Self { proxy_auth, .. } = self;
        proxy_auth.as_deref()
    }
}

/// Real pure-std HTTP/1.1 manifest and range-resumable blob fetching on `HttpReleaseTransport`.
impl ReleaseTransport for HttpReleaseTransport {
    /// Fetches a signed `ReleaseManifest` from `/v1/projects/{project}/channels/{channel}/manifest`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    /// - `&ClientNegotiation` - Protocol, ABI, delivery mode, and track negotiation parameters.
    ///
    /// # Returns
    ///
    /// - `Result<ReleaseManifest, DynamicReleaseError>` - Deserialized manifest or typed error.
    fn fetch_manifest(
        &self,
        project: &str,
        channel: &str,
        negotiation: &ClientNegotiation,
    ) -> Result<ReleaseManifest, DynamicReleaseError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (is_https, authority, prefix): (bool, &str, &str) =
                parse_update_base_url(self.get_base_url())?;
            let base_prefix: String = if prefix.is_empty() {
                String::new()
            } else {
                format!("/{prefix}")
            };
            let mode_tok: &str = delivery_mode_query_token(negotiation.get_delivery_mode());
            let mut path: String = format!(
                "{base_prefix}/v1/projects/{project}/channels/{channel}/manifest?protocol={}&abi={}&mode={mode_tok}",
                negotiation.get_protocol_version(),
                negotiation.get_host_abi()
            );
            if let Some(track) = negotiation.preferred_track_str() {
                path.push_str(&format!("&track={track}"));
            }
            let (status, body): (u16, Vec<u8>) = http_get_once_with_proxy(
                is_https,
                authority,
                &path,
                &[],
                self.get_timeout_ms(),
                self.proxy_url_str(),
                self.proxy_auth_str(),
            )?;
            if status == 404 {
                return Err(DynamicReleaseError::RouteNotFound(format!(
                    "{project}/{channel}"
                )));
            }
            if status == 409 {
                let reason: String = String::from_utf8_lossy(&body).into_owned();
                return Err(DynamicReleaseError::ProtocolIncompatible(reason));
            }
            if status != 200 {
                return Err(DynamicReleaseError::NetworkError(format!(
                    "{ERR_HTTP_NON_OK}: HTTP {status}"
                )));
            }
            let text: &str = from_utf8(&body).map_err(|_| {
                DynamicReleaseError::StorageError(ERR_MANIFEST_SERIALIZE.to_string())
            })?;
            match from_str::<ReleaseManifest>(text) {
                Ok(parsed) => Ok(parsed),
                Err(err) => Err(DynamicReleaseError::StorageError(format!(
                    "{ERR_MANIFEST_SERIALIZE}: {err}"
                ))),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&str, &str, &ClientNegotiation) = (project, channel, negotiation);
            Err(DynamicReleaseError::NetworkError(
                ERR_WASM32_SYNC_HTTP.to_string(),
            ))
        }
    }

    /// Fetches immutable content-addressed blob bytes from `/v1/blobs/{sha256}` with optional byte-range resume.
    ///
    /// # Arguments
    ///
    /// - `&str` - Lowercase 64-character SHA-256 digest.
    /// - `u64` - Starting byte offset (`0` for full download).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, DynamicReleaseError>` - Downloaded bytes from `range_start` to EOF.
    fn fetch_blob(&self, sha256: &str, range_start: u64) -> Result<Vec<u8>, DynamicReleaseError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (is_https, authority, prefix): (bool, &str, &str) =
                parse_update_base_url(self.get_base_url())?;
            let base_prefix: String = if prefix.is_empty() {
                String::new()
            } else {
                format!("/{prefix}")
            };
            let path: String = format!("{base_prefix}/v1/blobs/{sha256}");
            let range_header: String = format!("bytes={range_start}-");
            let headers: Vec<(&str, &str)> = if range_start > 0 {
                vec![(HDR_RANGE, range_header.as_str())]
            } else {
                Vec::new()
            };
            let (status, body): (u16, Vec<u8>) = http_get_once_with_proxy(
                is_https,
                authority,
                &path,
                &headers,
                self.get_timeout_ms(),
                self.proxy_url_str(),
                self.proxy_auth_str(),
            )?;
            if status == 404 {
                return Err(DynamicReleaseError::BlobMissing(sha256.to_string()));
            }
            if status != 200 && status != 206 {
                return Err(DynamicReleaseError::NetworkError(format!(
                    "{ERR_HTTP_NON_OK}: HTTP {status}"
                )));
            }
            if range_start == 0
                && body.starts_with(OTA_GZIP_MAGIC)
                && !constant_time_eq(sha256_hex(&body).as_bytes(), sha256.as_bytes())
                && let Ok(inflated) = inflate_gzip(&body)
                && (sha256.is_empty()
                    || constant_time_eq(sha256_hex(&inflated).as_bytes(), sha256.as_bytes())
                    || inflated.starts_with(WASM_BINARY_MAGIC))
            {
                return Ok(inflated);
            }
            Ok(body)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&str, u64) = (sha256, range_start);
            Err(DynamicReleaseError::NetworkError(
                ERR_WASM32_SYNC_HTTP.to_string(),
            ))
        }
    }
}

/// Inspection helpers on `PreparedReleaseCandidate`.
impl PreparedReleaseCandidate {
    /// Returns `true` when this candidate was restored offline from the persistent on-device release cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for offline cache restores, `false` for live network preparations.
    #[must_use]
    pub fn is_restored_from_cache(&self) -> bool {
        self.get_prepared_on_thread() == UPDATE_CACHE_RESTORE_SOURCE
    }
}

/// Atomic release-candidate application and live hot-update worker orchestration on `DynamicUpdateHub`.
impl DynamicUpdateHub {
    /// Atomically applies all declarative and WASM page/component artifacts from a verified `PreparedReleaseCandidate` using default sandbox limits.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target live dynamic update hub.
    /// - `&PreparedReleaseCandidate` - Verified, pre-warmed release candidate from `UpdateWorkerHandle`.
    ///
    /// # Returns
    ///
    /// - `Result<usize, DynamicReleaseError>` - Number of pages and component slots atomically swapped.
    pub fn apply_prepared_release(
        &self,
        candidate: &PreparedReleaseCandidate,
    ) -> Result<usize, DynamicReleaseError> {
        self.apply_prepared_release_with_sandbox(candidate, &WasmSandboxConfig::default())
    }

    /// Binds a shared `GuestHotSwapManager` to this `DynamicUpdateHub` so proxy/server ABI v2 Full-App `.wasm` releases use the exact same hot-swap engine and version history as GitHub Releases.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `Rc<RefCell<GuestHotSwapManager>>` - Shared Full-App Dynamic WASM hot-swap manager.
    pub fn bind_guest_hot_swap(&self, manager: Rc<RefCell<GuestHotSwapManager>>) {
        let Self { inner, .. } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            guard.guest_hot_swap = Some(manager);
        }
    }

    /// Returns the currently bound `GuestHotSwapManager`, if unified Full-App WASM hot-swap is enabled on this hub.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rc<RefCell<GuestHotSwapManager>>>` - Bound hot-swap manager handle.
    #[must_use]
    pub fn guest_hot_swap(&self) -> Option<Rc<RefCell<GuestHotSwapManager>>> {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, DynamicHubState>| guard.guest_hot_swap.clone())
    }

    /// Atomically applies a verified, pre-warmed `PreparedReleaseCandidate` using explicit `sandbox_config` limits.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target live dynamic update hub.
    /// - `&PreparedReleaseCandidate` - Verified, pre-warmed release candidate.
    /// - `&WasmSandboxConfig` - Sandbox fuel and memory limits applied to warmed WASM modules.
    ///
    /// # Returns
    ///
    /// - `Result<usize, DynamicReleaseError>` - Number of pages, component slots, or full-app guest modules atomically staged/swapped.
    pub fn apply_prepared_release_with_sandbox(
        &self,
        candidate: &PreparedReleaseCandidate,
        sandbox_config: &WasmSandboxConfig,
    ) -> Result<usize, DynamicReleaseError> {
        let manifest: &ReleaseManifest = candidate.get_manifest();
        let seq: u64 = manifest.get_release_seq().max(1);
        let guest_app_candidate: Option<(String, Arc<Vec<u8>>)> = manifest
            .get_routes()
            .values()
            .find_map(|route_manifest: &RouteManifest| {
                let entry_key: &str = route_manifest.get_entry_module().as_str();
                match candidate.get_warmed_artifacts().get(entry_key) {
                    Some(WarmedArtifact::GuestApp(bytes)) => {
                        Some((entry_key.to_string(), Arc::clone(bytes)))
                    }
                    _ => None,
                }
            })
            .or_else(|| {
                candidate.get_warmed_artifacts().iter().find_map(
                    |(key, warmed): (&String, &WarmedArtifact)| match warmed {
                        WarmedArtifact::GuestApp(bytes) => Some((key.clone(), Arc::clone(bytes))),
                        _ => None,
                    },
                )
            });
        if let Some((art_key, guest_bytes)) = guest_app_candidate
            && let Some(mgr_rc) = self.guest_hot_swap()
        {
            let art_ver: String = manifest
                .get_artifacts()
                .get(&art_key)
                .map(|art: &BlobArtifact| art.get_version().trim().to_string())
                .filter(|v: &String| !v.is_empty() && v.contains('.'))
                .unwrap_or_else(|| format!("0.0.{seq}"));
            let sha256: String = manifest
                .get_artifacts()
                .get(&art_key)
                .map(|art: &BlobArtifact| art.get_sha256().clone())
                .filter(|h: &String| !h.is_empty())
                .unwrap_or_else(|| sha256_hex(guest_bytes.as_slice()));
            let server_url: String = self.hot_update_status().get_server_url().clone();
            let mut mgr: RefMut<'_, GuestHotSwapManager> = mgr_rc
                .try_borrow_mut()
                .map_err(|_| DynamicReleaseError::StorageError(ERR_GUEST_MGR_BUSY.to_string()))?;
            let sig_opt: Option<String> = mgr
                .verify_manifest_and_sign_blob(manifest, guest_bytes.as_slice())
                .map_err(|err: GuestRuntimeError| {
                    if matches!(err, GuestRuntimeError::InvalidSignature) {
                        DynamicReleaseError::InvalidSignature(err.to_string())
                    } else {
                        DynamicReleaseError::StorageError(err.to_string())
                    }
                })?;
            match mgr.stage_wasm_bytes_async_with_source(
                guest_bytes.as_ref().clone(),
                art_ver,
                Some(sha256),
                sig_opt,
                GUEST_SOURCE_PROXY.to_string(),
                server_url,
            ) {
                Ok(()) => return Ok(1),
                Err(GuestRuntimeError::AlreadyStaging) => {
                    drop(mgr);
                    let Self {
                        inner,
                        hot_update_attention,
                        ..
                    } = self;
                    if let Ok(mut guard) = inner.try_borrow_mut() {
                        guard.deferred_hot_candidate = Some(candidate.clone());
                    }
                    hot_update_attention.store(true, Ordering::Release);
                    notify_frame_needed();
                    return Ok(0);
                }
                Err(err) => return Err(DynamicReleaseError::StorageError(err.to_string())),
            }
        }
        let mut pages: Vec<DynamicPageUpdate> = Vec::new();
        let mut components: Vec<DynamicComponentUpdate> = Vec::new();
        let mut seen_pages: HashSet<String> = HashSet::new();
        let mut seen_slots: HashSet<String> = HashSet::new();
        for (route_path, route_manifest) in manifest.get_routes().iter() {
            let entry_key: &str = route_manifest.get_entry_module().as_str();
            if let Some(warmed) = candidate.get_warmed_artifacts().get(entry_key) {
                match warmed {
                    WarmedArtifact::Declarative(spec) => {
                        if seen_pages.insert(route_path.clone()) {
                            let mut page_upd: DynamicPageUpdate = DynamicPageUpdate::new(
                                route_path.clone(),
                                format!("{} v{seq}", route_manifest.get_entry_module()),
                                seq,
                                spec.clone(),
                            );
                            let _: &mut DynamicPageUpdate = page_upd.set_allow_downgrade(true);
                            pages.push(page_upd);
                        }
                    }
                    WarmedArtifact::Wasm(parsed) => {
                        let entry: &str = manifest
                            .get_artifacts()
                            .get(entry_key)
                            .map(|art: &BlobArtifact| {
                                if art.get_entrypoint().is_empty() {
                                    WASM_EXPORT_RENDER
                                } else {
                                    art.get_entrypoint().as_str()
                                }
                            })
                            .unwrap_or(WASM_EXPORT_RENDER);
                        let exec_out: WasmExecutionOutput =
                            execute_wasm_export(parsed, entry, &[0], sandbox_config).map_err(
                                |err: WasmDynamicError| {
                                    DynamicReleaseError::StorageError(err.to_string())
                                },
                            )?;
                        if let Some(emitted_bundle) = exec_out.emitted_bundle() {
                            for raw_page in emitted_bundle.get_pages().iter() {
                                if seen_pages.insert(raw_page.get_route().clone()) {
                                    let mut page_upd: DynamicPageUpdate = raw_page.clone();
                                    let _: &mut DynamicPageUpdate =
                                        page_upd.set_version(seq).set_allow_downgrade(true);
                                    page_upd.sign();
                                    pages.push(page_upd);
                                }
                            }
                            for raw_comp in emitted_bundle.get_components().iter() {
                                if seen_slots.insert(raw_comp.get_id().clone()) {
                                    let mut comp_upd: DynamicComponentUpdate = raw_comp.clone();
                                    let _: &mut DynamicComponentUpdate =
                                        comp_upd.set_version(seq).set_allow_downgrade(true);
                                    comp_upd.sign();
                                    components.push(comp_upd);
                                }
                            }
                        } else if let Some(spec) = exec_out.emitted_spec() {
                            if seen_pages.insert(route_path.clone()) {
                                let mut page_upd: DynamicPageUpdate = DynamicPageUpdate::new(
                                    route_path.clone(),
                                    format!("{} v{seq}", route_manifest.get_entry_module()),
                                    seq,
                                    spec.clone(),
                                );
                                let _: &mut DynamicPageUpdate = page_upd.set_allow_downgrade(true);
                                pages.push(page_upd);
                            }
                        } else {
                            return Err(DynamicReleaseError::StorageError(
                                ERR_WASM_EMIT_EMPTY.to_string(),
                            ));
                        }
                    }
                    WarmedArtifact::GuestApp(_) | WarmedArtifact::Asset(_) => {}
                }
            }
            for (slot_key, art_key) in route_manifest.get_slot_bindings().iter() {
                if !seen_slots.insert(slot_key.clone()) {
                    continue;
                }
                if let Some(warmed) = candidate.get_warmed_artifacts().get(art_key) {
                    match warmed {
                        WarmedArtifact::Declarative(spec) => {
                            let mut comp_upd: DynamicComponentUpdate =
                                DynamicComponentUpdate::new(slot_key.clone(), seq, spec.clone());
                            let _: &mut DynamicComponentUpdate = comp_upd.set_allow_downgrade(true);
                            components.push(comp_upd);
                        }
                        WarmedArtifact::Wasm(parsed) => {
                            let entry: &str = manifest
                                .get_artifacts()
                                .get(art_key)
                                .map(|art: &BlobArtifact| {
                                    if art.get_entrypoint().is_empty() {
                                        WASM_EXPORT_RENDER
                                    } else {
                                        art.get_entrypoint().as_str()
                                    }
                                })
                                .unwrap_or(WASM_EXPORT_RENDER);
                            let exec_out: WasmExecutionOutput =
                                execute_wasm_export(parsed, entry, &[0], sandbox_config).map_err(
                                    |err: WasmDynamicError| {
                                        DynamicReleaseError::StorageError(err.to_string())
                                    },
                                )?;
                            if let Some(spec) = exec_out.emitted_spec() {
                                let mut comp_upd: DynamicComponentUpdate =
                                    DynamicComponentUpdate::new(
                                        slot_key.clone(),
                                        seq,
                                        spec.clone(),
                                    );
                                let _: &mut DynamicComponentUpdate =
                                    comp_upd.set_allow_downgrade(true);
                                components.push(comp_upd);
                            } else if let Some(emitted_bundle) = exec_out.emitted_bundle() {
                                for raw_comp in emitted_bundle.get_components().iter() {
                                    let mut comp_upd: DynamicComponentUpdate = raw_comp.clone();
                                    let _: &mut DynamicComponentUpdate =
                                        comp_upd.set_version(seq).set_allow_downgrade(true);
                                    comp_upd.sign();
                                    components.push(comp_upd);
                                }
                                for raw_page in emitted_bundle.get_pages().iter() {
                                    if seen_pages.insert(raw_page.get_route().clone()) {
                                        let mut page_upd: DynamicPageUpdate = raw_page.clone();
                                        let _: &mut DynamicPageUpdate =
                                            page_upd.set_version(seq).set_allow_downgrade(true);
                                        page_upd.sign();
                                        pages.push(page_upd);
                                    }
                                }
                            } else {
                                return Err(DynamicReleaseError::StorageError(
                                    ERR_WASM_EMIT_EMPTY.to_string(),
                                ));
                            }
                        }
                        WarmedArtifact::GuestApp(_) | WarmedArtifact::Asset(_) => {}
                    }
                }
            }
        }
        let applied_count: usize = pages.len() + components.len();
        if applied_count == 0 {
            return Ok(0);
        }
        let mut bundle: DynamicUpdateBundle =
            DynamicUpdateBundle::new(format!("{}-{seq}", manifest.get_channel()), seq);
        let _: &mut DynamicUpdateBundle = bundle.set_components(components).set_pages(pages);
        let _: DynamicTelemetry =
            self.apply_bundle(bundle)
                .map_err(|err: DynamicUpdateError| {
                    DynamicReleaseError::StorageError(err.to_string())
                })?;
        Ok(applied_count)
    }

    /// Drains the newest verified release candidate from `worker` without blocking and atomically applies it into `DynamicUpdateHub`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target live dynamic update hub.
    /// - `&UpdateWorkerHandle` - Active background hot-update worker handle.
    ///
    /// # Returns
    ///
    /// - `Result<Option<PreparedReleaseCandidate>, DynamicReleaseError>` - Applied candidate when a new release was ready, or `None`.
    pub fn sync_from_worker(
        &self,
        worker: &UpdateWorkerHandle,
    ) -> Result<Option<PreparedReleaseCandidate>, DynamicReleaseError> {
        let Some(candidate) = worker.try_take_ready_candidate() else {
            return Ok(None);
        };
        let _: usize = self.apply_prepared_release(&candidate)?;
        Ok(Some(candidate))
    }

    /// Returns `true` when the lock-free hot-update attention flag indicates a queued candidate or state change.
    ///
    /// Executes as a single `AtomicBool::load` with zero `RefCell` borrows, zero mutex locks, and zero allocations.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when `poll_hot_updates_at_safe_boundary` has work to drain.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub fn needs_hot_update_poll(&self) -> bool {
        let Self {
            hot_update_attention,
            ..
        } = self;
        hot_update_attention.load(Ordering::Acquire)
    }

    /// Returns the latest `HotUpdateLiveStatus` snapshot tracking live OTA connection state, release sequence, and diagnostics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `HotUpdateLiveStatus` - Cloned live hot-update status snapshot.
    #[must_use]
    pub fn hot_update_status(&self) -> HotUpdateLiveStatus {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|guard: Ref<'_, DynamicHubState>| guard.hot_update_status.clone())
            .unwrap_or_default()
    }

    /// Replaces the published `HotUpdateLiveStatus` snapshot (used by both native worker polling and `wasm32` browser `EventSource` transport).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `HotUpdateLiveStatus` - Updated live status snapshot.
    pub fn update_hot_update_status(&self, status: HotUpdateLiveStatus) {
        let is_connected: bool = status.get_connected();
        let changed: Option<HotUpdateLiveStatus> = {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                guard.hot_update_connected = is_connected;
                if guard.hot_update_status == status {
                    None
                } else {
                    guard.hot_update_status = status.clone();
                    Some(status)
                }
            } else {
                None
            }
        };
        if let Some(updated) = changed {
            let changes: [DynamicHubChange; 1] = [DynamicHubChange::HotUpdateStatus(updated)];
            self.notify_changes(&changes);
        }
    }

    /// Returns `true` when a live background worker or browser `EventSource` hot-update session is currently connected.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether live hot updates are connected.
    #[must_use]
    pub fn is_hot_updates_connected(&self) -> bool {
        let Self { inner, .. } = self;
        if let Ok(guard) = inner.try_borrow() {
            return guard.hot_update_connected || guard.hot_update_worker.is_some();
        }
        false
    }

    /// Stores or clears an in-flight asynchronous proxy `GuestApp` staging record on this hub's extension map.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `Option<(PreparedReleaseCandidate, u64, u64)>` - Pending `(candidate, start_swap_generation, start_error_seq)` tuple, or `None` to clear.
    fn set_pending_proxy_guest_stage(&self, pending: Option<(PreparedReleaseCandidate, u64, u64)>) {
        let Self { extensions, .. } = self;
        if let Ok(mut map) = extensions.try_borrow_mut() {
            let key: TypeId = TypeId::of::<(PreparedReleaseCandidate, u64, u64)>();
            if let Some(entry) = pending {
                let slot: Rc<(PreparedReleaseCandidate, u64, u64)> = Rc::new(entry);
                let _: Option<Rc<dyn Any>> = map.insert(key, slot);
            } else {
                let _: Option<Rc<dyn Any>> = map.remove(&key);
            }
        }
    }

    /// Returns `true` when an asynchronous proxy `GuestApp` staging/commit is still awaiting reconciliation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a pending proxy guest stage exists.
    #[must_use]
    fn has_pending_proxy_guest_stage(&self) -> bool {
        let Self { extensions, .. } = self;
        extensions
            .try_borrow()
            .map(|map: Ref<'_, HashMap<TypeId, Rc<dyn Any>>>| {
                map.contains_key(&TypeId::of::<(PreparedReleaseCandidate, u64, u64)>())
            })
            .unwrap_or(false)
    }

    /// Reconciles any previously staged proxy `GuestApp` candidate against `GuestHotSwapManager` once staging and commit settle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `bool` - Current worker SSE live flag.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a settled guest stage updated `HotUpdateLiveStatus` on this poll.
    fn reconcile_pending_proxy_guest_stage(&self, worker_live: bool) -> bool {
        let Self {
            inner,
            extensions,
            hot_update_attention,
            ..
        } = self;
        let key: TypeId = TypeId::of::<(PreparedReleaseCandidate, u64, u64)>();
        let entry_rc: Option<Rc<(PreparedReleaseCandidate, u64, u64)>> = extensions
            .try_borrow()
            .ok()
            .and_then(|map: Ref<'_, HashMap<TypeId, Rc<dyn Any>>>| map.get(&key).cloned())
            .and_then(|any_rc: Rc<dyn Any>| {
                any_rc
                    .downcast::<(PreparedReleaseCandidate, u64, u64)>()
                    .ok()
            });
        let Some(entry) = entry_rc else {
            return false;
        };
        let Some(mgr_rc) = self.guest_hot_swap() else {
            self.set_pending_proxy_guest_stage(None);
            return false;
        };
        let target_sha: String = Self::guest_app_candidate_sha256(&entry.0).unwrap_or_default();
        let start_swap_gen: u64 = entry.1;
        let start_err_seq: u64 = entry.2;
        let (still_in_flight, committed_ok, err_opt): (bool, bool, Option<String>) =
            if let Ok(mgr) = mgr_rc.try_borrow() {
                if mgr.is_staging() || mgr.has_staged_ready() {
                    (true, false, None)
                } else if !target_sha.is_empty()
                    && mgr.active_sha256() == target_sha
                    && (mgr.swap_generation() > start_swap_gen || mgr.last_error().is_none())
                {
                    (false, true, None)
                } else {
                    let err: Option<String> = mgr.last_error().and_then(|msg: &str| {
                        if mgr.error_seq() > start_err_seq || !msg.is_empty() {
                            Some(msg.to_string())
                        } else {
                            None
                        }
                    });
                    (false, false, err)
                }
            } else {
                (true, false, None)
            };
        if still_in_flight {
            hot_update_attention.store(true, Ordering::Release);
            return false;
        }
        self.set_pending_proxy_guest_stage(None);
        if committed_ok {
            let cache_dir: Option<PathBuf> = inner
                .try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, DynamicHubState>| guard.hot_update_cache_dir.clone());
            #[cfg(not(target_arch = "wasm32"))]
            let persist_err: String = if let Some(dir) = cache_dir.as_deref() {
                match persist_active_manifest(dir, entry.0.get_manifest()) {
                    Ok(()) => String::new(),
                    Err(err) => err.to_string(),
                }
            } else {
                String::new()
            };
            #[cfg(target_arch = "wasm32")]
            let persist_err: String = {
                let _: &Option<PathBuf> = &cache_dir;
                String::new()
            };
            let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
            let next_applied: u64 = next_status.get_applied_count().saturating_add(1);
            let _: &mut HotUpdateLiveStatus = next_status
                .set_sse_live(worker_live)
                .set_active_release_seq(entry.0.get_manifest().get_release_seq())
                .set_active_manifest_sha256(entry.0.get_manifest_sha256().clone())
                .set_applied_count(next_applied)
                .set_restored_from_cache(entry.0.is_restored_from_cache())
                .set_pending_safe_boundary(false)
                .set_last_error(persist_err);
            self.update_hot_update_status(next_status);
            return true;
        }
        let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
        let _: &mut HotUpdateLiveStatus = next_status
            .set_sse_live(worker_live)
            .set_pending_safe_boundary(false);
        if let Some(err_msg) = err_opt {
            let _: &mut HotUpdateLiveStatus = next_status.set_last_error(err_msg);
        }
        self.update_hot_update_status(next_status);
        true
    }

    /// Extracts the verified SHA-256 digest of a `GuestApp` artifact from `candidate`, if present.
    ///
    /// # Arguments
    ///
    /// - `&PreparedReleaseCandidate` - Prepared release candidate to inspect.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Target lowercase SHA-256 hex digest when `candidate` carries a `GuestApp` artifact.
    #[must_use]
    fn guest_app_candidate_sha256(candidate: &PreparedReleaseCandidate) -> Option<String> {
        let manifest: &ReleaseManifest = candidate.get_manifest();
        let pair: (String, Arc<Vec<u8>>) = manifest
            .get_routes()
            .values()
            .find_map(|route_manifest: &RouteManifest| {
                let entry_key: &str = route_manifest.get_entry_module().as_str();
                match candidate.get_warmed_artifacts().get(entry_key) {
                    Some(WarmedArtifact::GuestApp(bytes)) => {
                        Some((entry_key.to_string(), Arc::clone(bytes)))
                    }
                    _ => None,
                }
            })
            .or_else(|| {
                candidate.get_warmed_artifacts().iter().find_map(
                    |(key, warmed): (&String, &WarmedArtifact)| match warmed {
                        WarmedArtifact::GuestApp(bytes) => Some((key.clone(), Arc::clone(bytes))),
                        _ => None,
                    },
                )
            })?;
        let sha256: String = manifest
            .get_artifacts()
            .get(&pair.0)
            .map(|art: &BlobArtifact| art.get_sha256().clone())
            .filter(|h: &String| !h.is_empty())
            .unwrap_or_else(|| sha256_hex(pair.1.as_slice()));
        Some(sha256)
    }

    /// Returns `true` when a prepared or safe-boundary-deferred hot-update candidate is waiting to be applied.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether at least one verified candidate is queued.
    #[must_use]
    pub fn has_pending_hot_update(&self) -> bool {
        if self.needs_hot_update_poll() || self.has_pending_proxy_guest_stage() {
            return true;
        }
        let Self { inner, .. } = self;
        if let Ok(guard) = inner.try_borrow() {
            if guard.deferred_hot_candidate.is_some() {
                return true;
            }
            if let Some(worker) = guard.hot_update_worker.as_ref() {
                return worker.pending_candidate_count() > 0;
            }
        }
        false
    }

    /// Restores and atomically applies any verified cached release persisted under `config.cache_dir` (offline cold-start recovery).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target live dynamic update hub.
    /// - `&UpdateClientConfig` - Client verification key, ABI, delivery mode, and `cache_dir`.
    ///
    /// # Returns
    ///
    /// - `Result<Option<PreparedReleaseCandidate>, DynamicReleaseError>` - Applied cached release when present, or `None`.
    pub fn restore_cached_hot_updates(
        &self,
        config: &UpdateClientConfig,
    ) -> Result<Option<PreparedReleaseCandidate>, DynamicReleaseError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(restored) = load_persisted_release_with_blobs(config) else {
                return Ok(None);
            };
            let candidate: PreparedReleaseCandidate = restored.candidate;
            let guest_stage_probe: Option<(u64, u64)> =
                Self::guest_app_candidate_sha256(&candidate).and_then(|_: String| {
                    self.guest_hot_swap()
                        .map(|mgr_rc: Rc<RefCell<GuestHotSwapManager>>| {
                            mgr_rc
                                .try_borrow()
                                .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                                    (mgr.swap_generation(), mgr.error_seq())
                                })
                                .unwrap_or((0, 0))
                        })
                });
            let _: usize =
                self.apply_prepared_release_with_sandbox(&candidate, &config.get_sandbox_config())?;
            if let Some((start_swap_gen, start_err_seq)) = guest_stage_probe {
                self.set_pending_proxy_guest_stage(Some((
                    candidate.clone(),
                    start_swap_gen,
                    start_err_seq,
                )));
                let Self {
                    hot_update_attention,
                    ..
                } = self;
                hot_update_attention.store(true, Ordering::Release);
                let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
                let _: &mut HotUpdateLiveStatus = next_status.set_pending_safe_boundary(true);
                self.update_hot_update_status(next_status);
                return Ok(Some(candidate));
            }
            let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
            let next_applied: u64 = next_status.get_applied_count().saturating_add(1);
            let _: &mut HotUpdateLiveStatus = next_status
                .set_active_release_seq(candidate.get_manifest().get_release_seq())
                .set_active_manifest_sha256(candidate.get_manifest_sha256().clone())
                .set_applied_count(next_applied)
                .set_restored_from_cache(true)
                .set_pending_safe_boundary(false)
                .set_last_error(String::new());
            self.update_hot_update_status(next_status);
            Ok(Some(candidate))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &UpdateClientConfig = config;
            Ok(None)
        }
    }

    /// Starts (or reconnects) the hub-managed background `UpdateWorker` so `App::step_frame()` automatically applies incoming verified OTA releases.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `UpdateClientConfig` - Server, proxy, verification key, delivery mode, sandbox, and cache settings.
    ///
    /// # Returns
    ///
    /// - `Result<(), DynamicReleaseError>` - `Ok(())` when the background worker started cleanly.
    pub fn connect_hot_updates(
        &self,
        mut config: UpdateClientConfig,
    ) -> Result<(), DynamicReleaseError> {
        if self.guest_hot_swap().is_some()
            && config.get_delivery_mode() == DeliveryChannelMode::WasmComponent
            && config.get_host_abi() < GUEST_APP_ABI_VERSION
        {
            let next_max: u64 = config
                .get_max_artifact_bytes()
                .max(GUEST_DEFAULT_MAX_WASM_BYTES as u64);
            let _: &mut UpdateClientConfig = config
                .set_host_abi(GUEST_APP_ABI_VERSION)
                .set_max_artifact_bytes(next_max);
            let default_v1_track: String =
                default_track_for(DYNAMIC_HOST_ABI_V1, DeliveryChannelMode::WasmComponent);
            if config.preferred_track_str() == Some(default_v1_track.as_str()) {
                let next_track: String =
                    default_track_for(GUEST_APP_ABI_VERSION, DeliveryChannelMode::WasmComponent);
                let _: &mut UpdateClientConfig = config.set_preferred_track(Some(next_track));
            }
        }
        let server_url: String = config.get_base_url().clone();
        let proxy_url: String = config.proxy_url_str().unwrap_or("").to_string();
        let channel: String = config.get_channel().clone();
        let cache_dir: Option<PathBuf> = config.cache_dir_path().map(Path::to_path_buf);
        let sandbox: WasmSandboxConfig = config.get_sandbox_config();
        let Self {
            inner,
            hot_update_attention,
            ..
        } = self;
        let handle: UpdateWorkerHandle = start_updates_with_attention(
            config,
            Arc::new(DefaultStateMigrator::default()),
            None,
            Arc::clone(hot_update_attention),
        )?;
        let mut next_status: HotUpdateLiveStatus = {
            let Ok(mut guard) = inner.try_borrow_mut() else {
                return Ok(());
            };
            if let Some(mut prev) = guard.hot_update_worker.take() {
                prev.stop();
            }
            guard.hot_update_worker = Some(handle);
            guard.hot_update_cache_dir = cache_dir;
            guard.hot_update_sandbox = sandbox;
            guard.deferred_hot_candidate = None;
            guard.hot_update_connected = true;
            guard.hot_update_status.clone()
        };
        self.set_pending_proxy_guest_stage(None);
        let _: &mut HotUpdateLiveStatus = next_status
            .set_connected(true)
            .set_sse_live(false)
            .set_server_url(server_url)
            .set_proxy_url(proxy_url)
            .set_channel(channel)
            .set_pending_safe_boundary(false)
            .set_last_error(String::new());
        self.update_hot_update_status(next_status);
        notify_frame_needed();
        Ok(())
    }

    /// Stops any active hub-managed hot-update worker and clears deferred candidates cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    pub fn disconnect_hot_updates(&self) {
        let Self {
            inner,
            hot_update_attention,
            ..
        } = self;
        hot_update_attention.store(false, Ordering::Release);
        let mut next_status: HotUpdateLiveStatus = {
            if let Ok(mut guard) = inner.try_borrow_mut() {
                if let Some(mut prev) = guard.hot_update_worker.take() {
                    prev.stop();
                }
                guard.deferred_hot_candidate = None;
                guard.hot_update_connected = false;
                guard.hot_update_status.clone()
            } else {
                return;
            }
        };
        self.set_pending_proxy_guest_stage(None);
        let _: &mut HotUpdateLiveStatus = next_status
            .set_connected(false)
            .set_sse_live(false)
            .set_pending_safe_boundary(false);
        self.update_hot_update_status(next_status);
    }

    /// Requests an immediate manifest reconciliation on the hub-managed background hot-update worker.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active worker received the reconcile request.
    pub fn request_hot_update_reconcile(&self) -> bool {
        let Self { inner, .. } = self;
        if let Ok(guard) = inner.try_borrow()
            && let Some(worker) = guard.hot_update_worker.as_ref()
        {
            worker.request_reconcile();
            return true;
        }
        false
    }

    /// Non-blockingly drains the hub-managed hot-update mailbox (or a previously deferred candidate) and applies it atomically when `boundary` is safe.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&InteractionSafePoint` - Current frame-boundary safety probe.
    ///
    /// # Returns
    ///
    /// - `Result<Option<PreparedReleaseCandidate>, DynamicReleaseError>` - Applied candidate when swapped on this frame, or `None` when idle/deferred.
    pub fn poll_hot_updates_at_safe_boundary(
        &self,
        boundary: &InteractionSafePoint,
    ) -> Result<Option<PreparedReleaseCandidate>, DynamicReleaseError> {
        let Self {
            inner,
            hot_update_attention,
            ..
        } = self;
        let _: bool = hot_update_attention.swap(false, Ordering::AcqRel);
        let (candidate_opt, sandbox, cache_dir, worker_err, worker_live): (
            Option<PreparedReleaseCandidate>,
            WasmSandboxConfig,
            Option<PathBuf>,
            Option<String>,
            bool,
        ) = {
            let Ok(mut guard) = inner.try_borrow_mut() else {
                hot_update_attention.store(true, Ordering::Release);
                return Ok(None);
            };
            let fresh: Option<PreparedReleaseCandidate> = guard
                .hot_update_worker
                .as_ref()
                .and_then(UpdateWorkerHandle::try_take_ready_candidate);
            let err_msg: Option<String> = guard
                .hot_update_worker
                .as_ref()
                .and_then(UpdateWorkerHandle::last_error)
                .map(|err: DynamicReleaseError| err.to_string());
            let sse_is_live: bool = guard
                .hot_update_worker
                .as_ref()
                .is_some_and(UpdateWorkerHandle::is_sse_live);
            let next_cand: Option<PreparedReleaseCandidate> = match fresh {
                Some(cand) => Some(cand),
                None => guard.deferred_hot_candidate.take(),
            };
            if let Some(cand) = next_cand {
                let has_guest_app: bool = cand
                    .get_warmed_artifacts()
                    .values()
                    .any(|warmed: &WarmedArtifact| matches!(warmed, WarmedArtifact::GuestApp(_)));
                let guest_busy: bool = has_guest_app
                    && guard.guest_hot_swap.as_ref().is_some_and(
                        |mgr_rc: &Rc<RefCell<GuestHotSwapManager>>| {
                            mgr_rc
                                .try_borrow()
                                .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                                    mgr.is_staging() || mgr.has_staged_ready()
                                })
                                .unwrap_or(true)
                        },
                    );
                if !boundary.is_safe_to_swap() || guest_busy {
                    guard.deferred_hot_candidate = Some(cand);
                    let mut st: HotUpdateLiveStatus = guard.hot_update_status.clone();
                    drop(guard);
                    hot_update_attention.store(true, Ordering::Release);
                    let _: &mut HotUpdateLiveStatus =
                        st.set_sse_live(sse_is_live).set_pending_safe_boundary(true);
                    self.update_hot_update_status(st);
                    notify_frame_needed();
                    return Ok(None);
                }
                (
                    Some(cand),
                    guard.hot_update_sandbox,
                    guard.hot_update_cache_dir.clone(),
                    err_msg,
                    sse_is_live,
                )
            } else {
                (
                    None,
                    guard.hot_update_sandbox,
                    guard.hot_update_cache_dir.clone(),
                    err_msg,
                    sse_is_live,
                )
            }
        };
        let Some(candidate) = candidate_opt else {
            let settled_guest: bool = self.reconcile_pending_proxy_guest_stage(worker_live);
            if settled_guest {
                return Ok(None);
            }
            let has_worker: bool = inner
                .try_borrow()
                .map(|guard: Ref<'_, DynamicHubState>| guard.hot_update_worker.is_some())
                .unwrap_or(false);
            let cur_status: HotUpdateLiveStatus = self.hot_update_status();
            let desired_err: String = if has_worker {
                worker_err.unwrap_or_default()
            } else {
                worker_err.unwrap_or_else(|| cur_status.get_last_error().clone())
            };
            if cur_status.get_last_error() != &desired_err
                || cur_status.get_sse_live() != worker_live
            {
                let mut next_status: HotUpdateLiveStatus = cur_status;
                let _: &mut HotUpdateLiveStatus = next_status
                    .set_sse_live(worker_live)
                    .set_last_error(desired_err);
                self.update_hot_update_status(next_status);
            }
            return Ok(None);
        };
        let _: bool = self.reconcile_pending_proxy_guest_stage(worker_live);
        let guest_stage_probe: Option<(u64, u64)> = Self::guest_app_candidate_sha256(&candidate)
            .and_then(|_: String| {
                self.guest_hot_swap()
                    .map(|mgr_rc: Rc<RefCell<GuestHotSwapManager>>| {
                        mgr_rc
                            .try_borrow()
                            .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                                (mgr.swap_generation(), mgr.error_seq())
                            })
                            .unwrap_or((0, 0))
                    })
            });
        match self.apply_prepared_release_with_sandbox(&candidate, &sandbox) {
            Ok(0) => {
                let is_deferred: bool = inner
                    .try_borrow()
                    .map(|guard: Ref<'_, DynamicHubState>| guard.deferred_hot_candidate.is_some())
                    .unwrap_or(false);
                if is_deferred {
                    let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
                    let _: &mut HotUpdateLiveStatus = next_status
                        .set_sse_live(worker_live)
                        .set_pending_safe_boundary(true);
                    self.update_hot_update_status(next_status);
                    return Ok(None);
                }
                Ok(Some(candidate))
            }
            Ok(_) => {
                if let Some((start_swap_gen, start_err_seq)) = guest_stage_probe {
                    self.set_pending_proxy_guest_stage(Some((
                        candidate.clone(),
                        start_swap_gen,
                        start_err_seq,
                    )));
                    hot_update_attention.store(true, Ordering::Release);
                    let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
                    let _: &mut HotUpdateLiveStatus = next_status
                        .set_sse_live(worker_live)
                        .set_pending_safe_boundary(true);
                    self.update_hot_update_status(next_status);
                    return Ok(Some(candidate));
                }
                #[cfg(not(target_arch = "wasm32"))]
                let persist_err: String = if let Some(dir) = cache_dir.as_deref() {
                    match persist_active_manifest(dir, candidate.get_manifest()) {
                        Ok(()) => String::new(),
                        Err(err) => err.to_string(),
                    }
                } else {
                    String::new()
                };
                #[cfg(target_arch = "wasm32")]
                let persist_err: String = {
                    let _: &Option<PathBuf> = &cache_dir;
                    String::new()
                };
                let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
                let next_applied: u64 = next_status.get_applied_count().saturating_add(1);
                let _: &mut HotUpdateLiveStatus = next_status
                    .set_sse_live(worker_live)
                    .set_active_release_seq(candidate.get_manifest().get_release_seq())
                    .set_active_manifest_sha256(candidate.get_manifest_sha256().clone())
                    .set_applied_count(next_applied)
                    .set_restored_from_cache(candidate.is_restored_from_cache())
                    .set_pending_safe_boundary(false)
                    .set_last_error(persist_err);
                self.update_hot_update_status(next_status);
                Ok(Some(candidate))
            }
            Err(err) => {
                let mut next_status: HotUpdateLiveStatus = self.hot_update_status();
                let _: &mut HotUpdateLiveStatus = next_status
                    .set_sse_live(worker_live)
                    .set_pending_safe_boundary(false)
                    .set_last_error(err.to_string());
                self.update_hot_update_status(next_status);
                Err(err)
            }
        }
    }
}

/// Bounded non-blocking mailbox operations on `CandidateMailbox`.
impl CandidateMailbox {
    /// Creates a bounded `CandidateMailbox` rejecting any candidate older than or equal to `initial_seq`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of buffered prepared candidates.
    /// - `u64` - Initial active release sequence baseline.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized mailbox.
    #[must_use]
    pub fn new(capacity: usize, initial_seq: u64) -> Self {
        let inner: CandidateMailboxInner = CandidateMailboxInner {
            capacity: capacity.max(1),
            highest_seen_seq: initial_seq,
            queue: VecDeque::with_capacity(capacity.max(1)),
        };
        Self {
            inner: Arc::new(RwLock::new(inner)),
        }
    }

    /// Pushes a prepared candidate into the mailbox, discarding stale releases and coalescing when full.
    ///
    /// # Arguments
    ///
    /// - `PreparedReleaseCandidate` - Verified, warmed candidate from `UpdateWorker`.
    pub fn push_candidate(&self, candidate: PreparedReleaseCandidate) {
        let Self { inner } = self;
        if let Some(mut guard) = safe_rwlock_write(inner) {
            let incoming_seq: u64 = candidate.get_manifest().get_release_seq();
            if incoming_seq <= guard.highest_seen_seq {
                return;
            }
            guard.highest_seen_seq = incoming_seq;
            while guard.queue.len() >= guard.capacity {
                let _: Option<PreparedReleaseCandidate> = guard.queue.pop_front();
            }
            guard.queue.push_back(candidate);
        }
    }

    /// Non-blockingly drains the mailbox on the UI thread and returns only the newest prepared candidate.
    ///
    /// # Returns
    ///
    /// - `Option<PreparedReleaseCandidate>` - Latest ready candidate, or `None` if empty or contended.
    #[must_use]
    pub fn try_recv_latest(&self) -> Option<PreparedReleaseCandidate> {
        let Self { inner } = self;
        let mut guard: RwLockWriteGuard<'_, CandidateMailboxInner> = inner.try_write().ok()?;
        let mut latest: Option<PreparedReleaseCandidate> = None;
        while let Some(item) = guard.queue.pop_front() {
            latest = Some(item);
        }
        latest
    }

    /// Returns the number of candidates currently waiting in the mailbox without blocking.
    ///
    /// # Returns
    ///
    /// - `usize` - Pending candidate count.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        let Self { inner } = self;
        inner
            .try_read()
            .map(|guard: RwLockReadGuard<'_, CandidateMailboxInner>| guard.queue.len())
            .unwrap_or(0)
    }
}

/// Control and entrypoints on `UpdateWorkerHandle` (Sec 11.2 / 11.8).
impl UpdateWorkerHandle {
    /// Checks and fetches the latest compatible signed manifest for `(project, channel)` (Sec 11.2).
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Channel name.
    ///
    /// # Returns
    ///
    /// - `Result<ReleaseManifest, DynamicReleaseError>` - Verified signed manifest or error.
    pub fn check_update(
        &self,
        project: &str,
        channel: &str,
    ) -> Result<ReleaseManifest, DynamicReleaseError> {
        let Self { shared, .. } = self;
        let transport: HttpReleaseTransport =
            HttpReleaseTransport::from_client_config(&shared.config);
        let negotiation: ClientNegotiation = shared.config.negotiation();
        let manifest: ReleaseManifest = transport.fetch_manifest(project, channel, &negotiation)?;
        manifest.verify_signature(shared.config.get_verify_key())?;
        manifest.validate_for_host(
            shared.config.get_host_abi(),
            shared.config.get_capabilities(),
            shared.config.get_delivery_mode(),
            shared.config.get_max_artifact_bytes(),
        )?;
        Ok(manifest)
    }

    /// Prepares a release candidate using the worker's verified cache, incremental hash diff, and pure migrator (Sec 11.2).
    ///
    /// # Arguments
    ///
    /// - `ReleaseManifest` - Signed target release manifest.
    /// - `Option<NestedStateSnapshot>` - Optional captured route UI state snapshot at revision `R`.
    ///
    /// # Returns
    ///
    /// - `Result<PreparedReleaseCandidate, DynamicReleaseError>` - Ready candidate or typed error.
    pub fn prepare_release(
        &self,
        manifest: ReleaseManifest,
        snapshot: Option<NestedStateSnapshot>,
    ) -> Result<PreparedReleaseCandidate, DynamicReleaseError> {
        let Self { shared, .. } = self;
        let transport: HttpReleaseTransport =
            HttpReleaseTransport::from_client_config(&shared.config);
        prepare_release_with_shared(shared, &transport, manifest, snapshot)
    }

    /// Seeds verified content-addressed blobs into the worker's local cache (for built-in/offline startup).
    ///
    /// # Arguments
    ///
    /// - `BTreeMap<String, Vec<u8>>` - Map of SHA-256 hex digest to verified blob bytes.
    pub fn seed_verified_blobs(&self, blobs: BTreeMap<String, Vec<u8>>) {
        let Self { shared, .. } = self;
        if let Some(mut cache) = safe_rwlock_write(&shared.blob_cache) {
            for (sha, bytes) in blobs.into_iter() {
                let _: Option<Arc<Vec<u8>>> = cache.insert(sha, Arc::new(bytes));
            }
        }
    }

    /// Queues a captured route `NestedStateSnapshot` so the next background preparation migrates it off the UI thread.
    ///
    /// # Arguments
    ///
    /// - `NestedStateSnapshot` - Immutable snapshot captured at revision `R`.
    pub fn submit_ui_snapshot(&self, snapshot: NestedStateSnapshot) {
        let Self { shared, .. } = self;
        if let Some(mut slot) = safe_rwlock_write(&shared.pending_snapshot) {
            *slot = Some(snapshot);
        }
    }

    /// Non-blockingly polls the bounded candidate mailbox from the UI thread.
    ///
    /// # Returns
    ///
    /// - `Option<PreparedReleaseCandidate>` - Latest prepared candidate ready for frame-boundary swap.
    #[must_use]
    pub fn try_take_ready_candidate(&self) -> Option<PreparedReleaseCandidate> {
        let Self { shared, .. } = self;
        shared.mailbox.try_recv_latest()
    }

    /// Returns the number of prepared release candidates currently queued in the non-blocking mailbox.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of buffered ready candidates.
    #[must_use]
    pub fn pending_candidate_count(&self) -> usize {
        let Self { shared, .. } = self;
        shared.mailbox.pending_count()
    }

    /// Requests an immediate manifest reconciliation on the background worker (e.g. on foreground resume).
    pub fn request_reconcile(&self) {
        let Self { shared, .. } = self;
        shared.reconcile_requested.store(true, Ordering::Release);
    }

    /// Returns the latest `Last-Event-ID` cursor accepted by the background SSE client.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Active `Last-Event-ID` cursor string.
    #[must_use]
    pub fn last_event_id(&self) -> Option<String> {
        let Self { shared, .. } = self;
        safe_rwlock_read(&shared.last_event_id)
            .and_then(|guard: RwLockReadGuard<'_, Option<String>>| guard.clone())
    }

    /// Overrides the `Last-Event-ID` cursor (e.g. when restoring persisted resume state across restarts).
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Cursor string to send on the next SSE connection.
    pub fn set_last_event_id(&self, cursor: Option<String>) {
        let Self { shared, .. } = self;
        if let Some(mut slot) = safe_rwlock_write(&shared.last_event_id) {
            *slot = cursor;
        }
    }

    /// Returns the chronological log of SHA-256 digests actually downloaded over HTTP by this worker.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Downloaded blob SHA-256 digests.
    #[must_use]
    pub fn fetched_blob_hashes(&self) -> Vec<String> {
        let Self { shared, .. } = self;
        safe_rwlock_read(&shared.fetched_hashes_log)
            .map(|guard: RwLockReadGuard<'_, Vec<String>>| guard.clone())
            .unwrap_or_default()
    }

    /// Returns the number of established SSE sessions (incremented on initial connect and reconnects).
    ///
    /// # Returns
    ///
    /// - `u64` - Total SSE connect count.
    #[must_use]
    pub fn sse_connect_count(&self) -> u64 {
        let Self { shared, .. } = self;
        shared.sse_connect_count.load(Ordering::Acquire)
    }

    /// Returns `true` while the background SSE stream holds an established HTTP 200 session.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether SSE is currently connected live.
    #[must_use]
    pub fn is_sse_live(&self) -> bool {
        let Self { shared, .. } = self;
        shared.sse_live.load(Ordering::Acquire)
    }

    /// Returns the most recent background error recorded without interrupting the live UI.
    ///
    /// # Returns
    ///
    /// - `Option<DynamicReleaseError>` - Last recorded error if any.
    #[must_use]
    pub fn last_error(&self) -> Option<DynamicReleaseError> {
        let Self { shared, .. } = self;
        safe_rwlock_read(&shared.last_error)
            .and_then(|guard: RwLockReadGuard<'_, Option<DynamicReleaseError>>| guard.clone())
    }

    /// Signals the dedicated background `UpdateWorker` thread to stop, aborts any active SSE child, and waits boundedly for clean exit.
    pub fn stop(&mut self) {
        let Self {
            shared,
            #[cfg(not(target_arch = "wasm32"))]
            worker_thread,
        } = self;
        shared.running.store(false, Ordering::Release);
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        if let Ok(mut guard) = shared.active_sse_child.try_lock()
            && let Some(child) = guard.as_mut()
        {
            let _: io::Result<()> = child.kill();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(handle) = worker_thread.take() {
            let deadline: Instant = Instant::now() + Duration::from_millis(OTA_STOP_JOIN_MAX_MS);
            while !handle.is_finished() && Instant::now() < deadline {
                #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
                if let Ok(mut guard) = shared.active_sse_child.try_lock()
                    && let Some(child) = guard.as_mut()
                {
                    let _: io::Result<()> = child.kill();
                }
                sleep(Duration::from_millis(5));
            }
            if handle.is_finished() {
                let _: Result<(), Box<dyn Any + Send>> = handle.join();
            }
        }
    }
}

/// Automatic worker shutdown when `UpdateWorkerHandle` is dropped.
impl Drop for UpdateWorkerHandle {
    /// Stops and joins the background worker thread on drop.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Core per-route pinning, safe-point swapping, rollback, and GC orchestration on `DynamicReleaseRuntime`.
impl DynamicReleaseRuntime {
    /// Creates a new `DynamicReleaseRuntime` bound to `hub` and `business_store`.
    ///
    /// # Arguments
    ///
    /// - `DynamicUpdateHub` - Live UI dynamic update hub.
    /// - `BusinessStateStore` - Host-owned authoritative business state store.
    /// - `WasmSandboxConfig` - Sandbox limits applied when mounting dynamic Wasm modules.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized dynamic release runtime.
    #[must_use]
    pub fn new(
        hub: DynamicUpdateHub,
        business_store: BusinessStateStore,
        sandbox_config: WasmSandboxConfig,
    ) -> Self {
        Self {
            hub,
            business_store,
            sandbox_config,
            active_release_seq: 0,
            generations: BTreeMap::new(),
            open_routes: BTreeMap::new(),
            restored_ui_states: BTreeMap::new(),
            deferred_candidate: None,
            next_hub_revision: 1,
        }
    }

    /// Returns a reference to the host-owned `BusinessStateStore`.
    ///
    /// # Returns
    ///
    /// - `&BusinessStateStore` - Shared authoritative business state store.
    #[must_use]
    pub fn business_store(&self) -> &BusinessStateStore {
        let Self { business_store, .. } = self;
        business_store
    }

    /// Returns the currently active release sequence number (`0` before initial install).
    ///
    /// # Returns
    ///
    /// - `u64` - Active release sequence.
    #[must_use]
    pub fn active_release_seq(&self) -> u64 {
        let Self {
            active_release_seq, ..
        } = *self;
        active_release_seq
    }

    /// Returns the number of release generations currently retained in memory.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of retained `ReleaseGeneration` records.
    #[must_use]
    pub fn retained_generation_count(&self) -> usize {
        let Self { generations, .. } = self;
        generations.len()
    }

    /// Returns whether a candidate is currently deferred awaiting a safe frame boundary.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a deferred candidate is pending.
    #[must_use]
    pub fn has_deferred_candidate(&self) -> bool {
        let Self {
            deferred_candidate, ..
        } = self;
        deferred_candidate.is_some()
    }

    /// Returns the restored UI state snapshot for a canonical `StableAddress`, if any.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical `StableAddress` string.
    ///
    /// # Returns
    ///
    /// - `Option<&ComponentUiStateSnapshot>` - Restored UI state snapshot.
    #[must_use]
    pub fn restored_ui_state(&self, canonical_address: &str) -> Option<&ComponentUiStateSnapshot> {
        let Self {
            restored_ui_states, ..
        } = self;
        restored_ui_states.get(canonical_address)
    }

    /// Installs an initial built-in or cached signed release generation synchronously at startup.
    ///
    /// # Arguments
    ///
    /// - `ReleaseManifest` - Verified initial manifest (e.g. generation `101`).
    /// - `&BTreeMap<String, Vec<u8>>` - Raw verified blob bytes keyed by SHA-256 hex digest.
    /// - `u32` - Running host ABI version.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicReleaseError>` - Installed generation sequence number.
    pub fn install_initial_release(
        &mut self,
        manifest: ReleaseManifest,
        blobs: &BTreeMap<String, Vec<u8>>,
        host_abi: u32,
    ) -> Result<u64, DynamicReleaseError> {
        let sandbox_cfg: WasmSandboxConfig = {
            let Self { sandbox_config, .. } = *self;
            sandbox_config
        };
        let mut warmed: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
        for (art_key, artifact) in manifest.get_artifacts().iter() {
            let bytes: &Vec<u8> = blobs
                .get(artifact.get_sha256())
                .ok_or_else(|| DynamicReleaseError::BlobMissing(artifact.get_sha256().clone()))?;
            let item: WarmedArtifact =
                warm_verified_artifact(artifact, bytes.as_slice(), host_abi, &sandbox_cfg)?;
            let _: Option<WarmedArtifact> = warmed.insert(art_key.clone(), item);
        }
        let seq: u64 = manifest.get_release_seq();
        let generation: ReleaseGeneration = ReleaseGeneration {
            generation_id: seq,
            manifest,
            warmed_artifacts: warmed,
            active_route_pins: 0,
            active_in_flight_tasks: 0,
        };
        let Self {
            generations,
            active_release_seq,
            ..
        } = self;
        let _: Option<ReleaseGeneration> = generations.insert(seq, generation);
        *active_release_seq = seq;
        Ok(seq)
    }

    /// Opens a route instance pinned to the currently active release generation and mounts its slots into `DynamicUpdateHub`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable route instance key (e.g. `"A#tab-1"` or `"B#tab-1"`).
    /// - `&str` - Route path (e.g. `"/route-a"` or `"/route-b"`).
    ///
    /// # Returns
    ///
    /// - `Result<RoutePinHandle, DynamicReleaseError>` - Pinned route handle.
    pub fn open_route(
        &mut self,
        route_instance_id: &str,
        route: &str,
    ) -> Result<RoutePinHandle, DynamicReleaseError> {
        DynamicFrameMetrics::record_manifest_lookup();
        let normalized_route: String = normalize_dynamic_route(route);
        let target_gen_id: u64 = self.active_release_seq();
        if target_gen_id == 0 {
            return Err(DynamicReleaseError::RouteNotFound(
                ERR_NO_ACTIVE_GENERATION.to_string(),
            ));
        }
        let (entry_module, slot_bindings): (String, BTreeMap<String, String>) = {
            let Self { generations, .. } = self;
            let gen_mut: &mut ReleaseGeneration = generations
                .get_mut(&target_gen_id)
                .ok_or_else(|| DynamicReleaseError::RouteNotFound(normalized_route.clone()))?;
            let route_manifest: &RouteManifest = gen_mut
                .get_manifest()
                .get_routes()
                .get(&normalized_route)
                .ok_or_else(|| DynamicReleaseError::RouteNotFound(normalized_route.clone()))?;
            let entry: String = route_manifest.get_entry_module().clone();
            let slots: BTreeMap<String, String> = route_manifest.get_slot_bindings().clone();
            gen_mut.set_active_route_pins(gen_mut.get_active_route_pins().saturating_add(1));
            (entry, slots)
        };
        let handle: RoutePinHandle = RoutePinHandle {
            route_instance_id: route_instance_id.to_string(),
            route: normalized_route.clone(),
            generation_id: target_gen_id,
            entry_module,
            slot_bindings: slot_bindings.clone(),
            cancellation_token: Arc::new(AtomicBool::new(false)),
        };
        let Self { open_routes, .. } = self;
        let _: Option<RoutePinHandle> =
            open_routes.insert(route_instance_id.to_string(), handle.clone());
        self.apply_route_slots_to_hub(&normalized_route, target_gen_id, &slot_bindings)?;
        Ok(handle)
    }

    /// Closes an open route instance, cancels its token, decrements its generation pin, and runs GC.
    ///
    /// # Arguments
    ///
    /// - `&str` - Route instance identifier to close.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of unreachable old generations reclaimed by GC.
    pub fn close_route(&mut self, route_instance_id: &str) -> usize {
        let removed: Option<RoutePinHandle> = {
            let Self { open_routes, .. } = self;
            open_routes.remove(route_instance_id)
        };
        if let Some(pin) = removed {
            pin.get_cancellation_token().store(true, Ordering::Release);
            let gen_id: u64 = pin.get_generation_id();
            let Self { generations, .. } = self;
            if let Some(gen_mut) = generations.get_mut(&gen_id) {
                gen_mut.set_active_route_pins(gen_mut.get_active_route_pins().saturating_sub(1));
            }
        }
        self.gc_unreachable_generations()
    }

    /// Returns the currently pinned artifact key (`"card@1.0.0"`) for `slot_key` on an open route instance.
    ///
    /// # Arguments
    ///
    /// - `&str` - Open route instance identifier.
    /// - `&str` - Logical slot key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Exact pinned artifact key if the route and slot exist.
    #[must_use]
    pub fn pinned_slot_artifact(&self, route_instance_id: &str, slot_key: &str) -> Option<String> {
        let Self { open_routes, .. } = self;
        open_routes
            .get(route_instance_id)
            .and_then(|pin: &RoutePinHandle| pin.get_slot_bindings().get(slot_key).cloned())
    }

    /// Returns the currently pinned release generation ID for an open route instance.
    ///
    /// # Arguments
    ///
    /// - `&str` - Open route instance identifier.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Pinned release generation ID.
    #[must_use]
    pub fn pinned_generation_for_route(&self, route_instance_id: &str) -> Option<u64> {
        let Self { open_routes, .. } = self;
        open_routes
            .get(route_instance_id)
            .map(RoutePinHandle::get_generation_id)
    }

    /// Captures a `NestedStateSnapshot` at the current authoritative business revision `R` for `route`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Target route path.
    /// - `BTreeMap<String, ComponentUiStateSnapshot>` - Live per-instance UI states keyed by canonical `StableAddress`.
    ///
    /// # Returns
    ///
    /// - `NestedStateSnapshot` - Immutable snapshot ready to pass to the background worker.
    #[must_use]
    pub fn capture_nested_snapshot(
        &self,
        route: &str,
        ui_states: BTreeMap<String, ComponentUiStateSnapshot>,
    ) -> NestedStateSnapshot {
        let normalized: String = normalize_dynamic_route(route);
        let (rev, entity_snaps): (u64, BTreeMap<String, (u64, Value)>) =
            self.business_store().capture_entity_snapshots();
        let mut snap: NestedStateSnapshot =
            NestedStateSnapshot::new(normalized, self.active_release_seq(), rev);
        snap.set_entity_snapshots(entity_snaps)
            .set_ui_states(ui_states);
        snap
    }

    /// Atomically activates a prepared candidate at a safe frame boundary, swapping ONLY affected routes while keeping unaffected routes pinned (Sec 11.2, 11.4, 11.6, 11.8).
    ///
    /// # Arguments
    ///
    /// - `PreparedReleaseCandidate` - Candidate prepared off the UI thread.
    /// - `&InteractionSafePoint` - Current frame-boundary safety probe.
    ///
    /// # Returns
    ///
    /// - `Result<ActivationReport, DynamicReleaseError>` - Activation or deferral report.
    pub fn activate_release(
        &mut self,
        candidate: PreparedReleaseCandidate,
        boundary: &InteractionSafePoint,
    ) -> Result<ActivationReport, DynamicReleaseError> {
        let target_seq: u64 = candidate.get_manifest().get_release_seq();
        if target_seq <= self.active_release_seq() {
            return Err(DynamicReleaseError::NonMonotonicRelease {
                current: self.active_release_seq(),
                incoming: target_seq,
            });
        }
        if let Some(reason) = boundary.defer_reason() {
            let Self {
                deferred_candidate,
                open_routes,
                ..
            } = self;
            *deferred_candidate = Some(candidate);
            let unchanged: Vec<String> = open_routes.keys().cloned().collect();
            return Ok(ActivationReport::new(
                target_seq,
                Vec::new(),
                unchanged,
                true,
                reason.to_string(),
                0,
                0,
            ));
        }
        let mut caught_up_deltas: usize = 0;
        for (entity_id, base_rev) in candidate.get_snapshot_entity_revisions().iter() {
            let deltas: Vec<BusinessStateDelta> =
                self.business_store().deltas_since(entity_id, *base_rev)?;
            caught_up_deltas = caught_up_deltas.saturating_add(deltas.len());
        }
        let prev_manifest: Option<ReleaseManifest> = {
            let Self {
                generations,
                active_release_seq,
                ..
            } = self;
            generations
                .get(active_release_seq)
                .map(|green_val: &ReleaseGeneration| green_val.get_manifest().clone())
        };
        let authoritative_affected: Vec<String> = candidate
            .get_manifest()
            .affected_routes_since(prev_manifest.as_ref());
        let new_generation: ReleaseGeneration = ReleaseGeneration {
            generation_id: target_seq,
            manifest: candidate.get_manifest().clone(),
            warmed_artifacts: candidate.get_warmed_artifacts().clone(),
            active_route_pins: 0,
            active_in_flight_tasks: 0,
        };
        {
            let Self {
                generations,
                active_release_seq,
                restored_ui_states,
                deferred_candidate,
                ..
            } = self;
            let _: Option<ReleaseGeneration> = generations.insert(target_seq, new_generation);
            *active_release_seq = target_seq;
            for (addr, ui_state) in candidate.get_migrated_ui_states().iter() {
                let _: Option<ComponentUiStateSnapshot> =
                    restored_ui_states.insert(addr.clone(), ui_state.clone());
            }
            *deferred_candidate = None;
        }
        let mut swapped_routes: Vec<String> = Vec::new();
        let mut unchanged_pinned_routes: Vec<String> = Vec::new();
        let mut hub_updates: Vec<(String, BTreeMap<String, String>)> = Vec::new();
        let mut released_gens: Vec<u64> = Vec::new();
        {
            let Self {
                open_routes,
                generations,
                ..
            } = self;
            for (instance_id, pin) in open_routes.iter_mut() {
                let route_path: String = pin.get_route().clone();
                if authoritative_affected.contains(&route_path)
                    && let Some(next_route_manifest) =
                        candidate.get_manifest().get_routes().get(&route_path)
                {
                    let old_gen_id: u64 = pin.get_generation_id();
                    if let Some(old_gen) = generations.get_mut(&old_gen_id) {
                        old_gen.set_active_route_pins(
                            old_gen.get_active_route_pins().saturating_sub(1),
                        );
                        if old_gen.get_active_route_pins() == 0 {
                            released_gens.push(old_gen_id);
                        }
                    }
                    if let Some(new_gen) = generations.get_mut(&target_seq) {
                        new_gen.set_active_route_pins(
                            new_gen.get_active_route_pins().saturating_add(1),
                        );
                    }
                    pin.get_cancellation_token().store(true, Ordering::Release);
                    pin.set_generation_id(target_seq)
                        .set_entry_module(next_route_manifest.get_entry_module().clone())
                        .set_slot_bindings(next_route_manifest.get_slot_bindings().clone())
                        .set_cancellation_token(Arc::new(AtomicBool::new(false)));
                    swapped_routes.push(instance_id.clone());
                    hub_updates.push((route_path, next_route_manifest.get_slot_bindings().clone()));
                } else {
                    unchanged_pinned_routes.push(instance_id.clone());
                }
            }
        }
        for old_gen_id in released_gens.into_iter() {
            self.business_store()
                .cancel_generation_subscriptions(old_gen_id);
        }
        for (route_path, slot_bindings) in hub_updates.into_iter() {
            self.apply_route_slots_to_hub(&route_path, target_seq, &slot_bindings)?;
        }
        let gc_reclaimed: usize = self.gc_unreachable_generations();
        Ok(ActivationReport::new(
            target_seq,
            swapped_routes,
            unchanged_pinned_routes,
            false,
            String::new(),
            caught_up_deltas,
            gc_reclaimed,
        ))
    }

    /// Non-blockingly polls `worker` (or a previously deferred candidate) and activates at a safe frame boundary.
    ///
    /// # Arguments
    ///
    /// - `&UpdateWorkerHandle` - Running background update worker handle.
    /// - `&InteractionSafePoint` - Current frame-boundary safety probe.
    ///
    /// # Returns
    ///
    /// - `Result<Option<ActivationReport>, DynamicReleaseError>` - Report when a candidate was evaluated, or `None` when idle.
    pub fn poll_mailbox_and_activate(
        &mut self,
        worker: &UpdateWorkerHandle,
        boundary: &InteractionSafePoint,
    ) -> Result<Option<ActivationReport>, DynamicReleaseError> {
        let incoming: Option<PreparedReleaseCandidate> = worker.try_take_ready_candidate();
        let next_candidate: Option<PreparedReleaseCandidate> = match incoming {
            Some(fresh) => Some(fresh),
            None => {
                let Self {
                    deferred_candidate, ..
                } = self;
                deferred_candidate.take()
            }
        };
        let Some(candidate) = next_candidate else {
            return Ok(None);
        };
        let report: ActivationReport = self.activate_release(candidate, boundary)?;
        Ok(Some(report))
    }

    /// Dispatches a host-validated cross-route action, opening the target route pinned to its OWN dependency graph (Sec 11.2).
    ///
    /// # Arguments
    ///
    /// - `&CrossRouteAction` - Action carrying target route, action ID, origin generation, and cancellation token.
    /// - `&[String]` - Permitted host action IDs.
    /// - `&str` - Stable instance identifier for the opened target route.
    ///
    /// # Returns
    ///
    /// - `Result<RoutePinHandle, DynamicReleaseError>` - Target route's independent pinned handle.
    pub fn dispatch_cross_route_action(
        &mut self,
        action: &CrossRouteAction,
        allowed_actions: &[String],
        target_instance_id: &str,
    ) -> Result<RoutePinHandle, DynamicReleaseError> {
        if action.get_cancellation_token().load(Ordering::Acquire) {
            return Err(DynamicReleaseError::UnsafeSwapPoint(
                ERR_ACTION_CANCELLED.to_string(),
            ));
        }
        if !allowed_actions
            .iter()
            .any(|text_value: &String| text_value == action.get_action_id())
        {
            return Err(DynamicReleaseError::MissingCapability(format!(
                "{ERR_ACTION_DENIED}: {}",
                action.get_action_id()
            )));
        }
        self.open_route(target_instance_id, action.get_target_route())
    }

    /// Reclaims old release generations that are no longer active and have zero open route pins or in-flight tasks.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of reclaimed generations.
    pub fn gc_unreachable_generations(&mut self) -> usize {
        let Self {
            active_release_seq,
            generations,
            ..
        } = self;
        let active_seq: u64 = *active_release_seq;
        let to_remove: Vec<u64> = generations
            .iter()
            .filter(|(gid, gen_rec): &(&u64, &ReleaseGeneration)| {
                **gid != active_seq
                    && gen_rec.get_active_route_pins() == 0
                    && gen_rec.get_active_in_flight_tasks() == 0
            })
            .map(|(gid, _): (&u64, &ReleaseGeneration)| *gid)
            .collect();
        let removed_count: usize = to_remove.len();
        for gid in to_remove.into_iter() {
            let _: Option<ReleaseGeneration> = generations.remove(&gid);
        }
        removed_count
    }

    /// Applies a route's bound slot artifacts onto `DynamicUpdateHub` ONCE at mount or hot-swap boundary.
    ///
    /// # Arguments
    ///
    /// - `&str` - Normalized route path.
    /// - `u64` - Generation identifier holding the warmed artifacts.
    /// - `&BTreeMap<String, String>` - Logical slot key to pinned artifact key bindings.
    ///
    /// # Returns
    ///
    /// - `Result<(), DynamicReleaseError>` - `Ok(())` when every bound slot mounted cleanly.
    fn apply_route_slots_to_hub(
        &mut self,
        route: &str,
        generation_id: u64,
        slot_bindings: &BTreeMap<String, String>,
    ) -> Result<(), DynamicReleaseError> {
        let mut specs_to_apply: Vec<(String, DynamicNodeSpec)> =
            Vec::with_capacity(slot_bindings.len());
        {
            let Self {
                generations,
                sandbox_config,
                ..
            } = self;
            let gen_rec: &ReleaseGeneration = generations
                .get(&generation_id)
                .ok_or_else(|| DynamicReleaseError::RouteNotFound(route.to_string()))?;
            for (slot_key, artifact_key) in slot_bindings.iter() {
                let Some(warmed) = gen_rec.get_warmed_artifacts().get(artifact_key) else {
                    return Err(DynamicReleaseError::BrokenDependencyClosure(format!(
                        "{ERR_MISSING_SLOT_ARTIFACT}: {artifact_key}"
                    )));
                };
                let scoped_slot_id: String =
                    SlotKey::from_str_key(slot_key).scoped_for_route(route);
                let spec: DynamicNodeSpec = match warmed {
                    WarmedArtifact::Wasm(parsed) => {
                        DynamicFrameMetrics::record_module_call();
                        let entry: &str = gen_rec
                            .get_manifest()
                            .get_artifacts()
                            .get(artifact_key)
                            .map(|alpha_val: &BlobArtifact| {
                                if alpha_val.get_entrypoint().is_empty() {
                                    WASM_EXPORT_RENDER
                                } else {
                                    alpha_val.get_entrypoint().as_str()
                                }
                            })
                            .unwrap_or(WASM_EXPORT_RENDER);
                        let exec_out: WasmExecutionOutput =
                            execute_wasm_export(parsed, entry, &[0], sandbox_config).map_err(
                                |err: WasmDynamicError| {
                                    DynamicReleaseError::StorageError(err.to_string())
                                },
                            )?;
                        DynamicFrameMetrics::record_serialization();
                        exec_out.emitted_spec().cloned().ok_or_else(|| {
                            DynamicReleaseError::StorageError(ERR_DECLARATIVE_JSON.to_string())
                        })?
                    }
                    WarmedArtifact::Declarative(spec) => {
                        DynamicFrameMetrics::record_module_call();
                        spec.clone()
                    }
                    WarmedArtifact::GuestApp(_) | WarmedArtifact::Asset(_) => continue,
                };
                specs_to_apply.push((scoped_slot_id, spec));
            }
        }
        let Self {
            hub,
            next_hub_revision,
            ..
        } = self;
        for (scoped_slot_id, spec) in specs_to_apply.into_iter() {
            let rev: u64 = *next_hub_revision;
            *next_hub_revision = next_hub_revision.saturating_add(1);
            let mut upd: DynamicComponentUpdate =
                DynamicComponentUpdate::new(scoped_slot_id, rev, spec);
            upd.set_allow_downgrade(true);
            upd.sign();
            let _: u64 = hub
                .apply_component(upd)
                .map_err(|err: DynamicUpdateError| {
                    DynamicReleaseError::StorageError(err.to_string())
                })?;
        }
        Ok(())
    }
}

/// Static associated API wrappers on `UpdateClientConfig`.
impl UpdateClientConfig {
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
        encode_proxy_basic_auth(raw)
    }

    /// Resolves a `HotUpdateProxyConfig` from standard process environment variables (`EUV_UPDATE_URL`, `EUV_PROXY_URL`, `HTTPS_PROXY`, `HTTP_PROXY`).
    ///
    /// # Returns
    ///
    /// - `HotUpdateProxyConfig` - Resolved on-device hot-update configuration.
    #[must_use]
    pub fn resolve_proxy_env() -> HotUpdateProxyConfig {
        resolve_proxy_env()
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
        start_updates(config, migrator, initial_manifest)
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
    pub fn parse_release_manifest_json(json: &str) -> Result<ReleaseManifest, DynamicReleaseError> {
        parse_release_manifest_json(json)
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
    pub fn prepare_verified_release_from_blobs(
        config: &UpdateClientConfig,
        manifest_json: &str,
        blobs: &BTreeMap<String, Vec<u8>>,
    ) -> Result<PreparedReleaseCandidate, DynamicReleaseError> {
        prepare_verified_release_from_blobs(config, manifest_json, blobs)
    }
}
