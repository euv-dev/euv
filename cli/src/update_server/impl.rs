use super::*;

/// Production defaults for `UpdateServerConfig`.
impl Default for UpdateServerConfig {
    /// Returns balanced defaults for the read-only Hyperlane update server.
    ///
    /// # Returns
    ///
    /// - `Self` - Default update server configuration.
    fn default() -> Self {
        Self {
            store_root: PathBuf::from(STORE_DIR_STATE),
            host: DEFAULT_UPDATE_SERVER_HOST.to_string(),
            port: DEFAULT_UPDATE_SERVER_PORT,
            proxy_base: String::new(),
            heartbeat_ms: DEFAULT_UPDATE_HEARTBEAT_MS,
            retry_ms: 3_000,
            replay_capacity: DEFAULT_UPDATE_EVENT_LOG_CAP,
            watch_poll_ms: DEFAULT_UPDATE_WATCH_POLL_MS,
            max_artifact_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
            once: false,
        }
    }
}

/// Accessor helper on `PublishReport`.
impl PublishReport {
    /// Returns the historical release sequence targeted when this publish is a rollback.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Rollback source release sequence, if any.
    #[must_use]
    pub fn rollback_of_seq(&self) -> Option<u64> {
        let Self { rollback_of, .. } = *self;
        rollback_of
    }
}

/// Automatic lockfile release on `UpdateWriterLockGuard` drop.
impl Drop for UpdateWriterLockGuard {
    /// Removes the local filesystem writer lock file cleanly.
    fn drop(&mut self) {
        let Self { lock_path } = self;
        let _: io::Result<()> = fs::remove_file(lock_path);
    }
}

/// Atomic local filesystem storage, staging, monotonic publishing, rollback, and status operations on `UpdateStore`.
impl UpdateStore {
    /// Initializes all required local filesystem store directories (`staging/`, `blobs/sha256/`, `releases/`, `channels/`, `state/events/`).
    ///
    /// # Returns
    ///
    /// - `io::Result<()>` - Directory creation outcome.
    pub fn init_layout(&self) -> io::Result<()> {
        let root: &Path = self.get_root();
        fs::create_dir_all(root.join(STORE_DIR_STAGING))?;
        fs::create_dir_all(root.join(STORE_DIR_BLOBS).join(STORE_DIR_SHA256))?;
        fs::create_dir_all(root.join(STORE_DIR_RELEASES))?;
        fs::create_dir_all(root.join(STORE_DIR_CHANNELS))?;
        fs::create_dir_all(root.join(STORE_DIR_STATE).join(STORE_DIR_EVENTS))?;
        Ok(())
    }

