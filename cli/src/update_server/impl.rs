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
            store_root: PathBuf::from(DEFAULT_UPDATE_STORE_PATH),
            host: DEFAULT_UPDATE_SERVER_HOST.to_string(),
            port: DEFAULT_UPDATE_SERVER_PORT,
            max_port_scan: DEFAULT_PORT_SCAN_LIMIT,
            proxy_base: String::new(),
            default_scope: None,
            heartbeat_ms: DEFAULT_UPDATE_HEARTBEAT_MS,
            retry_ms: 3_000,
            replay_capacity: DEFAULT_UPDATE_EVENT_LOG_CAP,
            watch_poll_ms: DEFAULT_UPDATE_WATCH_POLL_MS,
            max_artifact_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
            once: false,
        }
    }
}

/// Sensible defaults for `OtaInitConfig`.
impl Default for OtaInitConfig {
    /// Returns default OTA store initialization settings targeting `.euv-updates`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default initialization configuration.
    fn default() -> Self {
        Self {
            store_root: PathBuf::from(DEFAULT_UPDATE_STORE_PATH),
            project: DEFAULT_OTA_PROJECT_NAME.to_string(),
            channel: DEFAULT_OTA_PROD_CHANNEL.to_string(),
            config_path: None,
            signing_key: None,
            server_url: format!("http://{DEFAULT_UPDATE_SERVER_HOST}:{DEFAULT_UPDATE_SERVER_PORT}"),
        }
    }
}

/// Sensible defaults for `OtaBuildConfig`.
impl Default for OtaBuildConfig {
    /// Returns default dynamic WASM widget build configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default widget build configuration.
    fn default() -> Self {
        Self {
            manifest_dir: PathBuf::from("."),
            package: None,
            out_path: None,
            release: true,
            push: false,
            store_root: PathBuf::from(DEFAULT_UPDATE_STORE_PATH),
            project: DEFAULT_OTA_PROJECT_NAME.to_string(),
            channel: DEFAULT_OTA_PROD_CHANNEL.to_string(),
            route: None,
            slot: None,
            scope: None,
            signing_key: None,
        }
    }
}

/// Sensible defaults for `OtaDevConfig`.
impl Default for OtaDevConfig {
    /// Returns default unified OTA dev server and watcher settings.
    ///
    /// # Returns
    ///
    /// - `Self` - Default OTA dev configuration.
    fn default() -> Self {
        Self {
            store_root: PathBuf::from(DEFAULT_UPDATE_STORE_PATH),
            host: DEFAULT_UPDATE_SERVER_HOST.to_string(),
            port: DEFAULT_UPDATE_SERVER_PORT,
            proxy_base: String::new(),
            project: DEFAULT_OTA_PROJECT_NAME.to_string(),
            channel: DEFAULT_OTA_DEV_CHANNEL.to_string(),
            route: None,
            slot: None,
            scope: None,
            watch_path: None,
            package: None,
            signing_key: String::new(),
            heartbeat_ms: DEFAULT_UPDATE_HEARTBEAT_MS,
            poll_ms: DEFAULT_UPDATE_WATCH_POLL_MS,
            once: false,
        }
    }
}

/// Sensible defaults for `OtaVerifyConfig`.
impl Default for OtaVerifyConfig {
    /// Returns default offline store verification settings auditing all releases.
    ///
    /// # Returns
    ///
    /// - `Self` - Default verification configuration.
    fn default() -> Self {
        Self {
            store_root: PathBuf::from(DEFAULT_UPDATE_STORE_PATH),
            project: None,
            channel: None,
            signing_key: None,
            all_releases: true,
            release_seq: None,
        }
    }
}

