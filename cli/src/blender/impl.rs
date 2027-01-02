use super::*;

/// Canonical wire-label helpers for `BlenderAssetFormat`.
impl BlenderAssetFormat {
    /// Returns the lowercase canonical label for this 3D asset format.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase format string (`blend`, `glb`, `gltf`, `euv3d`, or `obj`).
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Blend => FORMAT_LABEL_BLEND,
            Self::Glb => FORMAT_LABEL_GLB,
            Self::Gltf => FORMAT_LABEL_GLTF,
            Self::Euv3d => FORMAT_LABEL_EUV3D,
            Self::Obj => FORMAT_LABEL_OBJ,
        }
    }
}

/// Canonical wire-label helpers for `BlenderBinarySource`.
impl BlenderBinarySource {
    /// Returns the canonical kebab-case label describing how the Blender binary was discovered.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Binary source string.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::CliFlag => SOURCE_LABEL_CLI_FLAG,
            Self::EnvVar => SOURCE_LABEL_ENV_VAR,
            Self::Path => SOURCE_LABEL_PATH,
            Self::OsInstall => SOURCE_LABEL_OS_INSTALL,
            Self::NotFound => SOURCE_LABEL_NOT_FOUND,
        }
    }
}

/// Sensible defaults for `BlenderDoctorConfig`.
impl Default for BlenderDoctorConfig {
    /// Returns default Blender doctor settings probing port `9876` and checking glTF exporter readiness.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderDoctorConfig`.
    fn default() -> Self {
        Self {
            blender_bin: None,
            mcp_port: DEFAULT_BLENDER_MCP_PORT,
            probe_gltf_exporter: true,
        }
    }
}

/// Sensible defaults for `BlenderImportConfig`.
impl Default for BlenderImportConfig {
    /// Returns default import settings targeting current directory with 4 QEM LODs, meshlets, and BVH4 enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderImportConfig`.
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            out_dir: PathBuf::from("."),
            use_blender_cli: false,
            blender_bin: None,
            bake: false,
            lods: DEFAULT_BLENDER_BAKE_LODS,
            build_meshlets: true,
            bake_bvh4: true,
            plan: false,
        }
    }
}

/// Sensible defaults for `BlenderBakeConfig`.
impl Default for BlenderBakeConfig {
    /// Returns default `.euv3d` bake settings with 4 QEM LODs, spatial meshlets, and SIMD BVH4 enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderBakeConfig`.
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            out_file: PathBuf::new(),
            use_blender_cli: false,
            blender_bin: None,
            lods: DEFAULT_BLENDER_BAKE_LODS,
            build_meshlets: true,
            bake_bvh4: true,
            plan: false,
        }
    }
}

/// Sensible defaults for `BlenderCookConfig`.
impl Default for BlenderCookConfig {
    /// Returns default `.euv3d` v2 cook settings with pure-Rust `.blend` import, 4 QEM LODs, quantized meshlets, and SIMD BVH4 enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderCookConfig`.
    fn default() -> Self {
        Self {
            input: PathBuf::new(),
            out_file: PathBuf::new(),
            use_blender_cli: false,
            blender_bin: None,
            lods: DEFAULT_BLENDER_BAKE_LODS,
            build_meshlets: true,
            bake_bvh4: true,
            plan: false,
        }
    }
}

/// Sensible defaults for `BlenderPackConfig`.
impl Default for BlenderPackConfig {
    /// Returns default `.euvpak` pack settings with pure-Rust `.blend` import and 4 QEM LODs.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderPackConfig`.
    fn default() -> Self {
        Self {
            inputs: Vec::new(),
            out_file: PathBuf::new(),
            use_blender_cli: false,
            blender_bin: None,
            lods: DEFAULT_BLENDER_BAKE_LODS,
            compress: false,
        }
    }
}

/// Sensible defaults for `BlenderLiveSyncConfig`.
impl Default for BlenderLiveSyncConfig {
    /// Returns default Live-Link HTTP+SSE daemon settings bound to `127.0.0.1:9877`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderLiveSyncConfig`.
    fn default() -> Self {
        Self {
            host: DEFAULT_BLENDER_SYNC_HOST.to_string(),
            port: DEFAULT_BLENDER_SYNC_PORT,
            max_port_scan: DEFAULT_PORT_SCAN_LIMIT,
            out_dir: None,
            heartbeat_ms: DEFAULT_BLENDER_HEARTBEAT_MS,
            replay_capacity: DEFAULT_BLENDER_EVENT_REPLAY_CAP,
            max_asset_bytes: DEFAULT_BLENDER_MAX_ASSET_BYTES,
            once: false,
        }
    }
}