    /// Acquires the exclusive local filesystem writer lock at `state/writer.lock` with bounded retry backoff.
    ///
    /// # Returns
    ///
    /// - `io::Result<UpdateWriterLockGuard>` - RAII lock guard released on drop.
    pub(crate) fn acquire_writer_lock(&self) -> io::Result<UpdateWriterLockGuard> {
        self.init_layout()?;
        let lock_path: PathBuf = self
            .get_root()
            .join(STORE_DIR_STATE)
            .join(STORE_WRITER_LOCK_FILE);
        for _ in 0..200 {
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(mut file) => {
                    let payload: String = format!("pid={}\n", process::id());
                    let _: io::Result<()> = file.write_all(payload.as_bytes());
                    let _: io::Result<()> = file.sync_all();
                    return Ok(UpdateWriterLockGuard { lock_path });
                }
                Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(err) => return Err(err),
            }
        }
        Err(Error::new(ErrorKind::TimedOut, ERR_WRITER_LOCK_TIMEOUT))
    }

    /// Returns the canonical path for an immutable blob in `blobs/sha256/<sha256>`.
    ///
    /// # Arguments
    ///
    /// - `&str` - 64-character lowercase SHA-256 hex digest.
    ///
    /// # Returns
    ///
    /// - `io::Result<PathBuf>` - Validated blob path inside the store.
    pub fn blob_path(&self, sha256: &str) -> io::Result<PathBuf> {
        if !is_valid_sha256_hex(sha256) {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("{ERR_BLOB_INTEGRITY}: invalid sha256 `{sha256}`"),
            ));
        }
        Ok(self
            .get_root()
            .join(STORE_DIR_BLOBS)
            .join(STORE_DIR_SHA256)
            .join(sha256))
    }

    /// Stages a draft release manifest and its referenced blobs into `staging/<stage_id>/` after verifying SHA-256 integrity.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Channel name.
    /// - `&str` - Unique staging directory name.
    /// - `&ReleaseManifest` - Draft release manifest describing artifacts and routes.
    /// - `&Path` - Directory containing source blobs named `<sha256>` or `<module_id>@<version>`.
    ///
    /// # Returns
    ///
    /// - `io::Result<StageReport>` - Staging verification summary.
    pub fn stage_release(
        &self,
        project: &str,
        channel: &str,
        stage_id: &str,
        manifest: &ReleaseManifest,
        blobs_dir: &Path,
    ) -> io::Result<StageReport> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        validate_store_identifier(stage_id)?;
        let _lock: UpdateWriterLockGuard = self.acquire_writer_lock()?;
        let stage_dir: PathBuf = self.get_root().join(STORE_DIR_STAGING).join(stage_id);
        let stage_blobs_dir: PathBuf = stage_dir.join(STORE_DIR_BLOBS);
        fs::create_dir_all(&stage_blobs_dir)?;
        let mut staged_manifest: ReleaseManifest = manifest.clone();
        staged_manifest
            .set_project(project.to_string())
            .set_channel(channel.to_string());
        if staged_manifest.get_manifest_schema() == 0 {
            staged_manifest.set_manifest_schema(DYNAMIC_MANIFEST_SCHEMA_V1);
        }
        if staged_manifest.get_track().is_empty() {
            let track: String = default_track_for(
                staged_manifest.get_min_host_abi().max(DYNAMIC_HOST_ABI_V1),
                staged_manifest.get_delivery_mode(),
            );
            staged_manifest.set_track(track);
        }
        let max_bytes: u64 = self.get_max_artifact_bytes();
        let mut blob_count: usize = 0;
        let mut total_bytes: u64 = 0;
        for (art_key, artifact) in staged_manifest.get_artifacts().iter() {
            let sha: &str = artifact.get_sha256().as_str();
            if !is_valid_sha256_hex(sha) {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("{ERR_BLOB_INTEGRITY}: {art_key}"),
                ));
            }
            let by_sha: PathBuf = blobs_dir.join(sha);
            let by_key: PathBuf = blobs_dir.join(art_key);
            let existing_store_blob: PathBuf = self.blob_path(sha)?;
            let src_path: PathBuf = if by_sha.is_file() {
                by_sha
            } else if by_key.is_file() {
                by_key
            } else if existing_store_blob.is_file() {
                existing_store_blob
            } else {
                return Err(Error::new(
                    ErrorKind::NotFound,
                    format!("{ERR_BLOB_INTEGRITY}: missing `{sha}` for `{art_key}`"),
                ));
            };
            let bytes: Vec<u8> = fs::read(&src_path)?;
            if max_bytes > 0 && (bytes.len() as u64) > max_bytes {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("{ERR_BLOB_INTEGRITY}: `{art_key}` exceeds max_artifact_bytes"),
                ));
            }
            let computed: String = sha256_hex(&bytes);
            if !constant_time_eq(computed.as_bytes(), sha.as_bytes()) {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("{ERR_BLOB_INTEGRITY}: expected {sha}, got {computed}"),
                ));
            }
            atomic_write_synced(&stage_blobs_dir.join(sha), &bytes)?;
            blob_count += 1;
            total_bytes = total_bytes.saturating_add(bytes.len() as u64);
        }
        let manifest_json: String = match to_string_pretty(&staged_manifest) {
            Ok(encoded) => encoded,
            Err(err) => return Err(Error::other(err.to_string())),
        };
        atomic_write_synced(
            &stage_dir.join(STORE_STAGED_MANIFEST_FILE),
            manifest_json.as_bytes(),
        )?;
        Ok(StageReport::new(
            stage_id.to_string(),
            project.to_string(),
            channel.to_string(),
            blob_count,
            total_bytes,
        ))
    }

    /// Publishes a previously staged release atomically with monotonic sequencing, signing, and event log append.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Release channel name.
    /// - `&str` - Staged directory name inside `staging/`.
    /// - `&[u8]` - Offline signing secret key bytes (never persisted in server config or store).
    ///
    /// # Returns
    ///
    /// - `io::Result<PublishReport>` - Atomic publish summary.
    pub fn publish_stage(
        &self,
        project: &str,
        channel: &str,
        stage_id: &str,
        signing_key: &[u8],
    ) -> io::Result<PublishReport> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        validate_store_identifier(stage_id)?;
        if signing_key.is_empty() {
            return Err(Error::new(ErrorKind::InvalidInput, ERR_EMPTY_SIGNING_KEY));
        }
        let stage_dir: PathBuf = self.get_root().join(STORE_DIR_STAGING).join(stage_id);
        let manifest_path: PathBuf = stage_dir.join(STORE_STAGED_MANIFEST_FILE);
        if !manifest_path.is_file() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("{ERR_STAGE_NOT_FOUND}: {stage_id}"),
            ));
        }
        let raw_manifest: String = fs::read_to_string(&manifest_path)?;
        let mut manifest: ReleaseManifest = match from_str::<ReleaseManifest>(&raw_manifest) {
            Ok(parsed) => parsed,
            Err(err) => return Err(Error::new(ErrorKind::InvalidData, err.to_string())),
        };
        manifest
            .set_project(project.to_string())
            .set_channel(channel.to_string());
        let stage_blobs_dir: PathBuf = stage_dir.join(STORE_DIR_BLOBS);
        let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for artifact in manifest.get_artifacts().values() {
            let sha: &str = artifact.get_sha256().as_str();
            let staged_path: PathBuf = stage_blobs_dir.join(sha);
            let existing_path: PathBuf = self.blob_path(sha)?;
            let src: PathBuf = if staged_path.is_file() {
                staged_path
            } else if existing_path.is_file() {
                existing_path
            } else {
                return Err(Error::new(
                    ErrorKind::NotFound,
                    format!("{ERR_BLOB_INTEGRITY}: {sha}"),
                ));
            };
            let bytes: Vec<u8> = fs::read(&src)?;
            let _: Option<Vec<u8>> = blobs.insert(sha.to_string(), bytes);
        }
        self.publish_direct(manifest, &blobs, signing_key)
    }

    /// Atomically verifies, promotes blobs, signs with a strictly monotonic sequence, swaps the channel pointer, and records an event.
    ///
    /// # Arguments
    ///
    /// - `ReleaseManifest` - Target release manifest.
    /// - `&BTreeMap<String, Vec<u8>>` - Raw blob bytes keyed by SHA-256 hex digest (may omit blobs already stored).
    /// - `&[u8]` - Signing secret key bytes.
    ///
    /// # Returns
    ///
    /// - `io::Result<PublishReport>` - Atomic publish summary.
    pub fn publish_direct(
        &self,
        mut manifest: ReleaseManifest,
        blobs: &BTreeMap<String, Vec<u8>>,
        signing_key: &[u8],
    ) -> io::Result<PublishReport> {
        let project: String = manifest.get_project().clone();
        let channel: String = manifest.get_channel().clone();
        validate_store_identifier(&project)?;
        validate_store_identifier(&channel)?;
        if signing_key.is_empty() {
            return Err(Error::new(ErrorKind::InvalidInput, ERR_EMPTY_SIGNING_KEY));
        }
        let _lock: UpdateWriterLockGuard = self.acquire_writer_lock()?;
        if manifest.get_manifest_schema() == 0 {
            manifest.set_manifest_schema(DYNAMIC_MANIFEST_SCHEMA_V1);
        }
        if manifest.get_track().is_empty() {
            let track: String = default_track_for(
                manifest.get_min_host_abi().max(DYNAMIC_HOST_ABI_V1),
                manifest.get_delivery_mode(),
            );
            manifest.set_track(track);
        }
        validate_store_identifier(manifest.get_track())?;
        let current_ptr: Option<ChannelPointer> = self.read_channel_pointer(&project, &channel)?;
        let from_seq: u64 = current_ptr
            .as_ref()
            .map(ChannelPointer::get_active_release_seq)
            .unwrap_or(0);
        let prev_manifest: Option<ReleaseManifest> = if from_seq > 0 {
            self.read_release_manifest(&project, &channel, from_seq)?
        } else {
            None
        };
        let next_seq: u64 = if manifest.get_release_seq() > from_seq {
            manifest.get_release_seq()
        } else {
            from_seq.saturating_add(1)
        };
        manifest
            .set_release_seq(next_seq)
            .set_created_at_unix(current_unix_secs());
        let max_bytes: u64 = self.get_max_artifact_bytes();
        let mut blobs_written: usize = 0;
        for (art_key, artifact) in manifest.get_artifacts().iter() {
            let sha: &str = artifact.get_sha256().as_str();
            let dst: PathBuf = self.blob_path(sha)?;
            if dst.is_file() {
                let existing: Vec<u8> = fs::read(&dst)?;
                let actual: String = sha256_hex(&existing);
                if !constant_time_eq(actual.as_bytes(), sha.as_bytes()) {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!("{ERR_BLOB_INTEGRITY}: corrupt stored blob {sha}"),
                    ));
                }
                continue;
            }
            let Some(bytes) = blobs.get(sha) else {
                return Err(Error::new(
                    ErrorKind::NotFound,
                    format!("{ERR_BLOB_INTEGRITY}: missing `{sha}` for `{art_key}`"),
                ));
            };
            if max_bytes > 0 && (bytes.len() as u64) > max_bytes {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("{ERR_BLOB_INTEGRITY}: `{art_key}` exceeds max_artifact_bytes"),
                ));
            }
            let actual: String = sha256_hex(bytes);
            if !constant_time_eq(actual.as_bytes(), sha.as_bytes()) {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("{ERR_BLOB_INTEGRITY}: expected {sha}, got {actual}"),
                ));
            }
            atomic_write_synced(&dst, bytes)?;
            blobs_written += 1;
        }
        let host_caps: Vec<String> = manifest.get_required_capabilities().clone();
        let mut all_caps: Vec<String> = host_caps;
        for art in manifest.get_artifacts().values() {
            for cap in art.get_required_capabilities().iter() {
                if !all_caps.contains(cap) {
                    all_caps.push(cap.clone());
                }
            }
        }
        let check_abi: u32 = manifest.get_min_host_abi().max(DYNAMIC_HOST_ABI_V1);
        manifest
            .validate_for_host(
                check_abi,
                &all_caps,
                manifest.get_delivery_mode(),
                max_bytes,
            )
            .map_err(|err: DynamicReleaseError| {
                Error::new(ErrorKind::InvalidData, err.to_string())
            })?;
        let _: &mut ReleaseManifest = manifest
            .sign(signing_key)
            .map_err(|err: DynamicReleaseError| Error::other(err.to_string()))?;
        let manifest_sha256: String = manifest
            .manifest_sha256()
            .map_err(|err: DynamicReleaseError| Error::other(err.to_string()))?;
        let release_path: PathBuf = self.release_manifest_path(&project, &channel, next_seq);
        let manifest_json: String = match to_string_pretty(&manifest) {
            Ok(encoded) => encoded,
            Err(err) => return Err(Error::other(err.to_string())),
        };
        atomic_write_synced(&release_path, manifest_json.as_bytes())?;
        let affected_routes: Vec<String> = manifest.affected_routes_since(prev_manifest.as_ref());
        let mut activated_event: ReleaseActivatedEvent = ReleaseActivatedEvent::new(
            DYNAMIC_EVENT_SCHEMA_V1,
            project.clone(),
            channel.clone(),
            manifest.get_track().clone(),
            from_seq,
            next_seq,
            manifest_sha256.clone(),
        );
        let _: &mut ReleaseActivatedEvent =
            activated_event.set_affected_routes(affected_routes.clone());
        self.append_bounded_event(
            &project,
            &channel,
            StoredReleaseEvent::new(next_seq, activated_event),
        )?;
        let pointer: ChannelPointer = ChannelPointer::new(
            project.clone(),
            channel.clone(),
            manifest.get_track().clone(),
            next_seq,
            manifest_sha256.clone(),
            current_unix_secs(),
        );
        let ptr_json: String = match to_string_pretty(&pointer) {
            Ok(encoded) => encoded,
            Err(err) => return Err(Error::other(err.to_string())),
        };
        let track_ptr_path: PathBuf = self
            .get_root()
            .join(STORE_DIR_CHANNELS)
            .join(&project)
            .join(&channel)
            .join(STORE_DIR_TRACKS)
            .join(format!("{}{EXT_JSON_DOT}", manifest.get_track()));
        atomic_write_synced(&track_ptr_path, ptr_json.as_bytes())?;
        let active_ptr_path: PathBuf = self.channel_pointer_path(&project, &channel);
        atomic_write_synced(&active_ptr_path, ptr_json.as_bytes())?;
        let mut report: PublishReport = PublishReport::new(
            project,
            channel,
            manifest.get_track().clone(),
            from_seq,
            next_seq,
            manifest_sha256,
        );
        report
            .set_rollback_of(manifest.rollback_of_seq())
            .set_affected_routes(affected_routes)
            .set_blobs_written(blobs_written);
        Ok(report)
    }

    /// Validates, wraps into a transitive-hash-closed `ReleaseManifest`, signs, and atomically publishes a raw `.json` `DynamicNodeSpec` or `.wasm` binary.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Release channel name.
    /// - `Option<&str>` - Optional target route path to update.
    /// - `Option<&str>` - Optional target component slot identifier to update.
    /// - `&[u8]` - Raw artifact bytes (auto-detected `.wasm` binary or JSON `DynamicNodeSpec`).
    /// - `&[u8]` - Offline HMAC-SHA256 signing secret bytes.
    ///
    /// # Returns
    ///
    /// - `io::Result<PublishReport>` - Atomic publish summary triggering live SSE broadcast.
    pub fn publish_artifact_direct(
        &self,
        project: &str,
        channel: &str,
        route: Option<&str>,
        slot: Option<&str>,
        artifact_bytes: &[u8],
        signing_key: &[u8],
    ) -> io::Result<PublishReport> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        if artifact_bytes.is_empty() {
            return Err(Error::new(ErrorKind::InvalidData, ERR_PUSH_INVALID_SPEC));
        }
        let is_wasm: bool = artifact_bytes.starts_with(WASM_BINARY_MAGIC);
        let (kind, delivery_mode, entrypoint): (ArtifactKind, DeliveryChannelMode, String) =
            if is_wasm {
                let sandbox: WasmSandboxConfig = WasmSandboxConfig::default();
                let parsed: WasmParsedModule = parse_wasm_binary(artifact_bytes, &sandbox)
                    .map_err(|err: WasmDynamicError| {
                        Error::new(
                            ErrorKind::InvalidData,
                            format!("{ERR_PUSH_INVALID_WASM}: {err}"),
                        )
                    })?;
                let abi_out: WasmExecutionOutput =
                    execute_wasm_export(&parsed, WASM_EXPORT_ABI, &[], &sandbox).map_err(
                        |err: WasmDynamicError| {
                            Error::new(
                                ErrorKind::InvalidData,
                                format!("{ERR_PUSH_INVALID_WASM}: {err}"),
                            )
                        },
                    )?;
                let mod_abi: u32 = abi_out.get_return_value().max(0) as u32;
                if mod_abi != DYNAMIC_HOST_ABI_V1 {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!(
                            "{ERR_PUSH_INVALID_WASM}: ABI v{mod_abi} != host v{DYNAMIC_HOST_ABI_V1}"
                        ),
                    ));
                }
                if !parsed.get_exports().contains_key(WASM_EXPORT_RENDER) {
                    return Err(Error::new(
                        ErrorKind::InvalidData,
                        format!("{ERR_PUSH_INVALID_WASM}: missing `{WASM_EXPORT_RENDER}` export"),
                    ));
                }
                (
                    ArtifactKind::WasmComponent,
                    DeliveryChannelMode::WasmComponent,
                    WASM_EXPORT_RENDER.to_string(),
                )
            } else {
                let text: &str = from_utf8(artifact_bytes)
                    .map_err(|_| Error::new(ErrorKind::InvalidData, ERR_PUSH_INVALID_SPEC))?;
                let _: DynamicNodeSpec =
                    from_str::<DynamicNodeSpec>(text).map_err(|err: serde_json::Error| {
                        Error::new(
                            ErrorKind::InvalidData,
                            format!("{ERR_PUSH_INVALID_SPEC}: {err}"),
                        )
                    })?;
                (
                    ArtifactKind::DeclarativeSpec,
                    DeliveryChannelMode::DeclarativeData,
                    String::new(),
                )
            };
        let art_sha: String = sha256_hex(artifact_bytes);
        let short_ver: String = format!("r{}", &art_sha[..8]);
        let module_id: String = slot
            .filter(|s: &&str| !s.trim().is_empty())
            .unwrap_or(PUSH_ARTIFACT_MODULE_ID)
            .to_string();
        let art_key: String = format!("{module_id}@{short_ver}");
        let mut artifact: BlobArtifact = BlobArtifact::new(
            module_id,
            short_ver,
            art_sha.clone(),
            artifact_bytes.len() as u64,
            kind,
        );
        let _: &mut BlobArtifact = artifact
            .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
            .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
            .set_entrypoint(entrypoint);
        let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        let _: Option<Vec<u8>> = blobs.insert(art_sha.clone(), artifact_bytes.to_vec());
        let mut artifacts: BTreeMap<String, BlobArtifact> = BTreeMap::new();
        let _: Option<BlobArtifact> = artifacts.insert(art_key.clone(), artifact);
        let clean_route: Option<String> = route
            .map(str::trim)
            .filter(|r: &&str| !r.is_empty())
            .map(str::to_string);
        let clean_slot: Option<String> = slot
            .map(str::trim)
            .filter(|s: &&str| !s.is_empty())
            .map(str::to_string);
        let (target_route, update_page, target_slot): (String, bool, Option<String>) =
            match (clean_route, clean_slot) {
                (Some(r), Some(s)) => (r, true, Some(s)),
                (Some(r), None) => (r, true, None),
                (None, Some(s)) => (DEFAULT_UPDATE_ROUTE.to_string(), false, Some(s)),
                (None, None) => (
                    DEFAULT_UPDATE_ROUTE.to_string(),
                    true,
                    Some(DEFAULT_UPDATE_SLOT.to_string()),
                ),
            };
        let mut transitive_hashes: BTreeSet<String> = BTreeSet::new();
        let _: bool = transitive_hashes.insert(art_sha);
        let entry_module_key: String = if update_page {
            art_key.clone()
        } else {
            let marker_sha: String = sha256_hex(SLOT_CONTAINER_MARKER_BYTES);
            let marker_key: String = format!("{SLOT_CONTAINER_MODULE_ID}@1");
            let mut marker_art: BlobArtifact = BlobArtifact::new(
                SLOT_CONTAINER_MODULE_ID.to_string(),
                "1".to_string(),
                marker_sha.clone(),
                SLOT_CONTAINER_MARKER_BYTES.len() as u64,
                ArtifactKind::AssetBundle,
            );
            let _: &mut BlobArtifact = marker_art
                .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
                .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
            let _: Option<Vec<u8>> =
                blobs.insert(marker_sha.clone(), SLOT_CONTAINER_MARKER_BYTES.to_vec());
            let _: Option<BlobArtifact> = artifacts.insert(marker_key.clone(), marker_art);
            let _: bool = transitive_hashes.insert(marker_sha);
            marker_key
        };
        let mut route_manifest: RouteManifest =
            RouteManifest::new(target_route.clone(), entry_module_key);
        if let Some(slot_id) = target_slot {
            let mut bindings: BTreeMap<String, String> = BTreeMap::new();
            let _: Option<String> = bindings.insert(slot_id, art_key);
            let _: &mut RouteManifest = route_manifest.set_slot_bindings(bindings);
        }
        let _: &mut RouteManifest = route_manifest.set_transitive_hashes(transitive_hashes);
        let mut routes: BTreeMap<String, RouteManifest> = BTreeMap::new();
        let _: Option<RouteManifest> = routes.insert(target_route, route_manifest);
        let track: String = default_track_for(DYNAMIC_HOST_ABI_V1, delivery_mode);
        let mut manifest: ReleaseManifest = ReleaseManifest::new(
            DYNAMIC_MANIFEST_SCHEMA_V1,
            project.to_string(),
            channel.to_string(),
            track,
            0,
            delivery_mode,
        );
        let _: &mut ReleaseManifest = manifest
            .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
            .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
            .set_artifacts(artifacts)
            .set_routes(routes);
        self.publish_direct(manifest, &blobs, signing_key)
    }

    /// Executes a monotonic rollback by signing a NEW release sequence pointing back to `target_release_seq`'s blobs (Sec 11.3).
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Release channel name.
    /// - `u64` - Historical release sequence whose blobs and route graphs should be restored.
    /// - `&[u8]` - Offline signing secret key bytes.
    ///
    /// # Returns
    ///
    /// - `io::Result<PublishReport>` - Report containing the NEW monotonic `to_release` and `rollback_of`.
    pub fn rollback_release(
        &self,
        project: &str,
        channel: &str,
        target_release_seq: u64,
        signing_key: &[u8],
    ) -> io::Result<PublishReport> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        let Some(mut historical) =
            self.read_release_manifest(project, channel, target_release_seq)?
        else {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("{ERR_ROLLBACK_TARGET_MISSING}: seq={target_release_seq}"),
            ));
        };
        historical.set_release_seq(0);
        historical.set_rollback_of(Some(target_release_seq));
        historical.set_signature(String::new());
        let empty_blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        self.publish_direct(historical, &empty_blobs, signing_key)
    }

    /// Reads the active channel pointer for `(project, channel)` if published.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    ///
    /// # Returns
    ///
    /// - `io::Result<Option<ChannelPointer>>` - Active pointer or `None`.
    pub fn read_channel_pointer(
        &self,
        project: &str,
        channel: &str,
    ) -> io::Result<Option<ChannelPointer>> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        let path: PathBuf = self.channel_pointer_path(project, channel);
        if !path.is_file() {
            return Ok(None);
        }
        let raw: String = fs::read_to_string(&path)?;
        let ptr: ChannelPointer = match from_str::<ChannelPointer>(&raw) {
            Ok(parsed) => parsed,
            Err(err) => return Err(Error::new(ErrorKind::InvalidData, err.to_string())),
        };
        Ok(Some(ptr))
    }

    /// Reads an immutable signed release manifest for `(project, channel, release_seq)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    /// - `u64` - Release sequence number.
    ///
    /// # Returns
    ///
    /// - `io::Result<Option<ReleaseManifest>>` - Signed manifest or `None`.
    pub fn read_release_manifest(
        &self,
        project: &str,
        channel: &str,
        release_seq: u64,
    ) -> io::Result<Option<ReleaseManifest>> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        let path: PathBuf = self.release_manifest_path(project, channel, release_seq);
        if !path.is_file() {
            return Ok(None);
        }
        let raw: String = fs::read_to_string(&path)?;
        let manifest: ReleaseManifest = match from_str::<ReleaseManifest>(&raw) {
            Ok(parsed) => parsed,
            Err(err) => return Err(Error::new(ErrorKind::InvalidData, err.to_string())),
        };
        Ok(Some(manifest))
    }

    /// Negotiates and selects a compatible signed manifest for `(project, channel)` matching protocol, ABI, delivery mode, and optional track.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    /// - `&ClientNegotiation` - Client compatibility declaration.
    ///
    /// # Returns
    ///
    /// - `io::Result<Result<ReleaseManifest, String>>` - Compatible manifest, incompatibility reason, or I/O error.
    pub fn read_compatible_manifest(
        &self,
        project: &str,
        channel: &str,
        negotiation: &ClientNegotiation,
    ) -> io::Result<Result<ReleaseManifest, String>> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        if negotiation.get_protocol_version() != DYNAMIC_PROTOCOL_VERSION_V1 {
            return Ok(Err(format!(
                "{ERR_NO_COMPATIBLE_RELEASE}: unsupported protocol v{}",
                negotiation.get_protocol_version()
            )));
        }
        let mut candidate_seqs: Vec<u64> = Vec::new();
        let tracks_dir: PathBuf = self
            .get_root()
            .join(STORE_DIR_CHANNELS)
            .join(project)
            .join(channel)
            .join(STORE_DIR_TRACKS);
        if let Some(pref_track) = negotiation.preferred_track_str() {
            validate_store_identifier(pref_track)?;
            let track_path: PathBuf = tracks_dir.join(format!("{pref_track}{EXT_JSON_DOT}"));
            if track_path.is_file()
                && let Ok(raw) = fs::read_to_string(&track_path)
                && let Ok(ptr) = from_str::<ChannelPointer>(&raw)
            {
                candidate_seqs.push(ptr.get_active_release_seq());
            }
        }
        if let Some(active_ptr) = self.read_channel_pointer(project, channel)?
            && !candidate_seqs.contains(&active_ptr.get_active_release_seq())
        {
            candidate_seqs.push(active_ptr.get_active_release_seq());
        }
        let inferred_track: String =
            default_track_for(negotiation.get_host_abi(), negotiation.get_delivery_mode());
        let inferred_path: PathBuf = tracks_dir.join(format!("{inferred_track}{EXT_JSON_DOT}"));
        if inferred_path.is_file()
            && let Ok(raw) = fs::read_to_string(&inferred_path)
            && let Ok(ptr) = from_str::<ChannelPointer>(&raw)
            && !candidate_seqs.contains(&ptr.get_active_release_seq())
        {
            candidate_seqs.push(ptr.get_active_release_seq());
        }
        if candidate_seqs.is_empty() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("no active release for {project}/{channel}"),
            ));
        }
        for seq in candidate_seqs.into_iter() {
            if let Some(manifest) = self.read_release_manifest(project, channel, seq)? {
                let abi_ok: bool = negotiation.get_host_abi() >= manifest.get_min_host_abi()
                    && negotiation.get_host_abi() <= manifest.get_max_host_abi();
                let mode_ok: bool = !(negotiation.get_delivery_mode()
                    == DeliveryChannelMode::DeclarativeData
                    && manifest.get_delivery_mode() == DeliveryChannelMode::WasmComponent);
                if abi_ok && mode_ok {
                    return Ok(Ok(manifest));
                }
            }
        }
        Ok(Err(ERR_NO_COMPATIBLE_RELEASE.to_string()))
    }

    /// Reads an immutable content-addressed blob by its validated SHA-256 digest.
    ///
    /// # Arguments
    ///
    /// - `&str` - 64-character lowercase SHA-256 hex digest.
    ///
    /// # Returns
    ///
    /// - `io::Result<Option<Vec<u8>>>` - Blob bytes if present, or `None`.
    pub fn read_blob(&self, sha256: &str) -> io::Result<Option<Vec<u8>>> {
        let path: PathBuf = self.blob_path(sha256)?;
        if !path.is_file() {
            return Ok(None);
        }
        let bytes: Vec<u8> = fs::read(&path)?;
        Ok(Some(bytes))
    }

    /// Reads bounded persisted release events strictly newer than `after_event_id`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    /// - `u64` - Exclusive cursor (`0` returns all retained events).
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<StoredReleaseEvent>>` - Ordered release events newer than `after_event_id`.
    pub fn read_events_after(
        &self,
        project: &str,
        channel: &str,
        after_event_id: u64,
    ) -> io::Result<Vec<StoredReleaseEvent>> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        let path: PathBuf = self.event_log_path(project, channel);
        if !path.is_file() {
            return Ok(Vec::new());
        }
        let raw: String = fs::read_to_string(&path)?;
        let mut out: Vec<StoredReleaseEvent> = Vec::new();
        for line in raw.lines() {
            let trimmed: &str = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(rec) = from_str::<StoredReleaseEvent>(trimmed)
                && rec.get_event_id() > after_event_id
            {
                out.push(rec);
            }
        }
        Ok(out)
    }

    /// Lists all active `ChannelPointer` records currently persisted beneath `channels/`.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<ChannelPointer>>` - All active pointers in deterministic order.
    pub fn list_active_pointers(&self) -> io::Result<Vec<ChannelPointer>> {
        let channels_root: PathBuf = self.get_root().join(STORE_DIR_CHANNELS);
        if !channels_root.is_dir() {
            return Ok(Vec::new());
        }
        let mut pointers: Vec<ChannelPointer> = Vec::new();
        for proj_entry_res in fs::read_dir(&channels_root)? {
            let proj_entry: DirEntry = proj_entry_res?;
            if !proj_entry.path().is_dir() {
                continue;
            }
            for chan_entry_res in fs::read_dir(proj_entry.path())? {
                let chan_entry: DirEntry = chan_entry_res?;
                let active_file: PathBuf = chan_entry.path().join(STORE_ACTIVE_POINTER_FILE);
                if active_file.is_file()
                    && let Ok(raw) = fs::read_to_string(&active_file)
                    && let Ok(ptr) = from_str::<ChannelPointer>(&raw)
                {
                    pointers.push(ptr);
                }
            }
        }
        pointers.sort_by(
            |point_coords: &ChannelPointer, cursor_point: &ChannelPointer| {
                point_coords
                    .get_project()
                    .cmp(cursor_point.get_project())
                    .then_with(|| point_coords.get_channel().cmp(cursor_point.get_channel()))
            },
        );
        Ok(pointers)
    }

    /// Collects a structured status report across all blobs and channels (optionally filtered).
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional project filter.
    /// - `Option<&str>` - Optional channel filter.
    ///
    /// # Returns
    ///
    /// - `io::Result<UpdateStoreStatus>` - Complete store status summary.
    pub fn status(
        &self,
        project_filter: Option<&str>,
        channel_filter: Option<&str>,
    ) -> io::Result<UpdateStoreStatus> {
        let blobs_dir: PathBuf = self.get_root().join(STORE_DIR_BLOBS).join(STORE_DIR_SHA256);
        let mut blob_count: usize = 0;
        let mut blob_total_bytes: u64 = 0;
        if blobs_dir.is_dir() {
            for entry_res in fs::read_dir(&blobs_dir)? {
                let entry: DirEntry = entry_res?;
                if entry.path().is_file()
                    && let Ok(meta) = entry.metadata()
                {
                    blob_count += 1;
                    blob_total_bytes = blob_total_bytes.saturating_add(meta.len());
                }
            }
        }
        let pointers: Vec<ChannelPointer> = self.list_active_pointers()?;
        let mut channels: Vec<ChannelStatusEntry> = Vec::new();
        for ptr in pointers.into_iter() {
            if let Some(pf) = project_filter
                && ptr.get_project() != pf
            {
                continue;
            }
            if let Some(cf) = channel_filter
                && ptr.get_channel() != cf
            {
                continue;
            }
            let rel_dir: PathBuf = self
                .get_root()
                .join(STORE_DIR_RELEASES)
                .join(ptr.get_project())
                .join(ptr.get_channel());
            let mut release_count: usize = 0;
            if rel_dir.is_dir() {
                for entry_res in fs::read_dir(&rel_dir)? {
                    let entry: DirEntry = entry_res?;
                    if entry.path().is_file() {
                        release_count += 1;
                    }
                }
            }
            let event_count: usize = self
                .read_events_after(ptr.get_project(), ptr.get_channel(), 0)?
                .len();
            channels.push(ChannelStatusEntry::new(
                ptr.get_project().clone(),
                ptr.get_channel().clone(),
                ptr,
                release_count,
                event_count,
            ));
        }
        Ok(UpdateStoreStatus::new(
            self.get_root().display().to_string(),
            blob_count,
            blob_total_bytes,
            channels,
        ))
    }

    /// Appends one `StoredReleaseEvent` to the channel's bounded rotating JSONL history log.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    /// - `StoredReleaseEvent` - New event record.
    ///
    /// # Returns
    ///
    /// - `io::Result<()>` - Persistence outcome.
    fn append_bounded_event(
        &self,
        project: &str,
        channel: &str,
        record: StoredReleaseEvent,
    ) -> io::Result<()> {
        let mut existing: Vec<StoredReleaseEvent> = self.read_events_after(project, channel, 0)?;
        existing.push(record);
        if existing.len() > DEFAULT_UPDATE_EVENT_LOG_CAP {
            let drain_count: usize = existing.len() - DEFAULT_UPDATE_EVENT_LOG_CAP;
            let _: Vec<StoredReleaseEvent> = existing.drain(..drain_count).collect();
        }
        let mut buf: String = String::new();
        for item in existing.iter() {
            let line: String = match to_string(item) {
                Ok(encoded) => encoded,
                Err(err) => return Err(Error::other(err.to_string())),
            };
            buf.push_str(&line);
            buf.push('\n');
        }
        let path: PathBuf = self.event_log_path(project, channel);
        atomic_write_synced(&path, buf.as_bytes())
    }

    /// Builds the active pointer file path for `(project, channel)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Path to `channels/<project>/<channel>/active.json`.
    #[must_use]
    fn channel_pointer_path(&self, project: &str, channel: &str) -> PathBuf {
        self.get_root()
            .join(STORE_DIR_CHANNELS)
            .join(project)
            .join(channel)
            .join(STORE_ACTIVE_POINTER_FILE)
    }

    /// Builds the immutable release manifest path for `(project, channel, release_seq)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    /// - `u64` - Release sequence number.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Path to `releases/<project>/<channel>/<release_seq>.json`.
    #[must_use]
    fn release_manifest_path(&self, project: &str, channel: &str, release_seq: u64) -> PathBuf {
        self.get_root()
            .join(STORE_DIR_RELEASES)
            .join(project)
            .join(channel)
            .join(format!("{release_seq}{EXT_JSON_DOT}"))
    }

    /// Builds the bounded JSONL event log path for `(project, channel)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Path to `state/events/<project>/<channel>.jsonl`.
    #[must_use]
    fn event_log_path(&self, project: &str, channel: &str) -> PathBuf {
        self.get_root()
            .join(STORE_DIR_STATE)
            .join(STORE_DIR_EVENTS)
            .join(project)
            .join(format!("{channel}{EXT_JSONL_DOT}"))
    }
}