/// Sensible defaults for `OtaGcConfig`.
impl Default for OtaGcConfig {
    /// Returns default garbage collection settings keeping the newest 5 releases per channel.
    ///
    /// # Returns
    ///
    /// - `Self` - Default garbage collection configuration.
    fn default() -> Self {
        Self {
            store_root: PathBuf::from(DEFAULT_UPDATE_STORE_PATH),
            keep_releases: DEFAULT_OTA_GC_KEEP_RELEASES,
            dry_run: false,
            prune_staging: true,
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
    /// Removes the local filesystem writer lock file cleanly only when still owned by this token.
    fn drop(&mut self) {
        let Self {
            lock_path,
            owner_token,
        } = self;
        if owner_token.is_empty() {
            let _: io::Result<()> = fs::remove_file(lock_path);
            return;
        }
        let expected_line: String = format!("{OTA_LOCK_TOKEN_PREFIX}{owner_token}");
        if let Ok(raw) = fs::read_to_string(&*lock_path)
            && raw
                .lines()
                .any(|line: &str| line.trim() == expected_line.as_str())
        {
            let _: io::Result<()> = fs::remove_file(lock_path);
        }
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

    /// Acquires the exclusive local filesystem writer lock at `state/writer.lock` with stale-lock PID/TTL recovery.
    ///
    /// # Returns
    ///
    /// - `io::Result<UpdateWriterLockGuard>` - RAII lock guard released on drop.
    pub(crate) fn acquire_writer_lock(&self) -> io::Result<UpdateWriterLockGuard> {
        self.acquire_writer_lock_with_stale_secs(DEFAULT_WRITER_LOCK_STALE_SECS)
    }

    /// Acquires `state/writer.lock`, reclaiming abandoned locks whose owner PID exited or whose age exceeds `stale_secs`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Maximum lock age in seconds before reclaiming as expired.
    ///
    /// # Returns
    ///
    /// - `io::Result<UpdateWriterLockGuard>` - RAII lock guard released on drop.
    pub(crate) fn acquire_writer_lock_with_stale_secs(
        &self,
        stale_secs: u64,
    ) -> io::Result<UpdateWriterLockGuard> {
        self.init_layout()?;
        let state_dir: PathBuf = self.get_root().join(STORE_DIR_STATE);
        let lock_path: PathBuf = state_dir.join(STORE_WRITER_LOCK_FILE);
        let reclaim_path: PathBuf = state_dir.join(STORE_WRITER_RECLAIM_LOCK_FILE);
        for _ in 0..200 {
            let owner_token: String = format!(
                "{}-{}",
                process::id(),
                WRITER_LOCK_TOKEN_SEQ.fetch_add(1, Ordering::Relaxed)
            );
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(mut file) => {
                    let created_secs: u64 = current_unix_secs();
                    let payload: String = format!(
                        "{OTA_LOCK_PID_PREFIX}{}\n{OTA_LOCK_CREATED_PREFIX}{created_secs}\n{OTA_LOCK_TOKEN_PREFIX}{owner_token}\n",
                        process::id()
                    );
                    let _: io::Result<()> = file.write_all(payload.as_bytes());
                    let _: io::Result<()> = file.sync_all();
                    return Ok(UpdateWriterLockGuard {
                        lock_path,
                        owner_token,
                    });
                }
                Err(err) if err.kind() == ErrorKind::AlreadyExists => {
                    if is_writer_lock_stale(&lock_path, stale_secs) {
                        let Ok(stale_snapshot) = fs::read_to_string(&lock_path) else {
                            thread::sleep(Duration::from_millis(10));
                            continue;
                        };
                        let reclaim_token: String = format!(
                            "{}-reclaim-{}",
                            process::id(),
                            WRITER_LOCK_TOKEN_SEQ.fetch_add(1, Ordering::Relaxed)
                        );
                        match OpenOptions::new()
                            .write(true)
                            .create_new(true)
                            .open(&reclaim_path)
                        {
                            Ok(mut rfile) => {
                                let rpayload: String = format!(
                                    "{OTA_LOCK_PID_PREFIX}{}\n{OTA_LOCK_CREATED_PREFIX}{}\n{OTA_LOCK_TOKEN_PREFIX}{reclaim_token}\n",
                                    process::id(),
                                    current_unix_secs()
                                );
                                let _: io::Result<()> = rfile.write_all(rpayload.as_bytes());
                                let _: io::Result<()> = rfile.sync_all();
                                let _reclaim_guard: UpdateWriterLockGuard = UpdateWriterLockGuard {
                                    lock_path: reclaim_path.clone(),
                                    owner_token: reclaim_token,
                                };
                                if let Ok(current_snapshot) = fs::read_to_string(&lock_path)
                                    && current_snapshot == stale_snapshot
                                    && is_writer_lock_stale(&lock_path, stale_secs)
                                {
                                    let _: io::Result<()> = fs::remove_file(&lock_path);
                                    if let Ok(mut file) = OpenOptions::new()
                                        .write(true)
                                        .create_new(true)
                                        .open(&lock_path)
                                    {
                                        let created_secs: u64 = current_unix_secs();
                                        let payload: String = format!(
                                            "{OTA_LOCK_PID_PREFIX}{}\n{OTA_LOCK_CREATED_PREFIX}{created_secs}\n{OTA_LOCK_TOKEN_PREFIX}{owner_token}\n",
                                            process::id()
                                        );
                                        let _: io::Result<()> = file.write_all(payload.as_bytes());
                                        let _: io::Result<()> = file.sync_all();
                                        return Ok(UpdateWriterLockGuard {
                                            lock_path,
                                            owner_token,
                                        });
                                    }
                                }
                                continue;
                            }
                            Err(rerr) if rerr.kind() == ErrorKind::AlreadyExists => {
                                if is_writer_lock_stale(&reclaim_path, stale_secs) {
                                    let _: io::Result<()> = fs::remove_file(&reclaim_path);
                                }
                            }
                            Err(_) => {}
                        }
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Err(err) => return Err(err),
            }
        }
        Err(Error::new(ErrorKind::TimedOut, ERR_WRITER_LOCK_TIMEOUT))
    }

    /// Probes `state/writer.lock` and removes it if owned by a dead process or older than `stale_secs`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Maximum lock age in seconds before reclaiming as expired.
    ///
    /// # Returns
    ///
    /// - `io::Result<bool>` - `true` when a stale lock was detected and reclaimed.
    pub fn recover_stale_writer_lock(&self, stale_secs: u64) -> io::Result<bool> {
        let lock_path: PathBuf = self
            .get_root()
            .join(STORE_DIR_STATE)
            .join(STORE_WRITER_LOCK_FILE);
        if !lock_path.is_file() {
            return Ok(false);
        }
        if is_writer_lock_stale(&lock_path, stale_secs) {
            fs::remove_file(&lock_path)?;
            return Ok(true);
        }
        Ok(false)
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
        if !DynamicCrypto::is_valid_sha256_hex(sha256) {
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
            let track: String = ReleaseManifest::default_track_for(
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
            if !DynamicCrypto::is_valid_sha256_hex(sha) {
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
            let computed: String = DynamicCrypto::sha256_hex(&bytes);
            if !DynamicCrypto::constant_time_eq(computed.as_bytes(), sha.as_bytes()) {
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
            let track: String = ReleaseManifest::default_track_for(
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
                let actual: String = DynamicCrypto::sha256_hex(&existing);
                if !DynamicCrypto::constant_time_eq(actual.as_bytes(), sha.as_bytes()) {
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
            let actual: String = DynamicCrypto::sha256_hex(bytes);
            if !DynamicCrypto::constant_time_eq(actual.as_bytes(), sha.as_bytes()) {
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
            .set_blobs_written(blobs_written)
            .set_scope(infer_manifest_scope(&manifest, None).to_string())
            .set_host_abi(check_abi);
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
        self.publish_artifact_scoped(
            project,
            channel,
            (route, slot, None),
            artifact_bytes,
            signing_key,
        )
    }

    /// Validates, wraps into a transitive-hash-closed `ReleaseManifest`, signs, and atomically publishes a 3-tier (`component`, `page`, or `app`) `.json` or `.wasm` artifact.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Release channel name.
    /// - `(Option<&str>, Option<&str>, Option<UpdateScopeArg>)` - Target `(route, slot, scope)` tuple.
    /// - `&[u8]` - Raw artifact bytes (ABI v1 widget `.wasm`, ABI v2 full-app guest `.wasm`, or JSON `DynamicNodeSpec`).
    /// - `&[u8]` - Offline HMAC-SHA256 signing secret bytes.
    ///
    /// # Returns
    ///
    /// - `io::Result<PublishReport>` - Atomic publish summary including resolved 3-tier scope and host ABI version.
    pub fn publish_artifact_scoped(
        &self,
        project: &str,
        channel: &str,
        target: (Option<&str>, Option<&str>, Option<UpdateScopeArg>),
        artifact_bytes: &[u8],
        signing_key: &[u8],
    ) -> io::Result<PublishReport> {
        let (route, slot, scope): (Option<&str>, Option<&str>, Option<UpdateScopeArg>) = target;
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        if artifact_bytes.is_empty() {
            return Err(Error::new(ErrorKind::InvalidData, ERR_PUSH_INVALID_SPEC));
        }
        let is_wasm: bool = artifact_bytes.starts_with(WASM_BINARY_MAGIC);
        if matches!(scope, Some(UpdateScopeArg::App)) && !is_wasm {
            return Err(Error::new(
                ErrorKind::InvalidData,
                ERR_SCOPE_APP_REQUIRES_WASM,
            ));
        }
        let (kind, delivery_mode, entrypoint, host_abi): (
            ArtifactKind,
            DeliveryChannelMode,
            String,
            u32,
        ) = if is_wasm {
            let validated: DynamicWasmValidation =
                validate_scoped_wasm_bytes(artifact_bytes, scope)?;
            let abi: u32 = validated.get_abi_version();
            let entry: String = if abi >= GUEST_APP_ABI_VERSION {
                GUEST_EXPORT_ABI_VERSION.to_string()
            } else {
                WASM_EXPORT_RENDER.to_string()
            };
            (
                ArtifactKind::WasmComponent,
                DeliveryChannelMode::WasmComponent,
                entry,
                abi,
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
                DYNAMIC_HOST_ABI_V1,
            )
        };
        let is_app_tier: bool =
            host_abi >= GUEST_APP_ABI_VERSION || matches!(scope, Some(UpdateScopeArg::App));
        let art_sha: String = DynamicCrypto::sha256_hex(artifact_bytes);
        let short_ver: String = format!("r{}", SafeSync::utf8_prefix(&art_sha, 8));
        let module_id: String = if is_app_tier {
            UPDATE_SCOPE_APP.to_string()
        } else {
            slot.filter(|s: &&str| !s.trim().is_empty())
                .unwrap_or(PUSH_ARTIFACT_MODULE_ID)
                .to_string()
        };
        let art_key: String = format!("{module_id}@{short_ver}");
        let mut artifact: BlobArtifact = BlobArtifact::new(
            module_id,
            short_ver,
            art_sha.clone(),
            artifact_bytes.len() as u64,
            kind,
        );
        let _: &mut BlobArtifact = artifact
            .set_min_host_abi(host_abi)
            .set_max_host_abi(host_abi)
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
        let (target_route, update_page, target_slot, resolved_scope): (
            String,
            bool,
            Option<String>,
            UpdateScopeArg,
        ) = if is_app_tier {
            (
                clean_route.unwrap_or_else(|| DEFAULT_APP_UPDATE_ROUTE.to_string()),
                true,
                None,
                UpdateScopeArg::App,
            )
        } else if matches!(scope, Some(UpdateScopeArg::Component)) {
            (
                clean_route.unwrap_or_else(|| DEFAULT_UPDATE_ROUTE.to_string()),
                false,
                Some(clean_slot.unwrap_or_else(|| DEFAULT_UPDATE_SLOT.to_string())),
                UpdateScopeArg::Component,
            )
        } else if matches!(scope, Some(UpdateScopeArg::Page)) {
            (
                clean_route.unwrap_or_else(|| DEFAULT_UPDATE_ROUTE.to_string()),
                true,
                clean_slot,
                UpdateScopeArg::Page,
            )
        } else {
            match (clean_route, clean_slot) {
                (Some(r), Some(s)) => (r, true, Some(s), UpdateScopeArg::Component),
                (Some(r), None) => (r, true, None, UpdateScopeArg::Page),
                (None, Some(s)) => (
                    DEFAULT_UPDATE_ROUTE.to_string(),
                    false,
                    Some(s),
                    UpdateScopeArg::Component,
                ),
                (None, None) => (
                    DEFAULT_UPDATE_ROUTE.to_string(),
                    true,
                    Some(DEFAULT_UPDATE_SLOT.to_string()),
                    UpdateScopeArg::Component,
                ),
            }
        };
        let mut transitive_hashes: BTreeSet<String> = BTreeSet::new();
        let _: bool = transitive_hashes.insert(art_sha);
        let entry_module_key: String = if update_page {
            art_key.clone()
        } else {
            let marker_sha: String = DynamicCrypto::sha256_hex(SLOT_CONTAINER_MARKER_BYTES);
            let marker_key: String = format!("{SLOT_CONTAINER_MODULE_ID}@1");
            let mut marker_art: BlobArtifact = BlobArtifact::new(
                SLOT_CONTAINER_MODULE_ID.to_string(),
                "1".to_string(),
                marker_sha.clone(),
                SLOT_CONTAINER_MARKER_BYTES.len() as u64,
                ArtifactKind::AssetBundle,
            );
            let _: &mut BlobArtifact = marker_art
                .set_min_host_abi(host_abi)
                .set_max_host_abi(host_abi);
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
        let track: String = ReleaseManifest::default_track_for(host_abi, delivery_mode);
        let mut manifest: ReleaseManifest = ReleaseManifest::new(
            DYNAMIC_MANIFEST_SCHEMA_V1,
            project.to_string(),
            channel.to_string(),
            track,
            0,
            delivery_mode,
        );
        let _: &mut ReleaseManifest = manifest
            .set_min_host_abi(host_abi)
            .set_max_host_abi(host_abi)
            .set_artifacts(artifacts)
            .set_routes(routes);
        let mut report: PublishReport = self.publish_direct(manifest, &blobs, signing_key)?;
        let _: &mut PublishReport = report
            .set_scope(resolved_scope.as_str().to_string())
            .set_host_abi(host_abi);
        Ok(report)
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
        self.read_compatible_manifest_for_scope(project, channel, negotiation, None)
    }

    /// Resolves the active release manifest matching `(protocol, host_abi, delivery_mode)` and optional 3-tier scope (`component`, `page`, or `app`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backing update store reference.
    /// - `&str` - Logical project identifier.
    /// - `&str` - Release channel name.
    /// - `&ClientNegotiation` - Client protocol, ABI, delivery mode, and track negotiation parameters.
    /// - `Option<UpdateScopeArg>` - Optional client-requested 3-tier update scope filter.
    ///
    /// # Returns
    ///
    /// - `io::Result<Result<ReleaseManifest, String>>` - Compatible manifest, incompatibility reason, or I/O error.
    pub(crate) fn read_compatible_manifest_for_scope(
        &self,
        project: &str,
        channel: &str,
        negotiation: &ClientNegotiation,
        requested_scope: Option<UpdateScopeArg>,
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
        let inferred_track: String = ReleaseManifest::default_track_for(
            negotiation.get_host_abi(),
            negotiation.get_delivery_mode(),
        );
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
                let scope_ok: bool = requested_scope.is_none_or(|req_scope: UpdateScopeArg| {
                    infer_manifest_scope(&manifest, None) == req_scope.as_str()
                });
                if abi_ok && mode_ok && scope_ok {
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

    /// Reads an optional pre-compressed `.wasm.gz` or `.gz` sibling blob for `Content-Encoding: gzip` negotiation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backing update store reference.
    /// - `&str` - 64-character lowercase SHA-256 hex digest of the uncompressed blob.
    ///
    /// # Returns
    ///
    /// - `io::Result<Option<Vec<u8>>>` - Pre-compressed gzip bytes if a sibling file exists, or `None`.
    pub(crate) fn read_blob_gzip(&self, sha256: &str) -> io::Result<Option<Vec<u8>>> {
        let base_path: PathBuf = self.blob_path(sha256)?;
        let wasm_gz_path: PathBuf =
            PathBuf::from(format!("{}{OTA_EXT_WASM_GZ_DOT}", base_path.display()));
        if wasm_gz_path.is_file() {
            return Ok(Some(fs::read(&wasm_gz_path)?));
        }
        let gz_path: PathBuf = PathBuf::from(format!("{}{OTA_EXT_GZ_DOT}", base_path.display()));
        if gz_path.is_file() {
            return Ok(Some(fs::read(&gz_path)?));
        }
        Ok(None)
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
        pointers.sort_by(|left_ptr: &ChannelPointer, right_ptr: &ChannelPointer| {
            left_ptr
                .get_project()
                .cmp(right_ptr.get_project())
                .then_with(|| left_ptr.get_channel().cmp(right_ptr.get_channel()))
        });
        Ok(pointers)
    }

    /// Lists all persisted numeric release sequence numbers for `(project, channel)` sorted ascending.
    ///
    /// # Arguments
    ///
    /// - `&str` - Project identifier.
    /// - `&str` - Channel name.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<u64>>` - Ascending release sequence list.
    pub fn list_release_sequences(&self, project: &str, channel: &str) -> io::Result<Vec<u64>> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        let rel_dir: PathBuf = self
            .get_root()
            .join(STORE_DIR_RELEASES)
            .join(project)
            .join(channel);
        if !rel_dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut seqs: Vec<u64> = Vec::new();
        for entry_res in fs::read_dir(&rel_dir)? {
            let entry: DirEntry = entry_res?;
            if !entry.path().is_file() {
                continue;
            }
            let file_name: String = entry.file_name().to_string_lossy().into_owned();
            if let Some(stem) = file_name.strip_suffix(EXT_JSON_DOT)
                && let Ok(seq) = stem.parse::<u64>()
            {
                seqs.push(seq);
            }
        }
        seqs.sort_unstable();
        Ok(seqs)
    }

    /// Audits channel pointers, release manifest signatures, rollback links, and SHA-256 blob integrity offline.
    ///
    /// # Arguments
    ///
    /// - `&OtaVerifyConfig` - Verification scope and optional signing secret.
    ///
    /// # Returns
    ///
    /// - `io::Result<OtaVerifyReport>` - Structured offline verification summary.
    pub fn verify_store(&self, config: &OtaVerifyConfig) -> io::Result<OtaVerifyReport> {
        let pointers: Vec<ChannelPointer> = self.list_active_pointers()?;
        let verify_key: Option<&[u8]> = config
            .try_get_signing_key()
            .as_deref()
            .map(str::trim)
            .filter(|key_str: &&str| !key_str.is_empty())
            .map(str::as_bytes);
        let mut channels_checked: usize = 0;
        let mut releases_checked: usize = 0;
        let mut signatures_verified: usize = 0;
        let mut verified_blobs: BTreeSet<String> = BTreeSet::new();
        let mut issues: Vec<OtaVerifyIssue> = Vec::new();
        if verify_key.is_none() {
            issues.push(OtaVerifyIssue::new(
                OTA_VERIFY_SEVERITY_WARN.to_string(),
                self.get_root().display().to_string(),
                OTA_WARN_NO_KEY_VERIFY.to_string(),
            ));
        }
        for ptr in pointers.iter() {
            if let Some(pf) = config.try_get_project()
                && ptr.get_project() != pf
            {
                continue;
            }
            if let Some(cf) = config.try_get_channel()
                && ptr.get_channel() != cf
            {
                continue;
            }
            channels_checked += 1;
            let project: &str = ptr.get_project().as_str();
            let channel: &str = ptr.get_channel().as_str();
            let chan_scope: String = format!("{project}/{channel}");
            match self.read_release_manifest(project, channel, ptr.get_active_release_seq()) {
                Ok(Some(active_manifest)) => {
                    let computed_sha: String =
                        active_manifest.manifest_sha256().unwrap_or_default();
                    if !DynamicCrypto::constant_time_eq(
                        computed_sha.as_bytes(),
                        ptr.get_manifest_sha256().as_bytes(),
                    ) {
                        issues.push(OtaVerifyIssue::new(
                            OTA_VERIFY_SEVERITY_ERROR.to_string(),
                            format!("{chan_scope}#{}", ptr.get_active_release_seq()),
                            OTA_ERR_MANIFEST_DIGEST_MISMATCH.to_string(),
                        ));
                    }
                }
                Ok(None) => {
                    issues.push(OtaVerifyIssue::new(
                        OTA_VERIFY_SEVERITY_ERROR.to_string(),
                        chan_scope.clone(),
                        format!(
                            "{OTA_ERR_RELEASE_MISSING}: active seq={}",
                            ptr.get_active_release_seq()
                        ),
                    ));
                }
                Err(err) => {
                    issues.push(OtaVerifyIssue::new(
                        OTA_VERIFY_SEVERITY_ERROR.to_string(),
                        chan_scope.clone(),
                        err.to_string(),
                    ));
                }
            }
            let tracks_dir: PathBuf = self
                .get_root()
                .join(STORE_DIR_CHANNELS)
                .join(project)
                .join(channel)
                .join(STORE_DIR_TRACKS);
            if tracks_dir.is_dir() {
                for track_entry_res in fs::read_dir(&tracks_dir)? {
                    let track_entry: DirEntry = track_entry_res?;
                    if !track_entry.path().is_file() {
                        continue;
                    }
                    let Ok(raw_track) = fs::read_to_string(track_entry.path()) else {
                        continue;
                    };
                    let Ok(track_ptr) = from_str::<ChannelPointer>(&raw_track) else {
                        continue;
                    };
                    match self.read_release_manifest(
                        project,
                        channel,
                        track_ptr.get_active_release_seq(),
                    ) {
                        Ok(Some(track_manifest)) => {
                            let track_sha: String =
                                track_manifest.manifest_sha256().unwrap_or_default();
                            if !DynamicCrypto::constant_time_eq(
                                track_sha.as_bytes(),
                                track_ptr.get_manifest_sha256().as_bytes(),
                            ) {
                                issues.push(OtaVerifyIssue::new(
                                    OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                    format!("{chan_scope}/track:{}", track_ptr.get_track()),
                                    OTA_ERR_MANIFEST_DIGEST_MISMATCH.to_string(),
                                ));
                            }
                        }
                        _ => {
                            issues.push(OtaVerifyIssue::new(
                                OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                format!("{chan_scope}/track:{}", track_ptr.get_track()),
                                format!(
                                    "{OTA_ERR_RELEASE_MISSING}: track seq={}",
                                    track_ptr.get_active_release_seq()
                                ),
                            ));
                        }
                    }
                }
            }
            let seqs_to_check: Vec<u64> = if let Some(explicit_seq) = config.get_release_seq() {
                vec![explicit_seq]
            } else if config.get_all_releases() {
                self.list_release_sequences(project, channel)?
            } else {
                vec![ptr.get_active_release_seq()]
            };
            for seq in seqs_to_check.into_iter() {
                let rel_scope: String = format!("{chan_scope}#{seq}");
                let manifest: ReleaseManifest =
                    match self.read_release_manifest(project, channel, seq) {
                        Ok(Some(loaded)) => loaded,
                        Ok(None) => {
                            issues.push(OtaVerifyIssue::new(
                                OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                rel_scope,
                                OTA_ERR_RELEASE_MISSING.to_string(),
                            ));
                            continue;
                        }
                        Err(err) => {
                            issues.push(OtaVerifyIssue::new(
                                OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                rel_scope,
                                err.to_string(),
                            ));
                            continue;
                        }
                    };
                releases_checked += 1;
                if manifest.get_signature().trim().is_empty() {
                    issues.push(OtaVerifyIssue::new(
                        OTA_VERIFY_SEVERITY_ERROR.to_string(),
                        rel_scope.clone(),
                        OTA_ERR_UNSIGNED_MANIFEST.to_string(),
                    ));
                } else if let Some(key_bytes) = verify_key {
                    match manifest.verify_signature(key_bytes) {
                        Ok(()) => {
                            signatures_verified += 1;
                        }
                        Err(err) => {
                            issues.push(OtaVerifyIssue::new(
                                OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                rel_scope.clone(),
                                err.to_string(),
                            ));
                        }
                    }
                }
                if let Some(rollback_seq) = manifest.rollback_of_seq()
                    && self
                        .read_release_manifest(project, channel, rollback_seq)
                        .ok()
                        .flatten()
                        .is_none()
                {
                    issues.push(OtaVerifyIssue::new(
                        OTA_VERIFY_SEVERITY_ERROR.to_string(),
                        rel_scope.clone(),
                        format!("{OTA_ERR_ROLLBACK_TARGET_BROKEN}: seq={rollback_seq}"),
                    ));
                }
                for (art_key, artifact) in manifest.get_artifacts().iter() {
                    let sha: &str = artifact.get_sha256().as_str();
                    let blob_scope: String = format!("{rel_scope}/{art_key}");
                    if !DynamicCrypto::is_valid_sha256_hex(sha) {
                        issues.push(OtaVerifyIssue::new(
                            OTA_VERIFY_SEVERITY_ERROR.to_string(),
                            blob_scope,
                            format!("{ERR_BLOB_INTEGRITY}: invalid sha256 `{sha}`"),
                        ));
                        continue;
                    }
                    match self.read_blob(sha) {
                        Ok(Some(bytes)) => {
                            if artifact.get_size_bytes() > 0
                                && (bytes.len() as u64) != artifact.get_size_bytes()
                            {
                                issues.push(OtaVerifyIssue::new(
                                    OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                    blob_scope.clone(),
                                    format!(
                                        "{OTA_ERR_SIZE_MISMATCH}: expected {}, got {}",
                                        artifact.get_size_bytes(),
                                        bytes.len()
                                    ),
                                ));
                            }
                            let actual: String = DynamicCrypto::sha256_hex(&bytes);
                            if !DynamicCrypto::constant_time_eq(actual.as_bytes(), sha.as_bytes()) {
                                issues.push(OtaVerifyIssue::new(
                                    OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                    blob_scope,
                                    format!("{ERR_BLOB_INTEGRITY}: expected {sha}, got {actual}"),
                                ));
                            } else {
                                let _: bool = verified_blobs.insert(sha.to_string());
                            }
                        }
                        Ok(None) => {
                            issues.push(OtaVerifyIssue::new(
                                OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                blob_scope,
                                format!("{ERR_BLOB_INTEGRITY}: missing `{sha}`"),
                            ));
                        }
                        Err(err) => {
                            issues.push(OtaVerifyIssue::new(
                                OTA_VERIFY_SEVERITY_ERROR.to_string(),
                                blob_scope,
                                err.to_string(),
                            ));
                        }
                    }
                }
            }
        }
        let valid: bool = issues
            .iter()
            .all(|issue: &OtaVerifyIssue| issue.get_severity() != OTA_VERIFY_SEVERITY_ERROR);
        Ok(OtaVerifyReport::new(
            self.get_root().display().to_string(),
            valid,
            channels_checked,
            releases_checked,
            signatures_verified,
            verified_blobs.len(),
            issues,
        ))
    }

    /// Compares two persisted release sequences (`from_seq` -> `to_seq`) for `(project, channel)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical project identifier.
    /// - `&str` - Release channel name.
    /// - `u64` - Base release sequence number.
    /// - `u64` - Target release sequence number.
    ///
    /// # Returns
    ///
    /// - `io::Result<OtaReleaseDiff>` - Structured metadata, route, and artifact size diff.
    pub fn diff_releases(
        &self,
        project: &str,
        channel: &str,
        from_seq: u64,
        to_seq: u64,
    ) -> io::Result<OtaReleaseDiff> {
        validate_store_identifier(project)?;
        validate_store_identifier(channel)?;
        let Some(from_manifest) = self.read_release_manifest(project, channel, from_seq)? else {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("{OTA_ERR_RELEASE_MISSING}: seq={from_seq}"),
            ));
        };
        let Some(to_manifest) = self.read_release_manifest(project, channel, to_seq)? else {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("{OTA_ERR_RELEASE_MISSING}: seq={to_seq}"),
            ));
        };
        let from_sha: String = from_manifest.manifest_sha256().unwrap_or_default();
        let to_sha: String = to_manifest.manifest_sha256().unwrap_or_default();
        let affected_routes: Vec<String> = to_manifest.affected_routes_since(Some(&from_manifest));
        let mut added_routes: Vec<String> = Vec::new();
        let mut removed_routes: Vec<String> = Vec::new();
        for route_key in to_manifest.get_routes().keys() {
            if !from_manifest.get_routes().contains_key(route_key) {
                added_routes.push(route_key.clone());
            }
        }
        for route_key in from_manifest.get_routes().keys() {
            if !to_manifest.get_routes().contains_key(route_key) {
                removed_routes.push(route_key.clone());
            }
        }
        let mut all_art_keys: BTreeSet<String> = BTreeSet::new();
        for key in from_manifest.get_artifacts().keys() {
            let _: bool = all_art_keys.insert(key.clone());
        }
        for key in to_manifest.get_artifacts().keys() {
            let _: bool = all_art_keys.insert(key.clone());
        }
        let mut artifact_diffs: Vec<OtaArtifactDiff> = Vec::new();
        let mut total_from_bytes: u64 = 0;
        let mut total_to_bytes: u64 = 0;
        for art_key in all_art_keys.into_iter() {
            let from_art: Option<&BlobArtifact> = from_manifest.get_artifacts().get(&art_key);
            let to_art: Option<&BlobArtifact> = to_manifest.get_artifacts().get(&art_key);
            let from_bytes: u64 = from_art.map(BlobArtifact::get_size_bytes).unwrap_or(0);
            let to_bytes: u64 = to_art.map(BlobArtifact::get_size_bytes).unwrap_or(0);
            total_from_bytes = total_from_bytes.saturating_add(from_bytes);
            total_to_bytes = total_to_bytes.saturating_add(to_bytes);
            let status: &str = match (from_art, to_art) {
                (None, Some(_)) => OTA_DIFF_ADDED,
                (Some(_), None) => OTA_DIFF_REMOVED,
                (Some(prev), Some(next)) if prev.get_sha256() != next.get_sha256() => {
                    OTA_DIFF_CHANGED
                }
                _ => OTA_DIFF_UNCHANGED,
            };
            let delta: i64 = (to_bytes as i64).saturating_sub(from_bytes as i64);
            artifact_diffs.push(OtaArtifactDiff::new(
                art_key,
                status.to_string(),
                from_art.map(|art: &BlobArtifact| art.get_sha256().clone()),
                to_art.map(|art: &BlobArtifact| art.get_sha256().clone()),
                from_bytes,
                to_bytes,
                delta,
            ));
        }
        let total_delta: i64 = (total_to_bytes as i64).saturating_sub(total_from_bytes as i64);
        let track_changed: bool = from_manifest.get_track() != to_manifest.get_track();
        let mut diff: OtaReleaseDiff = OtaReleaseDiff::default();
        let _: &mut OtaReleaseDiff = diff
            .set_project(project.to_string())
            .set_channel(channel.to_string())
            .set_from_seq(from_seq)
            .set_to_seq(to_seq)
            .set_from_track(from_manifest.get_track().clone())
            .set_to_track(to_manifest.get_track().clone())
            .set_track_changed(track_changed)
            .set_from_delivery_mode(format!("{:?}", from_manifest.get_delivery_mode()))
            .set_to_delivery_mode(format!("{:?}", to_manifest.get_delivery_mode()))
            .set_from_manifest_sha256(from_sha)
            .set_to_manifest_sha256(to_sha)
            .set_rollback_of(to_manifest.rollback_of_seq())
            .set_affected_routes(affected_routes)
            .set_added_routes(added_routes)
            .set_removed_routes(removed_routes)
            .set_artifact_diffs(artifact_diffs)
            .set_total_from_bytes(total_from_bytes)
            .set_total_to_bytes(total_to_bytes)
            .set_total_size_delta_bytes(total_delta);
        Ok(diff)
    }

    /// Safely garbage-collects unreferenced historical releases, orphan blobs, and stale staging directories while preserving active pointers, track pointers, rollback targets, and the latest `keep_releases` sequences per channel.
    ///
    /// # Arguments
    ///
    /// - `&OtaGcConfig` - Retention count, dry-run flag, and staging prune toggle.
    ///
    /// # Returns
    ///
    /// - `io::Result<OtaGcReport>` - Summary of kept and reclaimed artifacts.
    pub fn gc(&self, config: &OtaGcConfig) -> io::Result<OtaGcReport> {
        let _lock: UpdateWriterLockGuard = self.acquire_writer_lock()?;
        let keep_count: usize = config.get_keep_releases().max(1);
        let mut channel_pairs: BTreeSet<(String, String)> = BTreeSet::new();
        for ptr in self.list_active_pointers()?.into_iter() {
            let _: bool =
                channel_pairs.insert((ptr.get_project().clone(), ptr.get_channel().clone()));
        }
        let releases_root: PathBuf = self.get_root().join(STORE_DIR_RELEASES);
        if releases_root.is_dir() {
            for proj_res in fs::read_dir(&releases_root)? {
                let proj_entry: DirEntry = proj_res?;
                if !proj_entry.path().is_dir() {
                    continue;
                }
                let proj_name: String = proj_entry.file_name().to_string_lossy().into_owned();
                for chan_res in fs::read_dir(proj_entry.path())? {
                    let chan_entry: DirEntry = chan_res?;
                    if chan_entry.path().is_dir() {
                        let chan_name: String =
                            chan_entry.file_name().to_string_lossy().into_owned();
                        let _: bool = channel_pairs.insert((proj_name.clone(), chan_name));
                    }
                }
            }
        }
        let mut releases_kept: usize = 0;
        let mut releases_removed: usize = 0;
        let mut live_blobs: BTreeSet<String> = BTreeSet::new();
        let mut bytes_reclaimed: u64 = 0;
        let mut removed_paths: Vec<String> = Vec::new();
        for (project, channel) in channel_pairs.into_iter() {
            let mut seqs: Vec<u64> = self.list_release_sequences(&project, &channel)?;
            seqs.sort_unstable_by(|left: &u64, right: &u64| right.cmp(left));
            let mut protected: BTreeSet<u64> = BTreeSet::new();
            for seq in seqs.iter().take(keep_count) {
                let _: bool = protected.insert(*seq);
            }
            if let Some(active_ptr) = self.read_channel_pointer(&project, &channel)? {
                let _: bool = protected.insert(active_ptr.get_active_release_seq());
            }
            let tracks_dir: PathBuf = self
                .get_root()
                .join(STORE_DIR_CHANNELS)
                .join(&project)
                .join(&channel)
                .join(STORE_DIR_TRACKS);
            if tracks_dir.is_dir() {
                for track_res in fs::read_dir(&tracks_dir)? {
                    let track_entry: DirEntry = track_res?;
                    if track_entry.path().is_file()
                        && let Ok(raw) = fs::read_to_string(track_entry.path())
                        && let Ok(track_ptr) = from_str::<ChannelPointer>(&raw)
                    {
                        let _: bool = protected.insert(track_ptr.get_active_release_seq());
                    }
                }
            }
            let mut worklist: Vec<u64> = protected.iter().copied().collect();
            while let Some(seq) = worklist.pop() {
                if let Ok(Some(manifest)) = self.read_release_manifest(&project, &channel, seq)
                    && let Some(rb_seq) = manifest.rollback_of_seq()
                    && protected.insert(rb_seq)
                {
                    worklist.push(rb_seq);
                }
            }
            for seq in seqs.into_iter() {
                let rel_path: PathBuf = self.release_manifest_path(&project, &channel, seq);
                if protected.contains(&seq) {
                    releases_kept += 1;
                    if let Ok(Some(manifest)) = self.read_release_manifest(&project, &channel, seq)
                    {
                        for artifact in manifest.get_artifacts().values() {
                            let _: bool = live_blobs.insert(artifact.get_sha256().clone());
                        }
                        for route in manifest.get_routes().values() {
                            for hash in route.get_transitive_hashes().iter() {
                                let _: bool = live_blobs.insert(hash.clone());
                            }
                        }
                    }
                } else {
                    let file_bytes: u64 = fs::metadata(&rel_path)
                        .map(|meta: Metadata| meta.len())
                        .unwrap_or(0);
                    bytes_reclaimed = bytes_reclaimed.saturating_add(file_bytes);
                    releases_removed += 1;
                    removed_paths.push(rel_path.display().to_string());
                    if !config.get_dry_run() {
                        let _: io::Result<()> = fs::remove_file(&rel_path);
                    }
                }
            }
        }
        let mut blobs_kept: usize = 0;
        let mut blobs_removed: usize = 0;
        let blobs_dir: PathBuf = self.get_root().join(STORE_DIR_BLOBS).join(STORE_DIR_SHA256);
        if blobs_dir.is_dir() {
            for entry_res in fs::read_dir(&blobs_dir)? {
                let entry: DirEntry = entry_res?;
                let path: PathBuf = entry.path();
                if !path.is_file() {
                    continue;
                }
                let sha_name: String = entry.file_name().to_string_lossy().into_owned();
                if live_blobs.contains(&sha_name) {
                    blobs_kept += 1;
                } else {
                    let blob_bytes: u64 = entry
                        .metadata()
                        .map(|meta: Metadata| meta.len())
                        .unwrap_or(0);
                    bytes_reclaimed = bytes_reclaimed.saturating_add(blob_bytes);
                    blobs_removed += 1;
                    removed_paths.push(path.display().to_string());
                    if !config.get_dry_run() {
                        let _: io::Result<()> = fs::remove_file(&path);
                    }
                }
            }
        }
        let mut staging_dirs_removed: usize = 0;
        if config.get_prune_staging() {
            let staging_root: PathBuf = self.get_root().join(STORE_DIR_STAGING);
            if staging_root.is_dir() {
                for entry_res in fs::read_dir(&staging_root)? {
                    let entry: DirEntry = entry_res?;
                    let path: PathBuf = entry.path();
                    let dir_bytes: u64 = dir_total_bytes(&path);
                    bytes_reclaimed = bytes_reclaimed.saturating_add(dir_bytes);
                    staging_dirs_removed += 1;
                    removed_paths.push(path.display().to_string());
                    if !config.get_dry_run() {
                        if path.is_dir() {
                            let _: io::Result<()> = fs::remove_dir_all(&path);
                        } else {
                            let _: io::Result<()> = fs::remove_file(&path);
                        }
                    }
                }
            }
        }
        removed_paths.sort();
        let mut report: OtaGcReport = OtaGcReport::default();
        let _: &mut OtaGcReport = report
            .set_store_root(self.get_root().display().to_string())
            .set_dry_run(config.get_dry_run())
            .set_releases_kept(releases_kept)
            .set_releases_removed(releases_removed)
            .set_blobs_kept(blobs_kept)
            .set_blobs_removed(blobs_removed)
            .set_staging_dirs_removed(staging_dirs_removed)
            .set_bytes_reclaimed(bytes_reclaimed)
            .set_removed_paths(removed_paths);
        Ok(report)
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
        let (shutdown_tx, _): (Sender<bool>, Receiver<bool>) = watch::channel(false);
        Self {
            store,
            sse_hub,
            sse_config,
            proxy_base: String::new(),
            default_scope: None,
            dispatched_seqs: Arc::new(RwLock::new(HashMap::new())),
            server_url: Arc::new(RwLock::new(String::new())),
            advertised_urls: Arc::new(RwLock::new(Vec::new())),
            running: Arc::new(AtomicBool::new(true)),
            shutdown_tx: Arc::new(shutdown_tx),
        }
    }

    /// Records the bound server primary URL and advertised alias URLs stamped onto emitted SSE events and `/healthz`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared server state reference.
    /// - `String` - Primary canonical local HTTP base URL.
    /// - `Vec<String>` - All advertised HTTP/HTTPS base URLs reachable for this server.
    pub fn set_server_identity(&self, primary_url: String, aliases: Vec<String>) {
        let Self {
            server_url,
            advertised_urls,
            ..
        } = self;
        if let Some(mut guard) = SafeSync::rwlock_write(server_url) {
            *guard = primary_url;
        }
        if let Some(mut guard) = SafeSync::rwlock_write(advertised_urls) {
            *guard = aliases;
        }
    }

    /// Returns the primary canonical HTTP base URL announced by this server.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared server state reference.
    ///
    /// # Returns
    ///
    /// - `String` - Primary HTTP base URL.
    #[must_use]
    pub fn server_url(&self) -> String {
        let Self { server_url, .. } = self;
        SafeSync::rwlock_read(server_url)
            .map(|guard: RwLockReadGuard<'_, String>| guard.clone())
            .unwrap_or_default()
    }

    /// Returns all advertised HTTP/HTTPS base URLs reachable for this server.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared server state reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Advertised server URLs.
    #[must_use]
    pub fn advertised_urls(&self) -> Vec<String> {
        let Self {
            advertised_urls, ..
        } = self;
        SafeSync::rwlock_read(advertised_urls)
            .map(|guard: RwLockReadGuard<'_, Vec<String>>| guard.clone())
            .unwrap_or_default()
    }

    /// Configures an optional default 3-tier update scope negotiated when clients omit `?scope=` and `?abi=`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source server state.
    /// - `Option<UpdateScopeArg>` - Optional default update scope (`component`, `page`, or `app`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated server state.
    #[must_use]
    pub fn with_default_scope(mut self, default_scope: Option<UpdateScopeArg>) -> Self {
        let Self {
            default_scope: slot,
            ..
        } = &mut self;
        *slot = default_scope;
        self
    }

    /// Returns the optional default 3-tier update scope configured on the server.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Server state reference.
    ///
    /// # Returns
    ///
    /// - `Option<UpdateScopeArg>` - Configured default scope, or `None`.
    #[must_use]
    pub fn default_scope(&self) -> Option<UpdateScopeArg> {
        let Self { default_scope, .. } = self;
        *default_scope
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

    /// Signals the background pointer watcher and all live SSE streams to stop cleanly.
    pub fn stop(&self) {
        let Self {
            running,
            shutdown_tx,
            ..
        } = self;
        running.store(false, Ordering::Release);
        let _: Result<(), SendError<bool>> = shutdown_tx.send(true);
    }

    /// Subscribes to the server's graceful shutdown notification channel.
    ///
    /// # Returns
    ///
    /// - `Receiver<bool>` - Shutdown watch receiver yielding `true` once stopped.
    #[must_use]
    pub(crate) fn subscribe_shutdown(&self) -> Receiver<bool> {
        let Self { shutdown_tx, .. } = self;
        shutdown_tx.subscribe()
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
            let Some(seq_guard): Option<RwLockReadGuard<'_, HashMap<(String, String), u64>>> =
                SafeSync::rwlock_read(dispatched_seqs)
            else {
                continue;
            };
            let last_sent: u64 = seq_guard.get(&key).copied().unwrap_or(0);
            drop(seq_guard);
            if ptr.get_active_release_seq() <= last_sent {
                continue;
            }
            let Ok(events) = store.read_events_after(&key.0, &key.1, last_sent) else {
                continue;
            };
            let topic: String = sse_topic_for_channel(&key.0, &key.1);
            let mut max_dispatched: u64 = last_sent;
            let primary_url: String = self.server_url();
            let advertised: Vec<String> = self.advertised_urls();
            for rec in events.into_iter() {
                let mut enriched: ReleaseActivatedEvent = rec.get_event().clone();
                if !primary_url.is_empty() {
                    let _: &mut ReleaseActivatedEvent =
                        enriched.set_server_url(primary_url.clone());
                }
                if !advertised.is_empty() {
                    let _: &mut ReleaseActivatedEvent =
                        enriched.set_advertised_urls(advertised.clone());
                }
                if let Ok(json) = to_string(&enriched) {
                    let sse_ev: SseEvent = SseEvent::new(json)
                        .with_id(rec.get_event_id().to_string())
                        .with_event(SSE_EVENT_RELEASE_ACTIVATED);
                    let _: Result<u64, SseError> = sse_hub.publish(topic.as_str(), sse_ev);
                    if rec.get_event_id() > max_dispatched {
                        max_dispatched = rec.get_event_id();
                    }
                }
            }
            if max_dispatched > last_sent {
                let Some(mut guard): Option<RwLockWriteGuard<'_, HashMap<(String, String), u64>>> =
                    SafeSync::rwlock_write(dispatched_seqs)
                else {
                    continue;
                };
                let _: Option<u64> = guard.insert(key, max_dispatched);
            }
        }
    }
}

/// Lifecycle control methods on `UpdateServerHandle`.
#[cfg(feature = "update-server")]
/// Inherent implementation of [`UpdateServerHandle`].
impl UpdateServerHandle {
    /// Returns the originally requested TCP port before automatic occupied-port fallback.
    ///
    /// # Returns
    ///
    /// - `u16` - Requested TCP port.
    #[must_use]
    pub fn requested_port(&self) -> u16 {
        let Self { requested_port, .. } = *self;
        requested_port
    }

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

    /// Returns a reference to the backing `UpdateServerState`.
    ///
    /// # Returns
    ///
    /// - `&UpdateServerState` - Shared update server state.
    #[must_use]
    pub fn state(&self) -> &UpdateServerState {
        let Self { state, .. } = self;
        state.as_ref()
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
        let mut rep: UpdateServerReport = UpdateServerReport::new(
            self.store().get_root().display().to_string(),
            self.url(),
            UPDATE_ROUTE_MANIFEST.to_string(),
            UPDATE_ROUTE_BLOB.to_string(),
            UPDATE_ROUTE_EVENTS.to_string(),
            once,
        );
        let _: &mut UpdateServerReport = rep
            .set_requested_port(self.requested_port())
            .set_bound_port(self.address().port())
            .set_advertised_urls(self.state().advertised_urls());
        rep
    }

    /// Gracefully shuts down the Hyperlane server, active SSE streams, pointer watcher, and Tokio runtime.
    pub fn shutdown(&mut self) {
        let Self {
            address,
            state,
            control,
            runtime,
            ..
        } = self;
        state.stop();
        unregister_server_state_for_addr(*address);
        if let (Some(ctrl), Some(runtime_ref)) = (control.take(), runtime.take()) {
            runtime_ref.block_on(async move {
                ctrl.shutdown().await;
                let _: Result<(), Elapsed> = timeout(Duration::from_secs(3), ctrl.wait()).await;
            });
            runtime_ref.shutdown_timeout(Duration::from_secs(1));
        } else if let Some(runtime_ref) = runtime.take() {
            runtime_ref.shutdown_timeout(Duration::from_secs(1));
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
            .and_then(|protocol_raw: String| protocol_raw.parse::<u32>().ok())
            .unwrap_or(DYNAMIC_PROTOCOL_VERSION_V1);
        let scope_raw: Option<String> = ctx.get_request().try_get_query_front(QUERY_KEY_SCOPE);
        let abi_raw: Option<String> = ctx.get_request().try_get_query_front(QUERY_KEY_ABI);
        let (requested_scope, host_abi): (Option<UpdateScopeArg>, u32) =
            match resolve_manifest_scope_abi(
                scope_raw.as_deref(),
                abi_raw.as_deref(),
                state.default_scope(),
            ) {
                Ok(pair) => pair,
                Err(reason) => {
                    return send_hyperlane_bytes(
                        stream,
                        ctx,
                        409,
                        UPDATE_MIME_JSON,
                        encode_json_error_body(OTA_ERR_INCOMPATIBLE_CODE, &reason),
                    )
                    .await;
                }
            };
        let mode_raw: Option<String> = ctx.get_request().try_get_query_front(QUERY_KEY_MODE);
        let mode: DeliveryChannelMode = parse_delivery_mode_token(mode_raw.as_deref());
        let mut neg: ClientNegotiation = ClientNegotiation::new(protocol, host_abi, mode);
        if let Some(track) = ctx.get_request().try_get_query_front(QUERY_KEY_TRACK)
            && !track.is_empty()
        {
            let _: &mut ClientNegotiation = neg.set_preferred_track(Some(track));
        }
        match state.store().read_compatible_manifest_for_scope(
            &project,
            &channel,
            &neg,
            requested_scope,
        ) {
            Ok(Ok(manifest)) => {
                let etag: String = manifest.manifest_sha256().unwrap_or_default();
                let resolved_scope: &str = infer_manifest_scope(&manifest, requested_scope);
                let if_none_match: Option<String> = ctx
                    .get_request()
                    .try_get_header_front(UPDATE_HDR_IF_NONE_MATCH_LOWER);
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
                    .set_header(UPDATE_HDR_ETAG, format!("\"{etag}\""))
                    .set_header(UPDATE_HDR_X_UPDATE_SCOPE, resolved_scope)
                    .set_header(UPDATE_HDR_X_HOST_ABI, host_abi.to_string());
                if let Some(base) = resolved_proxy_base {
                    let _: &mut Response = resp.set_header(UPDATE_HDR_X_PROXY_BASE, base);
                }
                if etag_matches_if_none_match(if_none_match.as_deref(), &etag) {
                    return send_hyperlane_bytes(stream, ctx, 304, UPDATE_MIME_JSON, Vec::new())
                        .await;
                }
                let body: Vec<u8> = to_vec(&manifest).unwrap_or_default();
                send_hyperlane_bytes(stream, ctx, 200, UPDATE_MIME_JSON, body).await
            }
            Ok(Err(reason)) => {
                send_hyperlane_bytes(
                    stream,
                    ctx,
                    409,
                    UPDATE_MIME_JSON,
                    encode_json_error_body(OTA_ERR_INCOMPATIBLE_CODE, &reason),
                )
                .await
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
        if !DynamicCrypto::is_valid_sha256_hex(&sha256) {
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
        let if_none_match: Option<String> = ctx
            .get_request()
            .try_get_header_front(UPDATE_HDR_IF_NONE_MATCH_LOWER);
        let range_hdr: Option<String> = ctx
            .get_request()
            .try_get_header_front(UPDATE_HDR_RANGE_LOWER);
        let accept_encoding: Option<String> = ctx
            .get_request()
            .try_get_header_front(UPDATE_HDR_ACCEPT_ENCODING_LOWER);
        if range_hdr.is_none()
            && accept_encoding_allows_gzip(accept_encoding.as_deref())
            && let Ok(Some(gz_bytes)) = state.store().read_blob_gzip(&sha256)
        {
            let gz_etag: String = format!("{sha256}{OTA_GZIP_ETAG_SUFFIX}");
            ctx.get_mut_response()
                .set_header(CACHE_CONTROL, UPDATE_CACHE_IMMUTABLE)
                .set_header(UPDATE_HDR_ETAG, format!("\"{gz_etag}\""))
                .set_header(UPDATE_HDR_VARY, UPDATE_VAL_VARY_ACCEPT_ENCODING)
                .set_header(UPDATE_HDR_ACCEPT_RANGES, UPDATE_HDR_BYTES);
            if etag_matches_if_none_match(if_none_match.as_deref(), &gz_etag)
                || etag_matches_if_none_match(if_none_match.as_deref(), &sha256)
            {
                ctx.get_mut_response()
                    .set_header(UPDATE_HDR_CONTENT_ENCODING, UPDATE_VAL_ENCODING_GZIP);
                return send_hyperlane_bytes(stream, ctx, 304, UPDATE_MIME_OCTET, Vec::new()).await;
            }
            return send_hyperlane_precompressed_bytes(
                stream,
                ctx,
                200,
                UPDATE_MIME_OCTET,
                UPDATE_VAL_ENCODING_GZIP,
                gz_bytes,
            )
            .await;
        }
        let total_len: usize = blob_bytes.len();
        ctx.get_mut_response()
            .set_header(CACHE_CONTROL, UPDATE_CACHE_IMMUTABLE)
            .set_header(UPDATE_HDR_ETAG, format!("\"{sha256}\""))
            .set_header(UPDATE_HDR_VARY, UPDATE_VAL_VARY_ACCEPT_ENCODING)
            .set_header(UPDATE_HDR_ACCEPT_RANGES, UPDATE_HDR_BYTES);
        if etag_matches_if_none_match(if_none_match.as_deref(), &sha256) {
            return send_hyperlane_bytes(stream, ctx, 304, UPDATE_MIME_OCTET, Vec::new()).await;
        }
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
        let last_event_id_num: Option<u64> = last_event_id
            .as_deref()
            .and_then(|raw: &str| raw.trim().parse::<u64>().ok());
        let initial_last_event_id: u64 = last_event_id_num.unwrap_or(0);
        let replay_events: Vec<StoredReleaseEvent> = match last_event_id_num {
            Some(cursor) => state
                .store()
                .read_events_after(&project, &channel, cursor)
                .unwrap_or_default(),
            None => Vec::new(),
        };
        let _: Result<(), SseError> = serve_release_sse_stream(
            stream,
            ctx,
            replay_events,
            initial_last_event_id,
            subscription,
            &state,
        )
        .await;
        stream.set_closed(true);
        Status::Reject
    }
}

/// Hyperlane `ServerHook` serving JSON health and store status diagnostics at `GET /healthz`.
#[cfg(feature = "update-server")]
/// Implements [`ServerHook`] for [`HealthRouteHook`].
impl ServerHook for HealthRouteHook {
    /// Constructs a stateless `HealthRouteHook`.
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

    /// Serves a JSON health summary including backing store blob and channel counts.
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
        let payload: Vec<u8> = match build_health_response(state.store(), state.is_running()) {
            Ok(mut health) => {
                let _: &mut UpdateHealthResponse = health
                    .set_server_url(state.server_url())
                    .set_advertised_urls(state.advertised_urls());
                to_vec(&health).unwrap_or_default()
            }
            Err(_) => {
                return send_hyperlane_bytes(
                    stream,
                    ctx,
                    500,
                    UPDATE_MIME_JSON,
                    ERR_BODY_BAD_REQUEST.as_bytes().to_vec(),
                )
                .await;
            }
        };
        let _: &mut Response = ctx
            .get_mut_response()
            .set_header(CACHE_CONTROL, UPDATE_CACHE_NO_CACHE);
        send_hyperlane_bytes(stream, ctx, 200, UPDATE_MIME_JSON, payload).await
    }
}