/// Sensible defaults for `BlenderWatchConfig`.
impl Default for BlenderWatchConfig {
    /// Returns default watch + Live-Link configuration polling every `350ms` on port `9877`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `BlenderWatchConfig`.
    fn default() -> Self {
        Self {
            path: PathBuf::from("."),
            out_dir: PathBuf::from("."),
            host: DEFAULT_BLENDER_SYNC_HOST.to_string(),
            port: DEFAULT_BLENDER_SYNC_PORT,
            use_blender_cli: false,
            blender_bin: None,
            poll_ms: DEFAULT_BLENDER_WATCH_POLL_MS,
            lods: DEFAULT_BLENDER_BAKE_LODS,
            once: false,
        }
    }
}

/// Conversion helpers constructing `BlenderNativeBlendSummary` from `euv_core::BlendInspectionReport`.
impl BlenderNativeBlendSummary {
    /// Converts a pure-Rust `BlendInspectionReport` into a JSON-serializable CLI summary.
    ///
    /// # Arguments
    ///
    /// - `&BlendInspectionReport` - Core `.blend` inspection report.
    ///
    /// # Returns
    ///
    /// - `Self` - Serializable CLI summary.
    #[must_use]
    pub fn from_blend_report(report: &BlendInspectionReport) -> Self {
        let compression: &str = match report.get_compression() {
            BlendCompression::None => BLENDER_COMP_NONE,
            BlendCompression::Gzip => BLENDER_COMP_GZIP,
            BlendCompression::Zstd => BLENDER_COMP_ZSTD,
        };
        Self {
            version: report.get_version_string().clone(),
            pointer_size_bytes: report.get_pointer_size_bytes(),
            is_little_endian: report.get_is_little_endian(),
            is_large_header_v5: report.get_is_large_header_v5(),
            compression: compression.to_string(),
            block_count: report.get_block_count(),
            dna_struct_count: report.get_dna_struct_count(),
            scenes: report.get_scenes().clone(),
            collections: report.get_collections().clone(),
            objects: report.get_objects().clone(),
            meshes: report.get_meshes().clone(),
            materials: report.get_materials().clone(),
            cameras: report.get_cameras().clone(),
            lights: report.get_lights().clone(),
            armatures: report.get_armatures().clone(),
            actions: report.get_actions().clone(),
            images: report.get_images().clone(),
            node_trees: report.get_node_trees().clone(),
            warnings: report.get_warnings().clone(),
        }
    }
}

/// Conversion helpers constructing `BlenderSceneSummary` from `euv_core::ImportedScene3D`.
impl BlenderSceneSummary {
    /// Builds a concise CLI inventory summary from an `ImportedScene3D`.
    ///
    /// # Arguments
    ///
    /// - `&ImportedScene3D` - Parsed glTF, GLB, `.euv3d`, or converted OBJ scene.
    ///
    /// # Returns
    ///
    /// - `Self` - Aggregated counts and asset names.
    #[must_use]
    pub fn from_imported_scene(scene: &ImportedScene3D) -> Self {
        let mut total_vertices: usize = 0;
        let mut total_triangles: usize = 0;
        for mesh in scene.get_meshes().iter() {
            total_vertices = total_vertices.saturating_add(mesh.get_vertices().len());
            total_triangles = total_triangles.saturating_add(mesh.get_indices().len());
        }
        let collections: Vec<String> = scene
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
            .map(|entry: &CollectionEntry3D| entry.get_name().clone())
            .collect();
        let material_names: Vec<String> = scene
            .get_materials()
            .iter()
            .map(|mat: &PrincipledMaterial3D| mat.get_name().clone())
            .collect();
        let animation_names: Vec<String> = scene
            .get_animations()
            .iter()
            .map(|clip: &ImportedAnimationClip3D| clip.get_name().clone())
            .collect();
        Self {
            name: scene.get_name().clone(),
            generator: scene.get_generator().clone(),
            node_count: scene.get_scene_graph().get_nodes().len(),
            collections,
            mesh_count: scene.get_meshes().len(),
            total_vertices,
            total_triangles,
            material_count: scene.get_materials().len(),
            material_names,
            texture_count: scene.get_textures().len(),
            skin_count: scene.get_skins().len(),
            animation_count: scene.get_animations().len(),
            animation_names,
            camera_count: scene.get_cameras().len(),
            light_count: scene.get_lights().len(),
        }
    }
}