/// Shared state management for the Hyperlane update server.
#[cfg(feature = "update-server")]
/// Inherent implementation of [`UpdateServerState`].
impl UpdateServerState {
    /// Creates a new `UpdateServerState` wrapping `store` and a fresh `SseHub`.
    ///
    /// # Arguments
    ///
    /// - `UpdateStore` - Local atomic filesystem update store.
    /// - `SseConfig` - Hyperlane SSE heartbeat, retry, and replay configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Shared server state ready for route registration.
    #[must_use]
    pub fn new(store: UpdateStore, sse_config: SseConfig) -> Self {
        let sse_hub: SseHub = SseHub::new(sse_config.clone());
        Self {
            store,
            sse_hub,
            sse_config,
            proxy_base: String::new(),
            dispatched_seqs: Arc::new(Mutex::new(HashMap::new())),
            running: Arc::new(AtomicBool::new(true)),
        }
    }

    /// Configures an external reverse-proxy base URL advertised to manifest consumers.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source server state.
    /// - `String` - External proxy base URL (e.g. `https://ota.example.com/euv`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated server state.
    #[must_use]
    pub fn with_proxy_base(mut self, proxy_base: String) -> Self {
        let Self {
            proxy_base: slot, ..
        } = &mut self;
        *slot = proxy_base;
        self
    }

    /// Returns the configured external reverse-proxy base URL (empty when unset).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Server state reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Configured proxy base URL string.
    #[must_use]
    pub fn proxy_base(&self) -> &str {
        let Self { proxy_base, .. } = self;
        proxy_base.as_str()
    }

    /// Returns a reference to the backing `UpdateStore`.
    ///
    /// # Returns
    ///
    /// - `&UpdateStore` - Update store reference.
    #[must_use]
    pub fn store(&self) -> &UpdateStore {
        let Self { store, .. } = self;
        store
    }

    /// Returns a reference to the shared Hyperlane `SseHub`.
    ///
    /// # Returns
    ///
    /// - `&SseHub` - Shared SSE pub/sub hub.
    #[must_use]
    pub fn sse_hub(&self) -> &SseHub {
        let Self { sse_hub, .. } = self;
        sse_hub
    }

    /// Returns a reference to the SSE configuration.
    ///
    /// # Returns
    ///
    /// - `&SseConfig` - Active SSE config.
    #[must_use]
    pub fn sse_config(&self) -> &SseConfig {
        let Self { sse_config, .. } = self;
        sse_config
    }

    /// Returns whether the background pointer watcher should continue running.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while active.
    #[must_use]
    pub fn is_running(&self) -> bool {
        let Self { running, .. } = self;
        running.load(Ordering::Acquire)
    }