/// Shared state management and SSE fan-out methods for `BlenderLiveSyncState`.
#[cfg(feature = "update-server")]
/// Inherent implementation of [`BlenderLiveSyncState`].
impl BlenderLiveSyncState {
    /// Creates a new concurrent Live-Link state backed by a Hyperlane `SseHub`.
    ///
    /// # Arguments
    ///
    /// - `SseConfig` - SSE heartbeat, retry, and replay configuration.
    /// - `Option<PathBuf>` - Optional directory mirroring hot-swapped binary assets to disk.
    /// - `usize` - Maximum accepted binary asset payload size in bytes.
    /// - `usize` - Maximum replay events retained in memory.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Live-Link daemon state.
    #[must_use]
    pub fn new(
        sse_config: SseConfig,
        out_dir: Option<PathBuf>,
        max_asset_bytes: usize,
        replay_capacity: usize,
    ) -> Self {
        let sse_hub: SseHub = SseHub::new(sse_config.clone());
        Self {
            sse_hub,
            sse_config,
            out_dir,
            max_asset_bytes: max_asset_bytes.max(1024),
            replay_capacity: replay_capacity.clamp(8, 2048),
            next_seq: AtomicU64::new(0),
            delta_count: AtomicU64::new(0),
            asset_count: AtomicU64::new(0),
            event_log: RwLock::new(Vec::new()),
            assets: RwLock::new(BTreeMap::new()),
            latest_delta: RwLock::new(None),
            running: AtomicBool::new(true),
        }
    }

    /// Returns a reference to the shared Hyperlane `SseHub`.
    ///
    /// # Returns
    ///
    /// - `&SseHub` - Live-Link SSE pub/sub hub.
    #[must_use]
    pub fn sse_hub(&self) -> &SseHub {
        let Self { sse_hub, .. } = self;
        sse_hub
    }

    /// Returns the active SSE heartbeat and retry configuration.
    ///
    /// # Returns
    ///
    /// - `&SseConfig` - Active SSE configuration.
    #[must_use]
    pub fn sse_config(&self) -> &SseConfig {
        let Self { sse_config, .. } = self;
        sse_config
    }

    /// Returns the maximum permitted binary upload size in bytes.
    ///
    /// # Returns
    ///
    /// - `usize` - Maximum payload size in bytes.
    #[must_use]
    pub fn max_asset_bytes(&self) -> usize {
        let Self {
            max_asset_bytes, ..
        } = *self;
        max_asset_bytes
    }

    /// Returns whether the Live-Link daemon is still running.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while active.
    #[must_use]
    pub fn is_running(&self) -> bool {
        let Self { running, .. } = self;
        running.load(Ordering::Acquire)
    }

    /// Marks the Live-Link daemon as stopped.
    pub fn stop(&self) {
        let Self { running, .. } = self;
        running.store(false, Ordering::Release);
    }

    /// Returns the latest monotonic event sequence number emitted so far.
    ///
    /// # Returns
    ///
    /// - `u64` - Latest sequence number (`0` before any events).
    #[must_use]
    pub fn latest_seq(&self) -> u64 {
        let Self { next_seq, .. } = self;
        next_seq.load(Ordering::Acquire)
    }

    /// Returns total JSON scene deltas accepted since startup.
    ///
    /// # Returns
    ///
    /// - `u64` - Delta counter.
    #[must_use]
    pub fn delta_count(&self) -> u64 {
        let Self { delta_count, .. } = self;
        delta_count.load(Ordering::Acquire)
    }

    /// Returns total binary asset hot-swaps accepted since startup.
    ///
    /// # Returns
    ///
    /// - `u64` - Asset hot-swap counter.
    #[must_use]
    pub fn asset_count(&self) -> u64 {
        let Self { asset_count, .. } = self;
        asset_count.load(Ordering::Acquire)
    }