    /// Signals the background pointer watcher to stop cleanly.
    pub fn stop(&self) {
        let Self { running, .. } = self;
        running.store(false, Ordering::Release);
    }

    /// Scans filesystem channel pointers and bounded event logs, publishing each new monotonic sequence ONCE to `SseHub`.
    pub fn sync_store_events_to_sse(&self) {
        let Self {
            store,
            sse_hub,
            dispatched_seqs,
            ..
        } = self;
        let Ok(pointers) = store.list_active_pointers() else {
            return;
        };
        for ptr in pointers.into_iter() {
            let key: (String, String) = (ptr.get_project().clone(), ptr.get_channel().clone());
            let last_sent: u64 = dispatched_seqs
                .lock()
                .ok()
                .and_then(
                    |text_value: MutexGuard<'_, HashMap<(String, String), u64>>| {
                        text_value.get(&key).copied()
                    },
                )
                .unwrap_or(0);
            if ptr.get_active_release_seq() <= last_sent {
                continue;
            }
            let Ok(events) = store.read_events_after(&key.0, &key.1, last_sent) else {
                continue;
            };
            let topic: String = sse_topic_for_channel(&key.0, &key.1);
            let mut max_dispatched: u64 = last_sent;
            for rec in events.into_iter() {
                if let Ok(json) = to_string(rec.get_event()) {
                    let sse_ev: SseEvent = SseEvent::new(json)
                        .with_id(rec.get_event_id().to_string())
                        .with_event(SSE_EVENT_RELEASE_ACTIVATED);
                    let _: Result<u64, SseError> = sse_hub.publish(topic.as_str(), sse_ev);
                    if rec.get_event_id() > max_dispatched {
                        max_dispatched = rec.get_event_id();
                    }
                }
            }
            if max_dispatched > last_sent
                && let Ok(mut guard) = dispatched_seqs.lock()
            {
                let _: Option<u64> = guard.insert(key, max_dispatched);
            }
        }
    }
}