    /// Returns sorted asset identifiers currently stored in memory.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Cached asset identifiers.
    #[must_use]
    pub fn asset_ids(&self) -> Vec<String> {
        let Self { assets, .. } = self;
        let Some(guard): Option<RwLockReadGuard<'_, BTreeMap<String, BlenderStoredAsset>>> =
            SafeSync::rwlock_read(assets)
        else {
            return Vec::new();
        };
        guard.keys().cloned().collect()
    }

    /// Retrieves a stored binary asset by identifier.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sanitized asset identifier.
    ///
    /// # Returns
    ///
    /// - `Option<BlenderStoredAsset>` - Cloned asset entry if present.
    #[must_use]
    pub fn get_asset(&self, asset_id: &str) -> Option<BlenderStoredAsset> {
        let Self { assets, .. } = self;
        let guard: RwLockReadGuard<'_, BTreeMap<String, BlenderStoredAsset>> =
            SafeSync::rwlock_read(assets)?;
        guard.get(asset_id).cloned()
    }

    /// Returns the most recent JSON delta payload received from Blender, if any.
    ///
    /// # Returns
    ///
    /// - `Option<BlenderLiveDeltaPayload>` - Latest delta payload.
    #[must_use]
    pub fn latest_delta(&self) -> Option<BlenderLiveDeltaPayload> {
        let Self { latest_delta, .. } = self;
        let guard: RwLockReadGuard<'_, Option<BlenderLiveDeltaPayload>> =
            SafeSync::rwlock_read(latest_delta)?;
        guard.clone()
    }

    /// Returns buffered replay events strictly newer than `cursor`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Last sequence number already observed by the SSE client.
    ///
    /// # Returns
    ///
    /// - `Vec<BlenderLiveEventRecord>` - Ordered replay event records.
    #[must_use]
    pub fn events_after(&self, cursor: u64) -> Vec<BlenderLiveEventRecord> {
        let Self { event_log, .. } = self;
        let Some(guard): Option<RwLockReadGuard<'_, Vec<BlenderLiveEventRecord>>> =
            SafeSync::rwlock_read(event_log)
        else {
            return Vec::new();
        };
        guard
            .iter()
            .filter(|rec: &&BlenderLiveEventRecord| rec.get_seq() > cursor)
            .cloned()
            .collect()
    }

    /// Records a JSON scene delta, appends it to the replay log, and broadcasts a `blender.delta` SSE event.
    ///
    /// # Arguments
    ///
    /// - `BlenderLiveDeltaPayload` - Parsed Blender transform/camera/light/material/morph delta.
    ///
    /// # Returns
    ///
    /// - `io::Result<BlenderLiveEventRecord>` - Recorded SSE envelope.
    pub fn record_delta(
        &self,
        payload: BlenderLiveDeltaPayload,
    ) -> io::Result<BlenderLiveEventRecord> {
        let Self {
            sse_hub,
            replay_capacity,
            next_seq,
            delta_count,
            event_log,
            latest_delta,
            ..
        } = self;
        let seq: u64 = next_seq.fetch_add(1, Ordering::AcqRel) + 1;
        let _: u64 = delta_count.fetch_add(1, Ordering::AcqRel);
        let Some(mut delta_guard): Option<RwLockWriteGuard<'_, Option<BlenderLiveDeltaPayload>>> =
            SafeSync::rwlock_write(latest_delta)
        else {
            return Err(Error::from(ErrorKind::WouldBlock));
        };
        *delta_guard = Some(payload.clone());
        drop(delta_guard);
        let delta_json: String =
            to_string(&payload).map_err(|err: serde_json::Error| Error::other(err.to_string()))?;
        let wrapped_json: String =
            format!("{{\"seq\":{seq},\"kind\":\"delta\",\"delta\":{delta_json}}}");
        let record: BlenderLiveEventRecord = BlenderLiveEventRecord::new(
            seq,
            BlenderLiveEventKind::Delta,
            BLENDER_SSE_EVENT_DELTA.to_string(),
            wrapped_json.clone(),
        );
        let Some(mut log_guard): Option<RwLockWriteGuard<'_, Vec<BlenderLiveEventRecord>>> =
            SafeSync::rwlock_write(event_log)
        else {
            return Err(Error::from(ErrorKind::WouldBlock));
        };
        log_guard.push(record.clone());
        if log_guard.len() > *replay_capacity {
            let overflow: usize = log_guard.len() - *replay_capacity;
            let _: Vec<BlenderLiveEventRecord> = log_guard.drain(0..overflow).collect();
        }
        drop(log_guard);
        let sse_event: SseEvent = SseEvent::new(wrapped_json)
            .with_id(seq.to_string())
            .with_event(BLENDER_SSE_EVENT_DELTA);
        let _: Result<u64, SseError> = sse_hub.publish(BLENDER_LIVE_SSE_TOPIC, sse_event);
        Ok(record)
    }

    /// Validates, caches, optionally persists, and broadcasts a hot-swapped binary `.glb` or `.euv3d` asset.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sanitized asset identifier (`{id}`).
    /// - `Vec<u8>` - Raw `.glb`, `.gltf`, or `.euv3d` binary payload.
    ///
    /// # Returns
    ///
    /// - `io::Result<BlenderLiveAssetNotice>` - Verified asset notice broadcast over SSE.
    pub fn record_asset(
        &self,
        asset_id: &str,
        bytes: Vec<u8>,
    ) -> io::Result<BlenderLiveAssetNotice> {
        let Self {
            sse_hub,
            out_dir,
            max_asset_bytes,
            replay_capacity,
            next_seq,
            asset_count,
            event_log,
            assets,
            ..
        } = self;
        validate_blender_asset_id(asset_id)?;
        if bytes.is_empty() {
            return Err(Error::new(ErrorKind::InvalidInput, ERR_BLENDER_EMPTY_ASSET));
        }
        if bytes.len() > *max_asset_bytes {
            return Err(Error::new(
                ErrorKind::InvalidData,
                BLENDER_ERR_PAYLOAD_TOO_LARGE,
            ));
        }
        let (format, mesh_count, triangle_count): (BlenderAssetFormat, usize, usize) =
            validate_live_asset_payload(&bytes)?;
        let disk_path: Option<String> = if let Some(dir) = out_dir.as_ref() {
            let ext: &str = format.as_str();
            let target: PathBuf = dir.join(format!("{asset_id}.{ext}"));
            atomic_write_synced(&target, &bytes)?;
            Some(target.display().to_string())
        } else {
            None
        };
        let seq: u64 = next_seq.fetch_add(1, Ordering::AcqRel) + 1;
        let _: u64 = asset_count.fetch_add(1, Ordering::AcqRel);
        let sha256: String = DynamicCrypto::sha256_hex(&bytes);
        let notice: BlenderLiveAssetNotice = BlenderLiveAssetNotice {
            seq,
            asset_id: asset_id.to_string(),
            format,
            size_bytes: bytes.len(),
            sha256,
            mesh_count,
            triangle_count,
            asset_url: format!("/blender/asset/{asset_id}"),
            disk_path,
        };
        let Some(mut map_guard): Option<
            RwLockWriteGuard<'_, BTreeMap<String, BlenderStoredAsset>>,
        > = SafeSync::rwlock_write(assets) else {
            return Err(Error::from(ErrorKind::WouldBlock));
        };
        let _: Option<BlenderStoredAsset> = map_guard.insert(
            asset_id.to_string(),
            BlenderStoredAsset {
                notice: notice.clone(),
                bytes,
            },
        );
        drop(map_guard);
        let notice_json: String =
            to_string(&notice).map_err(|err: serde_json::Error| Error::other(err.to_string()))?;
        let record: BlenderLiveEventRecord = BlenderLiveEventRecord::new(
            seq,
            BlenderLiveEventKind::Asset,
            BLENDER_SSE_EVENT_ASSET.to_string(),
            notice_json.clone(),
        );
        let Some(mut log_guard): Option<RwLockWriteGuard<'_, Vec<BlenderLiveEventRecord>>> =
            SafeSync::rwlock_write(event_log)
        else {
            return Err(Error::from(ErrorKind::WouldBlock));
        };
        log_guard.push(record);
        if log_guard.len() > *replay_capacity {
            let overflow: usize = log_guard.len() - *replay_capacity;
            let _: Vec<BlenderLiveEventRecord> = log_guard.drain(0..overflow).collect();
        }
        drop(log_guard);
        let sse_event: SseEvent = SseEvent::new(notice_json)
            .with_id(seq.to_string())
            .with_event(BLENDER_SSE_EVENT_ASSET);
        let _: Result<u64, SseError> = sse_hub.publish(BLENDER_LIVE_SSE_TOPIC, sse_event);
        Ok(notice)
    }