/// Lifecycle control methods on `UpdateServerHandle`.
#[cfg(feature = "update-server")]
/// Inherent implementation of [`UpdateServerHandle`].
impl UpdateServerHandle {
    /// Returns the bound `SocketAddr` of the running Hyperlane update server.
    ///
    /// # Returns
    ///
    /// - `SocketAddr` - Bound address.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        let Self { address, .. } = *self;
        address
    }

    /// Returns the base HTTP URL (`http://host:port`) of this server.
    ///
    /// # Returns
    ///
    /// - `String` - Base HTTP URL.
    #[must_use]
    pub fn url(&self) -> String {
        format!("http://{}", self.address())
    }

    /// Returns a reference to the backing `UpdateStore`.
    ///
    /// # Returns
    ///
    /// - `&UpdateStore` - Update store reference.
    #[must_use]
    pub fn store(&self) -> &UpdateStore {
        let Self { state, .. } = self;
        state.store()
    }

    /// Returns whether this server handle is currently active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while active.
    #[must_use]
    pub fn is_running(&self) -> bool {
        let Self { state, .. } = self;
        state.is_running()
    }

    /// Builds a machine-readable `UpdateServerReport` describing the active server endpoints.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether `--once` smoke mode was requested.
    ///
    /// # Returns
    ///
    /// - `UpdateServerReport` - Structured server report.
    #[must_use]
    pub fn report(&self, once: bool) -> UpdateServerReport {
        UpdateServerReport::new(
            self.store().get_root().display().to_string(),
            self.url(),
            UPDATE_ROUTE_MANIFEST.to_string(),
            UPDATE_ROUTE_BLOB.to_string(),
            UPDATE_ROUTE_EVENTS.to_string(),
            once,
        )
    }

    /// Gracefully shuts down the Hyperlane server, pointer watcher, and Tokio runtime.
    pub fn shutdown(&mut self) {
        let Self {
            address,
            state,
            control,
            runtime,
        } = self;
        state.stop();
        unregister_server_state_for_addr(*address);
        if let (Some(ctrl), Some(runtime_ref)) = (control.take(), runtime.take()) {
            runtime_ref.block_on(async move {
                ctrl.shutdown().await;
            });
            runtime_ref.shutdown_timeout(Duration::from_millis(500));
        } else if let Some(render_target) = runtime.take() {
            render_target.shutdown_timeout(Duration::from_millis(500));
        }
    }
}