    /// Builds a machine-readable status report for this Live-Link server bound at `base_url`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Base HTTP URL (`http://host:port`).
    /// - `bool` - Whether the command ran in `--once` smoke mode.
    ///
    /// # Returns
    ///
    /// - `BlenderLiveSyncReport` - Snapshot of routes, counters, and cached asset IDs.
    #[must_use]
    pub fn build_report(&self, base_url: &str, once: bool) -> BlenderLiveSyncReport {
        BlenderLiveSyncReport {
            url: base_url.to_string(),
            delta_url: format!("{base_url}{BLENDER_ROUTE_DELTA}"),
            asset_url: format!("{base_url}{BLENDER_ROUTE_ASSET}"),
            events_url: format!("{base_url}{BLENDER_ROUTE_EVENTS}"),
            status_url: format!("{base_url}{BLENDER_ROUTE_STATUS}"),
            latest_seq: self.latest_seq(),
            delta_count: self.delta_count(),
            asset_count: self.asset_count(),
            asset_ids: self.asset_ids(),
            once,
        }
    }
}

/// Lifecycle control methods on `BlenderLiveSyncHandle`.
#[cfg(feature = "update-server")]
/// Inherent implementation of [`BlenderLiveSyncHandle`].
impl BlenderLiveSyncHandle {
    /// Returns the concrete bound `SocketAddr` of the running Hyperlane Live-Link daemon.
    ///
    /// # Returns
    ///
    /// - `SocketAddr` - Bound TCP socket address.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        let Self { address, .. } = *self;
        address
    }

    /// Returns the base HTTP URL (`http://host:port`) of this Live-Link server.
    ///
    /// # Returns
    ///
    /// - `String` - Base HTTP URL.
    #[must_use]
    pub fn url(&self) -> String {
        format!("http://{}", self.address())
    }

    /// Returns a reference to the shared `BlenderLiveSyncState`.
    ///
    /// # Returns
    ///
    /// - `&Arc<BlenderLiveSyncState>` - Shared Live-Link state.
    #[must_use]
    pub fn state(&self) -> &Arc<BlenderLiveSyncState> {
        let Self { state, .. } = self;
        state
    }

    /// Returns whether this Live-Link server is currently running.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while active.
    #[must_use]
    pub fn is_running(&self) -> bool {
        let Self { state, .. } = self;
        state.is_running()
    }

    /// Produces a machine-readable `BlenderLiveSyncReport` for this live server handle.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether this invocation runs in `--once` validation mode.
    ///
    /// # Returns
    ///
    /// - `BlenderLiveSyncReport` - Active Live-Link report.
    #[must_use]
    pub fn report(&self, once: bool) -> BlenderLiveSyncReport {
        let base_url: String = self.url();
        self.state().build_report(&base_url, once)
    }

    /// Cleanly stops the Hyperlane Live-Link listener, unregisters its address, and shuts down the Tokio runtime.
    pub fn shutdown(&mut self) {
        let Self {
            address,
            state,
            control,
            runtime,
        } = self;
        state.stop();
        unregister_blender_live_sync_state(*address);
        if let (Some(ctrl), Some(rt)) = (control.take(), runtime.take()) {
            rt.block_on(async move {
                ctrl.shutdown().await;
                let _: Result<(), Elapsed> = timeout(Duration::from_secs(3), ctrl.wait()).await;
            });
            rt.shutdown_timeout(Duration::from_secs(1));
        } else if let Some(rt) = runtime.take() {
            rt.shutdown_timeout(Duration::from_secs(1));
        }
    }
}

/// Automatic listener cleanup when `BlenderLiveSyncHandle` is dropped.
#[cfg(feature = "update-server")]
/// Implements [`Drop`] for [`BlenderLiveSyncHandle`].
impl Drop for BlenderLiveSyncHandle {
    /// Stops the Live-Link Hyperlane listener cleanly on drop.
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Hyperlane `ServerHook` ingesting JSON scene deltas at `POST /blender/delta`.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`BlenderDeltaRouteHook`].
impl ServerHook for BlenderDeltaRouteHook {
    /// Constructs a stateless `BlenderDeltaRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Validates incoming JSON delta payloads and broadcasts `blender.delta` SSE frames.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Active client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Status` - Request lifecycle status.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, BLENDER_MIME_JSON, Vec::new()).await;
        }
        if !ctx.get_request().get_method().is_post() {
            return send_hyperlane_bytes(
                stream,
                ctx,
                405,
                BLENDER_MIME_JSON,
                BLENDER_ERR_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(state) = resolve_blender_live_sync_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                BLENDER_MIME_JSON,
                BLENDER_ERR_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let raw_body: String = ctx.get_request().get_body_string();
        let Ok(payload) = from_str::<BlenderLiveDeltaPayload>(&raw_body) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                BLENDER_MIME_JSON,
                BLENDER_ERR_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        match state.record_delta(payload) {
            Ok(rec) => {
                let body: String = format!(
                    "{{\"ok\":true,\"seq\":{},\"kind\":\"delta\"}}",
                    rec.get_seq()
                );
                let _: &mut Response = ctx
                    .get_mut_response()
                    .set_header(CACHE_CONTROL, BLENDER_CACHE_NO_CACHE);
                send_hyperlane_bytes(stream, ctx, 200, BLENDER_MIME_JSON, body.into_bytes()).await
            }
            Err(_) => {
                send_hyperlane_bytes(
                    stream,
                    ctx,
                    400,
                    BLENDER_MIME_JSON,
                    BLENDER_ERR_BAD_REQUEST.as_bytes().to_vec(),
                )
                .await
            }
        }
    }
}