/// Automatic server cleanup when `UpdateServerHandle` is dropped.
#[cfg(feature = "update-server")]
/// Implements [`Drop`] for [`UpdateServerHandle`].
impl Drop for UpdateServerHandle {
    /// Stops the Hyperlane listener and reclaims resources cleanly.
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Hyperlane `ServerHook` serving `GET /v1/projects/{project}/channels/{channel}/manifest`.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`ManifestRouteHook`].
impl ServerHook for ManifestRouteHook {
    /// Constructs a stateless `ManifestRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Serves the protocol/ABI-negotiated signed `ReleaseManifest` JSON (read-only `GET`/`HEAD`).
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Client stream.
    /// - `&mut Context` - Hyperlane context.
    ///
    /// # Returns
    ///
    /// - `Status` - Request lifecycle status.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, UPDATE_MIME_JSON, Vec::new()).await;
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
                UPDATE_MIME_JSON,
                ERR_BODY_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(state) = resolve_server_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                UPDATE_MIME_JSON,
                ERR_BODY_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let Some(project) = ctx.try_get_route_param(ROUTE_PARAM_PROJECT) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        let Some(channel) = ctx.try_get_route_param(ROUTE_PARAM_CHANNEL) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        let protocol: u32 = ctx
            .get_request()
            .try_get_query_front(QUERY_KEY_PROTOCOL)
            .and_then(|text_value: String| text_value.parse::<u32>().ok())
            .unwrap_or(DYNAMIC_PROTOCOL_VERSION_V1);
        let host_abi: u32 = ctx
            .get_request()
            .try_get_query_front(QUERY_KEY_ABI)
            .and_then(|label_str: String| label_str.parse::<u32>().ok())
            .unwrap_or(DYNAMIC_HOST_ABI_V1);
        let mode_raw: Option<String> = ctx.get_request().try_get_query_front(QUERY_KEY_MODE);
        let mode: DeliveryChannelMode = parse_delivery_mode_token(mode_raw.as_deref());
        let mut neg: ClientNegotiation = ClientNegotiation::new(protocol, host_abi, mode);
        if let Some(track) = ctx.get_request().try_get_query_front(QUERY_KEY_TRACK)
            && !track.is_empty()
        {
            neg = neg.with_preferred_track(track);
        }
        match state
            .store()
            .read_compatible_manifest(&project, &channel, &neg)
        {
            Ok(Ok(manifest)) => {
                let etag: String = manifest.manifest_sha256().unwrap_or_default();
                let body: Vec<u8> = to_vec(&manifest).unwrap_or_default();
                let fwd_proto: Option<String> = ctx
                    .get_request()
                    .try_get_header_front(UPDATE_HDR_X_FWD_PROTO);
                let fwd_host: Option<String> = ctx
                    .get_request()
                    .try_get_header_front(UPDATE_HDR_X_FWD_HOST);
                let fwd_prefix: Option<String> = ctx
                    .get_request()
                    .try_get_header_front(UPDATE_HDR_X_FWD_PREFIX);
                let resolved_proxy_base: Option<String> = resolve_proxy_base_url(
                    state.proxy_base(),
                    fwd_proto.as_deref(),
                    fwd_host.as_deref(),
                    fwd_prefix.as_deref(),
                );
                let resp: &mut Response = ctx
                    .get_mut_response()
                    .set_header(CACHE_CONTROL, UPDATE_CACHE_NO_CACHE)
                    .set_header(UPDATE_HDR_ETAG, format!("\"{etag}\""));
                if let Some(base) = resolved_proxy_base {
                    let _: &mut Response = resp.set_header(UPDATE_HDR_X_PROXY_BASE, base);
                }
                send_hyperlane_bytes(stream, ctx, 200, UPDATE_MIME_JSON, body).await
            }
            Ok(Err(reason)) => {
                let payload: String =
                    format!("{{\"error\":\"incompatible\",\"detail\":\"{reason}\"}}");
                send_hyperlane_bytes(stream, ctx, 409, UPDATE_MIME_JSON, payload.into_bytes()).await
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {
                send_hyperlane_bytes(
                    stream,
                    ctx,
                    404,
                    UPDATE_MIME_JSON,
                    ERR_BODY_NOT_FOUND.as_bytes().to_vec(),
                )
                .await
            }
            Err(_) => {
                send_hyperlane_bytes(
                    stream,
                    ctx,
                    400,
                    UPDATE_MIME_JSON,
                    ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
                )
                .await
            }
        }
    }
}

/// Hyperlane `ServerHook` serving immutable content-addressed blobs at `GET /v1/blobs/{sha256}` with Range resume support.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`BlobRouteHook`].
impl ServerHook for BlobRouteHook {
    /// Constructs a stateless `BlobRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Serves immutable verified blobs with HTTP `Range` (`206 Partial Content`) and immutable caching headers.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Client stream.
    /// - `&mut Context` - Hyperlane context.
    ///
    /// # Returns
    ///
    /// - `Status` - Request lifecycle status.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, UPDATE_MIME_JSON, Vec::new()).await;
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
                UPDATE_MIME_JSON,
                ERR_BODY_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(state) = resolve_server_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                UPDATE_MIME_JSON,
                ERR_BODY_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let Some(sha256) = ctx.try_get_route_param(ROUTE_PARAM_SHA256) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        if !is_valid_sha256_hex(&sha256) {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        }
        let blob_bytes: Vec<u8> = match state.store().read_blob(&sha256) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                return send_hyperlane_bytes(
                    stream,
                    ctx,
                    404,
                    UPDATE_MIME_JSON,
                    ERR_BODY_NOT_FOUND.as_bytes().to_vec(),
                )
                .await;
            }
            Err(_) => {
                return send_hyperlane_bytes(
                    stream,
                    ctx,
                    400,
                    UPDATE_MIME_JSON,
                    ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
                )
                .await;
            }
        };
        let range_hdr: Option<String> = ctx
            .get_request()
            .try_get_header_front(UPDATE_HDR_RANGE_LOWER);
        let total_len: usize = blob_bytes.len();
        ctx.get_mut_response()
            .set_header(CACHE_CONTROL, UPDATE_CACHE_IMMUTABLE)
            .set_header(UPDATE_HDR_ETAG, format!("\"{sha256}\""))
            .set_header(UPDATE_HDR_ACCEPT_RANGES, UPDATE_HDR_BYTES);
        match parse_http_byte_range(range_hdr.as_deref(), total_len) {
            ByteRangeSpec::Full => {
                send_hyperlane_bytes(stream, ctx, 200, UPDATE_MIME_OCTET, blob_bytes).await
            }
            ByteRangeSpec::Slice { start, end } => {
                let slice: Vec<u8> = blob_bytes[start..=end].to_vec();
                ctx.get_mut_response().set_header(
                    UPDATE_HDR_CONTENT_RANGE,
                    format!("bytes {start}-{end}/{total_len}"),
                );
                send_hyperlane_bytes(stream, ctx, 206, UPDATE_MIME_OCTET, slice).await
            }
            ByteRangeSpec::Invalid => {
                ctx.get_mut_response()
                    .set_header(UPDATE_HDR_CONTENT_RANGE, format!("bytes */{total_len}"));
                send_hyperlane_bytes(
                    stream,
                    ctx,
                    416,
                    UPDATE_MIME_JSON,
                    ERR_BODY_RANGE_INVALID.as_bytes().to_vec(),
                )
                .await
            }
        }
    }
}

/// Hyperlane `ServerHook` streaming minimal `release.activated` SSE notifications with `Last-Event-ID` replay.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`EventsRouteHook`].
impl ServerHook for EventsRouteHook {
    /// Constructs a stateless `EventsRouteHook`.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Incoming client stream.
    /// - `&mut Context` - Active request context.
    ///
    /// # Returns
    ///
    /// - `Self` - Hook instance.
    async fn new(_: &mut Stream, _: &mut Context) -> Self {
        Self
    }

    /// Streams `release.activated` SSE frames via `hyperlane-plugin-sse`, supporting `Last-Event-ID` bounded replay and heartbeats.
    ///
    /// # Arguments
    ///
    /// - `&mut Stream` - Long-lived SSE stream.
    /// - `&mut Context` - Hyperlane request context.
    ///
    /// # Returns
    ///
    /// - `Status` - `Status::Reject` after stream closes to prevent duplicate response writes.
    async fn handle(self, stream: &mut Stream, ctx: &mut Context) -> Status {
        if ctx.get_request().get_method().is_options() {
            return send_hyperlane_bytes(stream, ctx, 204, UPDATE_MIME_JSON, Vec::new()).await;
        }
        if !ctx.get_request().get_method().is_get() {
            return send_hyperlane_bytes(
                stream,
                ctx,
                405,
                UPDATE_MIME_JSON,
                ERR_BODY_METHOD_NOT_ALLOWED.as_bytes().to_vec(),
            )
            .await;
        }
        let Some(state) = resolve_server_state(stream) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                UPDATE_MIME_JSON,
                ERR_BODY_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let Some(project) = ctx.try_get_route_param(ROUTE_PARAM_PROJECT) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        let Some(channel) = ctx.try_get_route_param(ROUTE_PARAM_CHANNEL) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        };
        if validate_store_identifier(&project).is_err()
            || validate_store_identifier(&channel).is_err()
        {
            return send_hyperlane_bytes(
                stream,
                ctx,
                400,
                UPDATE_MIME_JSON,
                ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
            )
            .await;
        }
        state.sync_store_events_to_sse();
        let last_event_id: Option<String> = ctx
            .get_request()
            .try_get_header_front(UPDATE_HDR_LAST_EVENT_ID_LOWER)
            .or_else(|| {
                ctx.get_request()
                    .try_get_query_front(QUERY_KEY_LAST_EVENT_ID)
            });
        let topic: String = sse_topic_for_channel(&project, &channel);
        let Ok(subscription) = state.sse_hub().subscribe(topic.as_str(), None) else {
            return send_hyperlane_bytes(
                stream,
                ctx,
                503,
                UPDATE_MIME_JSON,
                ERR_BODY_UNCONFIGURED.as_bytes().to_vec(),
            )
            .await;
        };
        let replay_events: Vec<StoredReleaseEvent> = match last_event_id
            .as_deref()
            .and_then(|raw: &str| raw.trim().parse::<u64>().ok())
        {
            Some(cursor) => state
                .store()
                .read_events_after(&project, &channel, cursor)
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let _: Result<(), SseError> =
            serve_release_sse_stream(stream, ctx, replay_events, subscription, state.sse_config())
                .await;
        stream.set_closed(true);
        Status::Reject
    }
}