/// Hyperlane `ServerHook` handling binary `.glb`/`.euv3d` hot-swaps (`POST`) and fetches (`GET`/`HEAD`) at `/blender/asset/{id}`.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`BlenderAssetRouteHook`].
impl ServerHook for BlenderAssetRouteHook {
    /// Constructs a stateless `BlenderAssetRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Stores uploaded `.glb`/`.euv3d` binaries (`POST`) or serves the latest cached asset (`GET`/`HEAD`).
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Active client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Status` - Request lifecycle status.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, BLENDER_MIME_JSON, Vec::new()).await;
        }
        let Some(state) = resolve_blender_live_sync_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                BLENDER_MIME_JSON,
                BLENDER_ERR_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let Some(asset_id) = ctx.try_get_route_param(BLENDER_ROUTE_PARAM_ID) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                BLENDER_MIME_JSON,
                BLENDER_ERR_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        if validate_blender_asset_id(&asset_id).is_err() {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                BLENDER_MIME_JSON,
                BLENDER_ERR_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        }
        if ctx.get_request().get_method().is_post() {
            let body: Vec<u8> = ctx.get_request().get_body().clone();
            if body.len() > state.max_asset_bytes() {
                return send_hyperlane_bytes(
                    stream,
                    ctx,
                    413,
                    BLENDER_MIME_JSON,
                    BLENDER_ERR_PAYLOAD_TOO_LARGE.as_bytes().to_vec(),
                )
                .await;
            }
            return match state.record_asset(&asset_id, body) {
                Ok(notice) => {
                    let encoded: Vec<u8> = to_vec(&notice).unwrap_or_default();
                    let _: &mut Response = ctx
                        .get_mut_response()
                        .set_header(CACHE_CONTROL, BLENDER_CACHE_NO_CACHE);
                    send_hyperlane_bytes(stream, ctx, 200, BLENDER_MIME_JSON, encoded).await
                }
                Err(_) => {
                    send_hyperlane_bytes(
                        stream,
                        ctx,
                        400,
                        BLENDER_MIME_JSON,
                        BLENDER_ERR_BAD_REQUEST.as_bytes().to_vec(),
                    )
                    .await
                }
            };
        }
        let is_read: bool = {
            let method: &Method = ctx.get_request().get_method();
            method.is_get() || method.is_head()
        };
        if !is_read {
            return send_hyperlane_bytes(
                stream,
                ctx,
                405,
                BLENDER_MIME_JSON,
                BLENDER_ERR_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(stored) = state.get_asset(&asset_id) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                404,
                BLENDER_MIME_JSON,
                BLENDER_ERR_NOT_FOUND.as_bytes().to_vec(),
            )
            .await;
        };
        let mime: &str = match stored.get_notice().get_format() {
            BlenderAssetFormat::Glb => BLENDER_MIME_GLB,
            BlenderAssetFormat::Gltf => BLENDER_MIME_JSON,
            _ => BLENDER_MIME_OCTET,
        };
        let etag: String = format!("\"{}\"", stored.get_notice().get_sha256());
        let _: &mut Response = ctx
            .get_mut_response()
            .set_header(CACHE_CONTROL, BLENDER_CACHE_NO_CACHE)
            .set_header(BLENDER_HDR_ETAG, etag);
        send_hyperlane_bytes(stream, ctx, 200, mime, stored.get_bytes().clone()).await
    }
}

/// Hyperlane `ServerHook` streaming `blender.delta` and `blender.asset` SSE events at `GET /blender/events`.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`BlenderEventsRouteHook`].
impl ServerHook for BlenderEventsRouteHook {
    /// Constructs a stateless `BlenderEventsRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Streams `Last-Event-ID` replay frames followed by live Blender Live-Link SSE notifications.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Long-lived client SSE stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Status` - `Status::Reject` after closing stream cleanly.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, BLENDER_MIME_JSON, Vec::new()).await;
        }
        if !ctx.get_request().get_method().is_get() {
            return send_hyperlane_bytes(
                stream,
                ctx,
                405,
                BLENDER_MIME_JSON,
                BLENDER_ERR_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(state) = resolve_blender_live_sync_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                BLENDER_MIME_JSON,
                BLENDER_ERR_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let last_event_id: Option<String> = ctx
            .get_request()
            .try_get_header_front(BLENDER_HDR_LAST_EVENT_ID)
            .or_else(|| {
                ctx.get_request()
                    .try_get_query_front(BLENDER_QUERY_LAST_EVENT_ID)
            });
        let Ok(subscription) = state.sse_hub().subscribe(BLENDER_LIVE_SSE_TOPIC, None) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                BLENDER_MIME_JSON,
                BLENDER_ERR_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let replay: Vec<BlenderLiveEventRecord> = match last_event_id
            .as_deref()
            .and_then(|raw: &str| raw.trim().parse::<u64>().ok())
        {
            Some(cursor) => state.events_after(cursor),
            None => Vec::new(),
        };
        let _: Result<(), SseError> =
            serve_blender_sse_stream(stream, ctx, replay, subscription, state.sse_config()).await;
        stream.set_closed(true);
        Status::Reject
    }
}

/// Hyperlane `ServerHook` serving JSON Live-Link status diagnostics at `GET /blender/status` and `GET /healthz`.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`BlenderStatusRouteHook`].
impl ServerHook for BlenderStatusRouteHook {
    /// Constructs a stateless `BlenderStatusRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Serves a JSON snapshot of active Live-Link endpoints, event counters, and cached asset IDs.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Active client stream.
    /// - `&mut Context` - Active Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Status` - Request lifecycle status.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, BLENDER_MIME_JSON, Vec::new()).await;
        }
        let method_ok: bool = {
            let method: &Method = ctx.get_request().get_method();
            method.is_get() || method.is_head()
        };
        if !method_ok {
            return send_hyperlane_bytes(
                stream,
                ctx,
                405,
                BLENDER_MIME_JSON,
                BLENDER_ERR_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(state) = resolve_blender_live_sync_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                BLENDER_MIME_JSON,
                BLENDER_ERR_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let base_url: String = stream
            .get_local_addr()
            .map(|addr: SocketAddr| format!("http://{addr}"))
            .unwrap_or_else(|_| {
                format!("http://{DEFAULT_BLENDER_SYNC_HOST}:{DEFAULT_BLENDER_SYNC_PORT}")
            });
        let report: BlenderLiveSyncReport = state.build_report(&base_url, false);
        let payload: Vec<u8> = to_vec(&report).unwrap_or_default();
        let _: &mut Response = ctx
            .get_mut_response()
            .set_header(CACHE_CONTROL, BLENDER_CACHE_NO_CACHE);
        send_hyperlane_bytes(stream, ctx, 200, BLENDER_MIME_JSON, payload).await
    }
}
