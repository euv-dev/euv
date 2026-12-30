use super::*;

/// Safe optional accessors for `ReleaseAssetSelection`.
impl ReleaseAssetSelection {
    /// Returns the matched native installer asset, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&ReleaseAsset>` - Matched installer asset.
    #[must_use]
    pub fn installer(&self) -> Option<&ReleaseAsset> {
        let Self { installer, .. } = self;
        installer.as_ref()
    }

    /// Returns the matched dynamic WASM asset, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&ReleaseAsset>` - Matched WASM asset.
    #[must_use]
    pub fn wasm(&self) -> Option<&ReleaseAsset> {
        let Self { wasm, .. } = self;
        wasm.as_ref()
    }

    /// Returns the matched `SHA256SUMS.txt` asset, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&ReleaseAsset>` - Matched checksums asset.
    #[must_use]
    pub fn checksums(&self) -> Option<&ReleaseAsset> {
        let Self { checksums, .. } = self;
        checksums.as_ref()
    }

    /// Returns `true` when at least one downloadable installer or dynamic WASM artifact matched the target.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a matching published artifact is available for download.
    #[must_use]
    pub fn has_downloadable_asset(&self) -> bool {
        self.installer().is_some() || self.wasm().is_some()
    }
}

/// Platform target detection and display helpers for `ReleaseTarget`.
impl ReleaseTarget {
    /// Installs the real host `ReleaseTarget` supplied via `GuestHostInit` so `ReleaseTarget::current()` inside `guest-wasm` reports the real host platform and CPU architecture instead of `Headless wasm32`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Real host platform, architecture, and simulator descriptor.
    pub fn set_guest_host_target(target: Self) {
        if let Some(mut guard) = SafeSync::rwlock_write(&GUEST_HOST_TARGET_OVERRIDE) {
            *guard = Some(target);
        }
    }

    /// Clears any runtime guest host target override so `ReleaseTarget::current()` reverts to compile-time target detection.
    pub fn clear_guest_host_target() {
        if let Some(mut guard) = SafeSync::rwlock_write(&GUEST_HOST_TARGET_OVERRIDE) {
            *guard = None;
        }
    }

    /// Returns any runtime guest host target override installed via `ReleaseTarget::set_guest_host_target`.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Active runtime host target override, or `None` when unset.
    #[must_use]
    pub(crate) fn guest_host_override() -> Option<Self> {
        SafeSync::rwlock_read(&GUEST_HOST_TARGET_OVERRIDE)
            .and_then(|guard: RwLockReadGuard<'_, Option<Self>>| guard.clone())
    }

    /// Returns the active target descriptor for the currently executing binary (honoring any `GuestHostInit` host override inside `guest-wasm`).
    ///
    /// # Returns
    ///
    /// - `Self` - Current OS, CPU architecture, and simulator flag.
    #[must_use]
    pub fn current() -> Self {
        current_release_target()
    }

    /// Formats a concise human-readable label such as `"MacOs arm64"` or `"Android aarch64"`.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted target label.
    #[must_use]
    pub fn label(&self) -> String {
        if self.get_is_simulator() {
            format!("{:?} {} (sim)", self.get_platform(), self.get_arch())
        } else {
            format!("{:?} {}", self.get_platform(), self.get_arch())
        }
    }
}

/// Parsing, comparison, and asset-selection helpers for `ReleaseInfo`.
impl ReleaseInfo {
    /// Parses a single GitHub REST API release JSON object payload.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw GitHub release JSON string.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed release metadata or error string.
    pub fn from_github_json(json_text: &str) -> Result<Self, String> {
        parse_github_release_json(json_text)
    }

    /// Parses a GitHub REST API `/releases` JSON array (or single release object fallback).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw GitHub releases JSON string.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<Self>, String>` - Parsed releases in feed order, or error string.
    pub fn from_github_releases_json(json_text: &str) -> Result<Vec<Self>, String> {
        parse_github_releases_json(json_text)
    }

    /// Selects the highest-version published, non-draft, non-prerelease release carrying at least one downloadable artifact for `target`.
    ///
    /// # Arguments
    ///
    /// - `&[Self]` - Candidate GitHub releases.
    /// - `&ReleaseTarget` - Target platform descriptor.
    ///
    /// # Returns
    ///
    /// - `Option<(Self, ReleaseAssetSelection)>` - Winning published release and matched assets, or `None`.
    #[must_use]
    pub fn select_latest_published(
        releases: &[Self],
        target: &ReleaseTarget,
    ) -> Option<(Self, ReleaseAssetSelection)> {
        select_latest_published_release(releases, target)
    }

    /// Returns `true` when `candidate` is strictly newer than `current` under SemVer comparison.
    ///
    /// # Arguments
    ///
    /// - `&str` - Current version string.
    /// - `&str` - Candidate release version or tag string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an upgrade is available.
    #[must_use]
    pub fn is_newer(current: &str, candidate: &str) -> bool {
        is_semver_newer(current, candidate)
    }

    /// Validates a semantic version string via `CompareVersion` and returns its normalized version string and packed monotonic code.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw semantic version or Git tag string.
    ///
    /// # Returns
    ///
    /// - `Option<(String, u64)>` - Normalized SemVer string and monotonic code when valid, or `None`.
    #[must_use]
    pub fn normalize_version(raw: &str) -> Option<(String, u64)> {
        let _: (&str, Option<&str>) = split_strict_semver(raw)?;
        let normalized: String = raw.trim().trim_start_matches(['v', 'V']).to_string();
        let code: u64 = semver_to_u64(raw);
        Some((normalized, code))
    }

    /// Encodes a SemVer string into a monotonic `u64` (`>= 1`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Version or Git tag string.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed numeric version.
    #[must_use]
    pub fn version_code(raw: &str) -> u64 {
        semver_to_u64(raw)
    }

    /// Formats a packed numeric version code from `version_code` back into a `major.minor.patch` string.
    ///
    /// # Arguments
    ///
    /// - `u64` - Packed numeric version code.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted semantic version string (for example `"0.73.30"`).
    #[must_use]
    pub fn format_version_code(code: u64) -> String {
        format_semver_code(code)
    }

    /// Parses a `SHA256SUMS.txt` document into a filename-to-digest map.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw checksums document text.
    ///
    /// # Returns
    ///
    /// - `BTreeMap<String, String>` - Lowercase SHA-256 hex digests keyed by filename.
    #[must_use]
    pub fn parse_sha256sums(text: &str) -> BTreeMap<String, String> {
        parse_sha256sums_text(text)
    }

    /// Selects the matching installer, WASM dynamic update, and checksum assets for `target`.
    ///
    /// # Arguments
    ///
    /// - `&ReleaseTarget` - Target platform descriptor.
    ///
    /// # Returns
    ///
    /// - `ReleaseAssetSelection` - Matched assets.
    #[must_use]
    pub fn select_assets(&self, target: &ReleaseTarget) -> ReleaseAssetSelection {
        select_release_assets_for_version(
            self.get_assets(),
            target,
            parse_semver_triple(self.get_version()),
        )
    }

    /// Formats a byte count into a compact human-readable label.
    ///
    /// # Arguments
    ///
    /// - `u64` - Byte count.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted byte size (`B`, `KB`, `MB`).
    #[must_use]
    pub fn format_bytes(bytes: u64) -> String {
        format_byte_size(bytes)
    }
}

/// Safe optional accessors and progress helpers for `ReleaseUpdateSnapshot`.
impl ReleaseUpdateSnapshot {
    /// Returns the parsed latest release metadata, if available.
    ///
    /// # Returns
    ///
    /// - `Option<&ReleaseInfo>` - Latest release descriptor.
    #[must_use]
    pub fn release(&self) -> Option<&ReleaseInfo> {
        let Self { release, .. } = self;
        release.as_ref()
    }

    /// Returns the active or most recent transfer artifact kind, if any.
    ///
    /// # Returns
    ///
    /// - `Option<ReleaseUpdateKind>` - Transfer artifact kind.
    #[must_use]
    pub fn active_kind(&self) -> Option<ReleaseUpdateKind> {
        let Self { active_kind, .. } = self;
        *active_kind
    }

    /// Returns the currently active effective semantic version (the hot-applied version when active, otherwise `current_version`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active effective semantic version string.
    #[must_use]
    pub fn effective_version(&self) -> &str {
        if self.get_full_app_wasm_active() || self.get_phase() == ReleaseUpdatePhase::AppliedWasm {
            if !self.get_active_wasm_version().is_empty() {
                return self.get_active_wasm_version().as_str();
            }
            let latest: &str = self.get_latest_version().as_str();
            if !latest.is_empty()
                && (self.get_wasm_version() == 0
                    || semver_to_u64(latest) == self.get_wasm_version())
            {
                return latest;
            }
        }
        self.get_current_version().as_str()
    }

    /// Returns normalized download progress in `0.0..=1.0`, or `0.0` when total size is unknown.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized download fraction.
    #[must_use]
    pub fn progress_fraction(&self) -> f32 {
        if matches!(
            self.get_phase(),
            ReleaseUpdatePhase::Verifying
                | ReleaseUpdatePhase::ReadyToInstall
                | ReleaseUpdatePhase::AppliedWasm
                | ReleaseUpdatePhase::Installing
        ) {
            return 1.0;
        }
        let total: u64 = self.get_total_bytes();
        if total == 0 {
            0.0
        } else {
            ((self.get_downloaded_bytes() as f64) / (total as f64)).clamp(0.0, 1.0) as f32
        }
    }

    /// Returns integer download percentage in `0..=100` when `total_bytes > 0`.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Percentage or `None` when indeterminate.
    #[must_use]
    pub fn progress_percent(&self) -> Option<u8> {
        let total: u64 = self.get_total_bytes();
        if matches!(
            self.get_phase(),
            ReleaseUpdatePhase::Verifying
                | ReleaseUpdatePhase::ReadyToInstall
                | ReleaseUpdatePhase::AppliedWasm
                | ReleaseUpdatePhase::Installing
        ) {
            return if total > 0 { Some(100) } else { None };
        }
        if total == 0 {
            None
        } else {
            let pct: u64 = self
                .get_downloaded_bytes()
                .saturating_mul(100)
                .checked_div(total)
                .unwrap_or(0)
                .min(100);
            Some(pct as u8)
        }
    }

    /// Returns `true` when a check, download, or verification is actively in progress.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the controller is currently busy.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        matches!(
            self.get_phase(),
            ReleaseUpdatePhase::Checking
                | ReleaseUpdatePhase::Downloading
                | ReleaseUpdatePhase::Verifying
        )
    }

    /// Returns `true` when a strictly newer published release with at least one matching target artifact is available over the effective running version.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a downloadable update is available.
    #[must_use]
    pub fn has_update(&self) -> bool {
        let is_blocked: bool = self
            .release()
            .is_some_and(|rel: &ReleaseInfo| rel.get_draft() || rel.get_prerelease());
        !is_blocked
            && self.get_selection().has_downloadable_asset()
            && is_semver_newer_than_effective(
                self.get_current_version(),
                self.get_wasm_version(),
                self.get_latest_version(),
            )
    }
}

/// Lifecycle, check, download, WASM apply, and installer launch methods for `ReleaseUpdateController`.
impl ReleaseUpdateController {
    /// Creates a new idle `ReleaseUpdateController` bound to `repo_slug` (`"owner/repo"`) and `current_version`.
    ///
    /// # Arguments
    ///
    /// - `String` - GitHub repository slug (for example `"euv-dev/euv"`).
    /// - `String` - Currently installed application semantic version.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle updater controller performing zero I/O until invoked.
    #[must_use]
    pub fn new(repo_slug: String, current_version: String) -> Self {
        let download_dir: PathBuf = default_updates_dir(&repo_slug);
        let notification_id: String = format!("update-{}", sanitize_path_segment(&repo_slug));
        let mut snapshot: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
        snapshot.set_current_version(current_version.clone());
        Self {
            repo_slug,
            current_version,
            api_base_url: RELEASE_GITHUB_API_BASE.to_string(),
            download_dir,
            target: current_release_target(),
            auto_install: true,
            notification_id,
            notification_target: String::new(),
            snapshot,
            #[cfg(not(target_arch = "wasm32"))]
            rx: None,
            #[cfg(not(target_arch = "wasm32"))]
            download_worker: None,
            #[cfg(target_arch = "wasm32")]
            web_queue: Rc::new(RefCell::new(Vec::new())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            last_notify_pct: None,
            last_notify_ms: 0,
            download_generation: 0,
            last_progress_ms: 0,
            backgrounded_download: None,
            guest_hot_swap: None,
            pending_guest_ready_notify: None,
            acknowledged_error_seq: 0,
            acknowledged_error_text: None,
            acknowledged_rollback_generation: 0,
            acknowledged_rollback_sig: None,
        }
    }

    /// Overrides the GitHub REST API base URL (useful for mirrors or local test servers).
    ///
    /// # Arguments
    ///
    /// - `String` - Base URL without trailing slash.
    pub fn set_api_base_url(&mut self, base_url: String) {
        let Self { api_base_url, .. } = self;
        *api_base_url = base_url.trim_end_matches('/').to_string();
    }

    /// Configures the deep-link URI navigated when the user taps an update progress notification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    /// - `String` - Target deep-link URI (for example `"euv://settings"`).
    pub fn set_notification_target(&mut self, target: String) {
        let Self {
            notification_target,
            ..
        } = self;
        *notification_target = target.trim().to_string();
    }

    /// Returns the configured deep-link URI attached to update progress notifications.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Updater controller reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Configured target URI (empty when unset).
    #[must_use]
    pub fn get_notification_target(&self) -> &str {
        let Self {
            notification_target,
            ..
        } = self;
        notification_target.as_str()
    }

    /// Overrides the local download staging directory.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Directory storing downloaded packages and staged `.wasm` updates.
    pub fn set_download_dir(&mut self, dir: PathBuf) {
        let Self {
            download_dir,
            guest_hot_swap,
            ..
        } = self;
        *download_dir = dir.clone();
        if let Some(mgr_rc) = guest_hot_swap.as_ref()
            && let Ok(mut mgr) = mgr_rc.try_borrow_mut()
        {
            mgr.persistence = Some(GuestPersistenceStore::new(dir));
            mgr.merge_persistence_quarantine();
        }
    }

    /// Binds a shared `GuestHotSwapManager` so downloaded ABI v2 Full-App `.wasm` updates stage off-thread and swap atomically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    /// - `Rc<RefCell<GuestHotSwapManager>>` - Shared Full-App WASM hot-swap manager.
    pub fn bind_guest_hot_swap(&mut self, manager: Rc<RefCell<GuestHotSwapManager>>) {
        let Self {
            download_dir,
            guest_hot_swap,
            snapshot,
            ..
        } = self;
        if let Ok(mut mgr) = manager.try_borrow_mut() {
            if mgr.persistence.is_none() {
                let store: GuestPersistenceStore = GuestPersistenceStore::new(download_dir.clone());
                if let Ok(persisted_versions) = store.list_versions()
                    && mgr.version_history.is_empty()
                {
                    mgr.version_history = persisted_versions;
                }
                mgr.persistence = Some(store);
            }
            mgr.merge_persistence_quarantine();
            snapshot.set_version_history(mgr.version_history());
            snapshot.set_active_source(mgr.active_source().to_string());
            snapshot.set_active_sha256(mgr.active_sha256().to_string());
            snapshot.set_quarantined_sha256s(mgr.quarantined_sha256s());
            snapshot.set_has_lkg_target(Self::has_rollback_target(&mgr));
        }
        *guest_hot_swap = Some(manager);
    }

    /// Returns `true` when `mgr` has either a warm LKG runtime or an unquarantined historical rollback candidate.
    ///
    /// # Arguments
    ///
    /// - `&GuestHotSwapManager` - Guest hot-swap manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether an actual non-builtin rollback target exists.
    #[must_use]
    fn has_rollback_target(mgr: &GuestHotSwapManager) -> bool {
        if mgr.lkg_depth() > 0 {
            return true;
        }
        let active_sha: &str = mgr.active_sha256();
        mgr.version_history()
            .iter()
            .any(|entry: &GuestVersionHistoryEntry| {
                !entry.get_active()
                    && !entry.get_sha256().is_empty()
                    && entry.get_sha256() != active_sha
                    && !mgr.is_quarantined(entry.get_sha256())
            })
    }

    /// Acknowledges the bound manager's current error and rollback state so stale faults never clobber fresh user actions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    /// - `bool` - When `true`, also clears `GuestHotSwapManager::last_error` so guest-side sync sees a clean error slot.
    fn acknowledge_guest_faults(&mut self, clear_mgr_error: bool) {
        let Self {
            guest_hot_swap,
            acknowledged_error_seq,
            acknowledged_error_text,
            acknowledged_rollback_generation,
            acknowledged_rollback_sig,
            ..
        } = self;
        if let Some(mgr_rc) = guest_hot_swap.as_ref()
            && let Ok(mut mgr) = mgr_rc.try_borrow_mut()
        {
            if clear_mgr_error {
                mgr.clear_last_error();
            }
            *acknowledged_error_seq = mgr.error_seq();
            *acknowledged_error_text = mgr.last_error().map(str::to_string);
            *acknowledged_rollback_generation = mgr.swap_generation();
            *acknowledged_rollback_sig = match mgr.get_state() {
                GuestHotSwapState::RolledBack { reason, .. } => {
                    Some((mgr.active_runtime().is_some(), reason.clone()))
                }
                _ => None,
            };
        }
    }

    /// Returns the unified ordered list of installed Full-App WASM versions from both GitHub Releases and Proxy sources.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Updater controller reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestVersionHistoryEntry>` - Ordered installed version history (newest first).
    #[must_use]
    pub fn version_history(&self) -> Vec<GuestVersionHistoryEntry> {
        let Self {
            guest_hot_swap,
            snapshot,
            ..
        } = self;
        if let Some(mgr_rc) = guest_hot_swap.as_ref()
            && let Ok(mgr) = mgr_rc.try_borrow()
        {
            return mgr.version_history();
        }
        snapshot.get_version_history().clone()
    }

    /// Manually switches or rolls back the active Full-App WASM runtime to an installed historical version by its lowercase SHA-256 digest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    /// - `&str` - Lowercase SHA-256 hex digest from `version_history()`.
    ///
    /// # Returns
    ///
    /// - `Result<ReleaseUpdateSnapshot, String>` - Updated snapshot once the target version has been staged for swap.
    pub fn switch_to_version(&mut self, sha256: &str) -> Result<ReleaseUpdateSnapshot, String> {
        let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = {
            let Self { guest_hot_swap, .. } = self;
            guest_hot_swap
                .clone()
                .ok_or_else(|| UPDATER_ERR_GUEST_STAGE_FAILED.to_string())?
        };
        let (target_entry, quarantined, has_lkg): (GuestVersionHistoryEntry, Vec<String>, bool) = {
            let mut mgr: RefMut<'_, GuestHotSwapManager> = mgr_rc
                .try_borrow_mut()
                .map_err(|_| UPDATER_ERR_GUEST_STAGE_FAILED.to_string())?;
            let entry: GuestVersionHistoryEntry =
                mgr.stage_version_by_sha256(sha256)
                    .map_err(|err: GuestRuntimeError| {
                        format!("{UPDATER_ERR_GUEST_STAGE_FAILED}: {err}")
                    })?;
            let q: Vec<String> = mgr.quarantined_sha256s();
            let lkg: bool = Self::has_rollback_target(&mgr);
            (entry, q, lkg)
        };
        self.acknowledge_guest_faults(true);
        let ver_str: String = target_entry.get_version().clone();
        let ver_u64: u64 = semver_to_u64(&ver_str);
        let size_bytes: u64 = target_entry.get_size_bytes();
        let history: Vec<GuestVersionHistoryEntry> = self.version_history();
        {
            let Self {
                snapshot,
                pending_guest_ready_notify,
                ..
            } = self;
            *pending_guest_ready_notify = Some(format!("Switched full-app .wasm to v{ver_str}"));
            snapshot.set_phase(ReleaseUpdatePhase::Verifying);
            if !ver_str.is_empty() {
                snapshot.set_active_wasm_version(ver_str.clone());
            }
            snapshot.set_wasm_version(ver_u64);
            if size_bytes > 0 {
                snapshot.set_downloaded_bytes(size_bytes);
                snapshot.set_total_bytes(size_bytes);
            }
            snapshot.set_full_app_wasm_active(true);
            snapshot.set_sha256_verified(false);
            snapshot.set_active_source(target_entry.get_source().clone());
            snapshot.set_active_sha256(target_entry.get_sha256().clone());
            snapshot.set_version_history(history);
            snapshot.set_quarantined_sha256s(quarantined);
            snapshot.set_has_lkg_target(has_lkg);
            snapshot.set_detail(format!("Switching full-app .wasm to v{ver_str}"));
            snapshot.set_error(String::new());
        }
        notify_frame_needed();
        Ok(self.snapshot())
    }

    /// Restores and stages a previously persisted ABI v2 Full-App `.wasm` update on cold start (honoring crash-loop quarantine and built-in semver auto-retire).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    ///
    /// # Returns
    ///
    /// - `Option<ReleaseUpdateSnapshot>` - Updated `AppliedWasm` snapshot when a verified persisted app was staged, or `None` when booting built-in native.
    pub fn restore_persisted_app_wasm(&mut self) -> Option<ReleaseUpdateSnapshot> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Self = self;
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (download_dir, current_ver, mgr_rc): (
                PathBuf,
                String,
                Rc<RefCell<GuestHotSwapManager>>,
            ) = {
                let Self {
                    download_dir,
                    current_version,
                    guest_hot_swap,
                    ..
                } = self;
                (
                    download_dir.clone(),
                    current_version.clone(),
                    guest_hot_swap.clone()?,
                )
            };
            let store: GuestPersistenceStore = GuestPersistenceStore::new(download_dir.clone());
            let (verify_key, auto_rollback, already_busy): (Option<Vec<u8>>, bool, bool) = mgr_rc
                .try_borrow()
                .ok()
                .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                    let busy: bool = mgr.is_staging()
                        || mgr.has_staged_ready()
                        || mgr.active_runtime().is_some();
                    (
                        mgr.signature_key.clone(),
                        mgr.get_config().get_auto_rollback(),
                        busy,
                    )
                })
                .unwrap_or((None, false, true));
            if already_busy {
                return None;
            }
            let meta_source: (String, String) = store
                .load_metadata()
                .ok()
                .flatten()
                .map(|meta: GuestPersistenceMetadata| (meta.active_source, meta.active_source_url))
                .unwrap_or_else(|| (GUEST_SOURCE_GITHUB.to_string(), String::new()));
            let decision: GuestBootDecision = store
                .prepare_cold_start_with_policy(&current_ver, verify_key.as_deref(), auto_rollback)
                .ok()?;
            let (version, sha256, signature, wasm_bytes, from_lkg): (
                String,
                String,
                String,
                Vec<u8>,
                bool,
            ) = match decision {
                GuestBootDecision::UseBuiltin => return None,
                GuestBootDecision::LoadActive {
                    version,
                    sha256,
                    signature,
                    wasm_bytes,
                } => (version, sha256, signature, wasm_bytes, false),
                GuestBootDecision::LoadLkg {
                    version,
                    sha256,
                    signature,
                    wasm_bytes,
                    ..
                } => (version, sha256, signature, wasm_bytes, true),
            };
            let byte_len: u64 = wasm_bytes.len() as u64;
            let byte_label: String = format_byte_size(byte_len);
            let local_path: String = if from_lkg {
                store.lkg_wasm_path().to_string_lossy().into_owned()
            } else {
                store.active_wasm_path().to_string_lossy().into_owned()
            };
            let sig_opt: Option<String> = (!signature.is_empty()).then_some(signature);
            let staged_ok: bool = if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
                let needs_rebind: bool = mgr
                    .persistence
                    .as_ref()
                    .map(|existing: &GuestPersistenceStore| {
                        existing.get_root_dir().as_path() != download_dir.as_path()
                    })
                    .unwrap_or(true);
                if needs_rebind {
                    if let Ok(persisted_versions) = store.list_versions()
                        && mgr.version_history.is_empty()
                    {
                        mgr.version_history = persisted_versions;
                    }
                    mgr.persistence = Some(store);
                    mgr.merge_persistence_quarantine();
                }
                mgr.stage_wasm_bytes_async_with_source(
                    wasm_bytes,
                    version.clone(),
                    Some(sha256.clone()),
                    sig_opt,
                    meta_source.0.clone(),
                    meta_source.1,
                )
                .is_ok()
            } else {
                false
            };
            if !staged_ok {
                return None;
            }
            let ver_u64: u64 = semver_to_u64(&version);
            let detail: String = if from_lkg {
                format!("Restored LKG full-app .wasm v{version} ({byte_label})")
            } else {
                format!("Restored persisted full-app .wasm v{version} ({byte_label})")
            };
            let history: Vec<GuestVersionHistoryEntry> = self.version_history();
            let (quarantined, has_lkg): (Vec<String>, bool) = mgr_rc
                .try_borrow()
                .ok()
                .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                    (mgr.quarantined_sha256s(), Self::has_rollback_target(&mgr))
                })
                .unwrap_or_else(|| (Vec::new(), false));
            {
                let Self { snapshot, .. } = self;
                snapshot.set_phase(ReleaseUpdatePhase::AppliedWasm);
                snapshot.set_latest_version(version.clone());
                snapshot.set_active_wasm_version(version);
                snapshot.set_active_kind(Some(ReleaseUpdateKind::WasmDynamic));
                snapshot.set_downloaded_bytes(byte_len);
                snapshot.set_total_bytes(byte_len);
                snapshot.set_local_path(local_path);
                snapshot.set_sha256_verified(!from_lkg);
                snapshot.set_wasm_version(ver_u64);
                snapshot.set_full_app_wasm_active(true);
                snapshot.set_active_source(meta_source.0);
                snapshot.set_active_sha256(sha256);
                snapshot.set_version_history(history);
                snapshot.set_quarantined_sha256s(quarantined);
                snapshot.set_has_lkg_target(has_lkg);
                snapshot.set_detail(detail);
                snapshot.set_error(String::new());
            }
            Some(self.snapshot())
        }
    }

    /// Rolls back the active Full-App `.wasm` update to the previous warm LKG version (or previous on-disk history entry after cold restart, else restores built-in native).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    ///
    /// # Returns
    ///
    /// - `Option<ReleaseUpdateSnapshot>` - Updated snapshot after rollback, or `None` when no guest was active.
    pub fn rollback_app_wasm(&mut self) -> Option<ReleaseUpdateSnapshot> {
        let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = {
            let Self { guest_hot_swap, .. } = self;
            guest_hot_swap.clone()?
        };
        let (rolled_warm, fallback_prev_entry, had_active): GuestRollbackProbe =
            if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
                let had: bool = mgr.active_runtime().is_some();
                if mgr.rollback_to_lkg_user().is_ok() {
                    let active_ver: String = mgr
                        .active_runtime()
                        .map(|rt: &GuestAppRuntime| rt.get_version().to_string())
                        .unwrap_or_default();
                    let active_sha: String = mgr.active_sha256().to_string();
                    let active_src: String = mgr.active_source().to_string();
                    let history: Vec<GuestVersionHistoryEntry> = mgr.version_history();
                    (
                        Some((active_ver, active_sha, active_src, history)),
                        None,
                        had,
                    )
                } else if had {
                    let cur_sha: String = mgr.active_sha256().to_string();
                    let history: Vec<GuestVersionHistoryEntry> = mgr.version_history();
                    let prev_sha_opt: Option<String> = history
                        .iter()
                        .position(|entry: &GuestVersionHistoryEntry| entry.get_sha256() == &cur_sha)
                        .and_then(|cur_idx: usize| {
                            history[cur_idx + 1..]
                                .iter()
                                .find(|entry: &&GuestVersionHistoryEntry| {
                                    !entry.get_sha256().is_empty()
                                        && !mgr.is_quarantined(entry.get_sha256())
                                })
                                .map(|entry: &GuestVersionHistoryEntry| entry.get_sha256().clone())
                        });
                    let staged_prev: Option<GuestVersionHistoryEntry> = prev_sha_opt
                        .and_then(|prev_sha: String| mgr.stage_version_by_sha256(&prev_sha).ok());
                    (None, staged_prev, had)
                } else {
                    (None, None, false)
                }
            } else {
                (None, None, false)
            };
        if let Some((lkg_ver, lkg_sha, lkg_src, history)) = rolled_warm {
            self.acknowledge_guest_faults(true);
            let (quarantined, has_lkg): (Vec<String>, bool) = mgr_rc
                .try_borrow()
                .ok()
                .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                    (mgr.quarantined_sha256s(), Self::has_rollback_target(&mgr))
                })
                .unwrap_or_else(|| (Vec::new(), false));
            let ver_u64: u64 = semver_to_u64(&lkg_ver);
            {
                let Self {
                    snapshot,
                    pending_guest_ready_notify,
                    ..
                } = self;
                *pending_guest_ready_notify = None;
                snapshot.set_phase(ReleaseUpdatePhase::AppliedWasm);
                snapshot.set_active_wasm_version(lkg_ver.clone());
                snapshot.set_wasm_version(ver_u64);
                snapshot.set_full_app_wasm_active(true);
                snapshot.set_sha256_verified(false);
                snapshot.set_active_sha256(lkg_sha);
                snapshot.set_active_source(lkg_src);
                snapshot.set_version_history(history);
                snapshot.set_quarantined_sha256s(quarantined);
                snapshot.set_has_lkg_target(has_lkg);
                snapshot.set_detail(format!("Rolled back full-app .wasm to LKG v{lkg_ver}"));
                snapshot.set_error(String::new());
            }
            notify_frame_needed();
            return Some(self.snapshot());
        }
        if let Some(prev_entry) = fallback_prev_entry {
            self.acknowledge_guest_faults(true);
            let (quarantined, has_lkg): (Vec<String>, bool) = mgr_rc
                .try_borrow()
                .ok()
                .map(|mgr: Ref<'_, GuestHotSwapManager>| {
                    (mgr.quarantined_sha256s(), Self::has_rollback_target(&mgr))
                })
                .unwrap_or_else(|| (Vec::new(), false));
            let prev_ver: String = prev_entry.get_version().clone();
            let prev_u64: u64 = semver_to_u64(&prev_ver);
            let prev_size: u64 = prev_entry.get_size_bytes();
            let history: Vec<GuestVersionHistoryEntry> = self.version_history();
            {
                let Self {
                    snapshot,
                    pending_guest_ready_notify,
                    ..
                } = self;
                *pending_guest_ready_notify =
                    Some(format!("Rolled back full-app .wasm to v{prev_ver}"));
                snapshot.set_phase(ReleaseUpdatePhase::Verifying);
                if !prev_ver.is_empty() {
                    snapshot.set_active_wasm_version(prev_ver.clone());
                }
                snapshot.set_wasm_version(prev_u64);
                if prev_size > 0 {
                    snapshot.set_downloaded_bytes(prev_size);
                    snapshot.set_total_bytes(prev_size);
                }
                snapshot.set_full_app_wasm_active(true);
                snapshot.set_sha256_verified(false);
                snapshot.set_active_sha256(prev_entry.get_sha256().clone());
                snapshot.set_active_source(prev_entry.get_source().clone());
                snapshot.set_version_history(history);
                snapshot.set_quarantined_sha256s(quarantined);
                snapshot.set_has_lkg_target(has_lkg);
                snapshot.set_detail(format!("Rolling back full-app .wasm to v{prev_ver}"));
                snapshot.set_error(String::new());
            }
            notify_frame_needed();
            return Some(self.snapshot());
        }
        if had_active || self.snapshot().get_full_app_wasm_active() {
            self.clear_app_wasm();
            return Some(self.snapshot());
        }
        None
    }

    /// Shuts down any active/staged Full-App `.wasm` update, cancels in-flight staging, snapshots state back to native, removes persisted active selection, and restores the compiled-in native shell.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    pub fn clear_app_wasm(&mut self) {
        let mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
            let Self { guest_hot_swap, .. } = self;
            guest_hot_swap.clone()
        };
        let mut restore_handoff: Option<(NativeStateRestoreHook, GuestSwapEnvelope)> = None;
        if let Some(mgr_rc) = mgr_opt
            && let Ok(mut mgr) = mgr_rc.try_borrow_mut()
        {
            mgr.cancel_staging();
            let live_snapshot: Option<GuestSwapEnvelope> = mgr
                .active
                .as_mut()
                .and_then(|rt: &mut GuestAppRuntime| rt.snapshot_state().ok());
            if let Some((restore_cb, fallback_env)) = mgr.native_state_restore_pair()
                && let Some(envelope) = live_snapshot.or(fallback_env)
            {
                restore_handoff = Some((restore_cb, envelope));
            }
            if let Some(mut active) = mgr.active.take() {
                active.shutdown();
                mgr.bump_swap_generation();
            }
            while let Some(mut prev) = mgr.lkg_stack.pop_front() {
                prev.shutdown();
            }
            for item in mgr.version_history.iter_mut() {
                item.set_active(false);
            }
            mgr.healthy_frames = 0;
            mgr.health_confirmed = false;
            mgr.clear_last_error();
            mgr.state = GuestHotSwapState::Idle;
        }
        self.acknowledge_guest_faults(true);
        if let Some((restore_cb, envelope)) = restore_handoff {
            let _: Result<(), GuestAbiError> = restore_cb(envelope);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { download_dir, .. } = self;
            let store: GuestPersistenceStore = GuestPersistenceStore::new(download_dir.clone());
            let _: Result<(), GuestRuntimeError> = store.clear_active_selection();
        }
        self.clear_wasm_update();
        let history: Vec<GuestVersionHistoryEntry> = self.version_history();
        let quarantined: Vec<String> = {
            let Self { guest_hot_swap, .. } = self;
            guest_hot_swap
                .as_ref()
                .and_then(|mgr_rc: &Rc<RefCell<GuestHotSwapManager>>| mgr_rc.try_borrow().ok())
                .map(|mgr: Ref<'_, GuestHotSwapManager>| mgr.quarantined_sha256s())
                .unwrap_or_default()
        };
        let Self {
            snapshot,
            pending_guest_ready_notify,
            ..
        } = self;
        *pending_guest_ready_notify = None;
        snapshot.set_full_app_wasm_active(false);
        snapshot.set_active_wasm_version(String::new());
        snapshot.set_active_source(String::new());
        snapshot.set_active_sha256(String::new());
        snapshot.set_sha256_verified(false);
        snapshot.set_has_lkg_target(false);
        snapshot.set_version_history(history);
        snapshot.set_quarantined_sha256s(quarantined);
        snapshot.set_detail(UPDATER_DETAIL_RESTORED_BUILTIN.to_string());
        snapshot.set_error(String::new());
        notify_frame_needed();
    }

    /// Overrides the target platform descriptor used when selecting installer assets.
    ///
    /// # Arguments
    ///
    /// - `ReleaseTarget` - Explicit target descriptor.
    pub fn set_target(&mut self, target_val: ReleaseTarget) {
        let Self { target, .. } = self;
        *target = target_val;
    }

    /// Controls whether verified native installer downloads launch immediately upon completion.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to auto-launch installer after verification.
    pub fn set_auto_install(&mut self, enabled: bool) {
        let Self { auto_install, .. } = self;
        *auto_install = enabled;
    }

    /// Registers a process-wide custom HTTPS transport handler across native, Web, and `guest-wasm` hosts.
    ///
    /// # Arguments
    ///
    /// - `Option<ReleaseHttpHandler>` - Handler to install, or `None` to restore the default transport.
    pub fn register_http_handler(handler: Option<ReleaseHttpHandler>) {
        if let Some(mut guard) = safe_rwlock_write(&EXTERNAL_RELEASE_HTTP_HANDLER) {
            *guard = handler;
        }
    }

    /// Returns `true` when a custom process-wide HTTPS transport handler is currently registered.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a custom HTTP handler is active.
    #[must_use]
    pub fn has_http_handler() -> bool {
        safe_rwlock_read(&EXTERNAL_RELEASE_HTTP_HANDLER)
            .map(|guard: RwLockReadGuard<'_, Option<ReleaseHttpHandler>>| guard.is_some())
            .unwrap_or(false)
    }

    /// Returns a cloned copy of the latest immutable updater snapshot.
    ///
    /// # Returns
    ///
    /// - `ReleaseUpdateSnapshot` - Current state snapshot.
    #[must_use]
    pub fn snapshot(&self) -> ReleaseUpdateSnapshot {
        let Self { snapshot, .. } = self;
        snapshot.clone()
    }

    /// Returns `true` while a background check, download, or verification is active.
    ///
    /// # Returns
    ///
    /// - `bool` - Busy flag.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        let Self { snapshot, .. } = self;
        snapshot.is_busy()
    }

    /// Starts an asynchronous check against GitHub Releases for the latest published version with matching target artifacts.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the check started; `false` if already busy or `repo_slug` is invalid.
    pub fn start_check(&mut self) -> bool {
        if self.is_busy() {
            return false;
        }
        let valid_repo: bool = {
            let Self { repo_slug, .. } = self;
            is_valid_repo_slug(repo_slug)
        };
        if !valid_repo {
            let Self { snapshot, .. } = self;
            snapshot.set_phase(ReleaseUpdatePhase::Failed);
            snapshot.set_sha256_verified(false);
            snapshot.set_error(UPDATER_ERR_INVALID_REPO.to_string());
            return false;
        }
        self.acknowledge_guest_faults(true);
        let (url, check_target, next_cancel): (String, ReleaseTarget, Arc<AtomicBool>) = {
            let Self {
                repo_slug,
                api_base_url,
                target,
                snapshot,
                cancel_flag,
                pending_guest_ready_notify,
                ..
            } = self;
            let url: String =
                format!("{api_base_url}/repos/{repo_slug}/{RELEASE_GITHUB_RELEASES_QUERY}");
            let check_target: ReleaseTarget = target.clone();
            let next_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            *cancel_flag = Arc::clone(&next_cancel);
            *pending_guest_ready_notify = None;
            snapshot.set_phase(ReleaseUpdatePhase::Checking);
            snapshot.set_sha256_verified(false);
            snapshot.set_error(String::new());
            (url, check_target, next_cancel)
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx): (Sender<ReleaseUpdateEvent>, Receiver<ReleaseUpdateEvent>) = channel();
            let Self { rx: rx_slot, .. } = self;
            *rx_slot = Some(rx);
            drop(spawn(move || {
                let event: ReleaseUpdateEvent =
                    match fetch_url_native(&url, None, true, &noop_progress, &next_cancel) {
                        Ok(bytes) => match from_utf8(&bytes) {
                            Ok(text) => {
                                match parse_github_releases_json(text) {
                                    Ok(releases) => {
                                        let chosen: ReleaseInfo = select_latest_published_release(
                                            &releases,
                                            &check_target,
                                        )
                                        .map(|(info, _): (ReleaseInfo, ReleaseAssetSelection)| info)
                                        .unwrap_or_default();
                                        ReleaseUpdateEvent::Checked(Box::new(chosen))
                                    }
                                    Err(err) => ReleaseUpdateEvent::Failed(err),
                                }
                            }
                            Err(err) => ReleaseUpdateEvent::Failed(format!("invalid UTF-8: {err}")),
                        },
                        Err(err) => ReleaseUpdateEvent::Failed(err),
                    };
                let _: Result<(), SendError<ReleaseUpdateEvent>> = tx.send(event);
                notify_frame_needed();
            }));
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self {
                web_queue,
                download_generation,
                ..
            } = self;
            *download_generation = download_generation.wrapping_add(1);
            let queue: WebUpdateEventQueue = Rc::clone(web_queue);
            web_fetch_bytes(
                url,
                queue,
                next_cancel,
                move |bytes: Vec<u8>, q: &WebUpdateEventQueue| {
                    let event: ReleaseUpdateEvent = match from_utf8(&bytes) {
                        Ok(text) => match parse_github_releases_json(text) {
                            Ok(releases) => {
                                let chosen: ReleaseInfo =
                                    select_latest_published_release(&releases, &check_target)
                                        .map(|(info, _): (ReleaseInfo, ReleaseAssetSelection)| info)
                                        .unwrap_or_default();
                                ReleaseUpdateEvent::Checked(Box::new(chosen))
                            }
                            Err(err) => ReleaseUpdateEvent::Failed(err),
                        },
                        Err(err) => ReleaseUpdateEvent::Failed(format!("invalid UTF-8: {err}")),
                    };
                    if let Ok(mut guard) = q.try_borrow_mut() {
                        guard.push(event);
                    }
                },
            );
        }
        notify_frame_needed();
        true
    }

    /// Starts downloading the matched native installer or dynamic WASM artifact from the latest release.
    ///
    /// # Arguments
    ///
    /// - `ReleaseUpdateKind` - Whether to download the native installer or the dynamic `.wasm` asset.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the download started; `false` if busy or no matching asset exists.
    pub fn start_download(&mut self, kind: ReleaseUpdateKind) -> bool {
        if self.is_busy() {
            return false;
        }
        let (asset, checksums_url, version): (ReleaseAsset, Option<String>, String) = {
            let Self { snapshot, .. } = self;
            let chosen: Option<ReleaseAsset> = match kind {
                ReleaseUpdateKind::Installer => snapshot.get_selection().installer().cloned(),
                ReleaseUpdateKind::WasmDynamic => snapshot.get_selection().wasm().cloned(),
            };
            let Some(found) = chosen else {
                snapshot.set_phase(ReleaseUpdatePhase::Failed);
                snapshot.set_sha256_verified(false);
                snapshot.set_error(UPDATER_ERR_NO_ASSET.to_string());
                return false;
            };
            let sums: Option<String> = snapshot
                .get_selection()
                .checksums()
                .map(|a: &ReleaseAsset| a.get_download_url().clone());
            let ver: String = snapshot
                .release()
                .map(|r: &ReleaseInfo| r.get_version().clone())
                .unwrap_or_else(|| snapshot.get_latest_version().clone());
            (found, sums, ver)
        };
        let next_cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let asset_name: String = asset.get_name().clone();
        let asset_url: String = asset.get_download_url().clone();
        let declared_size: u64 = asset.get_size_bytes();
        let resumed_bytes: u64 = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Self { download_dir, .. } = self;
                let dest_file: PathBuf = download_dir
                    .join(sanitize_path_segment(&version))
                    .join(sanitize_path_segment(&asset_name));
                let part_file: PathBuf =
                    PathBuf::from(format!("{}{RELEASE_PART_EXT}", dest_file.display()));
                let raw_part_len: u64 = fs::metadata(&part_file)
                    .map(|meta: fs::Metadata| meta.len())
                    .unwrap_or(0);
                if declared_size > 0 && raw_part_len > declared_size {
                    let _: io::Result<()> = fs::remove_file(&part_file);
                    0
                } else {
                    raw_part_len
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                0
            }
        };
        self.acknowledge_guest_faults(true);
        let now_ms: u64 = context_monotonic_wall_ms();
        {
            let Self {
                snapshot,
                cancel_flag,
                last_notify_pct,
                last_notify_ms,
                download_generation,
                last_progress_ms,
                pending_guest_ready_notify,
                ..
            } = self;
            *cancel_flag = Arc::clone(&next_cancel);
            *last_notify_pct = None;
            *last_notify_ms = 0;
            *download_generation = download_generation.wrapping_add(1);
            *last_progress_ms = now_ms as i64;
            *pending_guest_ready_notify = None;
            snapshot.set_phase(ReleaseUpdatePhase::Downloading);
            snapshot.set_active_kind(Some(kind));
            snapshot.set_asset_name(asset_name.clone());
            snapshot.set_downloaded_bytes(resumed_bytes);
            snapshot.set_total_bytes(declared_size);
            snapshot.set_local_path(String::new());
            snapshot.set_sha256_verified(false);
            snapshot.set_error(String::new());
        }
        let initial_pct: Option<u8> = if declared_size > 0 {
            Some(
                (((resumed_bytes.min(declared_size) as f64) / (declared_size as f64)) * 100.0)
                    .round()
                    .clamp(0.0, 100.0) as u8,
            )
        } else if resumed_bytes == 0 {
            Some(0)
        } else {
            None
        };
        self.emit_notification(
            UPDATER_NOTIF_TITLE_DOWNLOADING,
            UPDATER_NOTIF_BODY_PREPARING,
            initial_pct,
            true,
            true,
        );
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (base_dir, prev_worker): (PathBuf, Option<JoinHandle<()>>) = {
                let Self {
                    download_dir,
                    download_worker,
                    ..
                } = self;
                (
                    download_dir.join(sanitize_path_segment(&version)),
                    download_worker.take(),
                )
            };
            let (tx, rx): (Sender<ReleaseUpdateEvent>, Receiver<ReleaseUpdateEvent>) = channel();
            let Self {
                rx: rx_slot,
                download_worker,
                ..
            } = self;
            *rx_slot = Some(rx);
            let worker: JoinHandle<()> = spawn(move || {
                if let Some(old_handle) = prev_worker {
                    let _: Result<(), Box<dyn Any + Send>> = old_handle.join();
                }
                if next_cancel.load(Ordering::Acquire) {
                    let _: Result<(), SendError<ReleaseUpdateEvent>> =
                        tx.send(ReleaseUpdateEvent::Cancelled);
                    notify_frame_needed();
                    return;
                }
                let safe_file: String = sanitize_path_segment(&asset_name);
                let dest_file: PathBuf = base_dir.join(&safe_file);
                let dest_lock: Arc<RwLock<()>> = download_dest_lock(&dest_file);
                let _dest_guard: Option<RwLockWriteGuard<'_, ()>> = safe_rwlock_write(&dest_lock);
                let (raw_bytes, verified): (Vec<u8>, bool) = match try_load_cached_artifact_native(
                    &dest_file,
                    &asset_name,
                    declared_size,
                    checksums_url.as_deref(),
                    &next_cancel,
                ) {
                    Some(cached_bytes) => {
                        let cached_len: u64 = cached_bytes.len() as u64;
                        let _: Result<(), SendError<ReleaseUpdateEvent>> =
                            tx.send(ReleaseUpdateEvent::Progress {
                                kind,
                                asset_name: asset_name.clone(),
                                downloaded_bytes: cached_len,
                                total_bytes: cached_len,
                            });
                        (cached_bytes, true)
                    }
                    None => {
                        let tx_prog: Sender<ReleaseUpdateEvent> = tx.clone();
                        let name_prog: String = asset_name.clone();
                        let on_progress = move |done: u64, total: u64| {
                            let base_total: u64 = if total > 0 { total } else { declared_size };
                            let effective_total: u64 = if base_total > 0 && done > base_total {
                                done
                            } else {
                                base_total
                            };
                            let clamped_done: u64 = if effective_total > 0 {
                                done.min(effective_total)
                            } else {
                                done
                            };
                            let _: Result<(), SendError<ReleaseUpdateEvent>> =
                                tx_prog.send(ReleaseUpdateEvent::Progress {
                                    kind,
                                    asset_name: name_prog.clone(),
                                    downloaded_bytes: clamped_done,
                                    total_bytes: effective_total,
                                });
                            notify_frame_needed();
                        };
                        if let Err(err) = fetch_url_native(
                            &asset_url,
                            Some(&dest_file),
                            false,
                            &on_progress,
                            &next_cancel,
                        ) {
                            let ev: ReleaseUpdateEvent = if err == UPDATER_ERR_CANCELLED {
                                ReleaseUpdateEvent::Cancelled
                            } else {
                                ReleaseUpdateEvent::Failed(err)
                            };
                            let _: Result<(), SendError<ReleaseUpdateEvent>> = tx.send(ev);
                            notify_frame_needed();
                            return;
                        }
                        let _: Result<(), SendError<ReleaseUpdateEvent>> =
                            tx.send(ReleaseUpdateEvent::Verifying {
                                kind,
                                asset_name: asset_name.clone(),
                            });
                        notify_frame_needed();
                        let bytes: Vec<u8> = match fs::read(&dest_file) {
                            Ok(bytes) => bytes,
                            Err(err) => {
                                let _: Result<(), SendError<ReleaseUpdateEvent>> =
                                    tx.send(ReleaseUpdateEvent::Failed(format!(
                                        "failed to read downloaded artifact: {err}"
                                    )));
                                notify_frame_needed();
                                return;
                            }
                        };
                        let is_verified: bool = match verify_optional_sha256_native(
                            &asset_name,
                            &bytes,
                            checksums_url.as_deref(),
                            &next_cancel,
                        ) {
                            Ok(Some(digest)) => {
                                write_sha256_sidecar(&dest_file, &digest);
                                true
                            }
                            Ok(None) => false,
                            Err(err) => {
                                remove_cached_artifact(&dest_file);
                                let _: Result<(), SendError<ReleaseUpdateEvent>> =
                                    tx.send(ReleaseUpdateEvent::Failed(err));
                                notify_frame_needed();
                                return;
                            }
                        };
                        (bytes, is_verified)
                    }
                };
                let final_event: ReleaseUpdateEvent = match kind {
                    ReleaseUpdateKind::Installer => ReleaseUpdateEvent::InstallerReady {
                        version,
                        asset_name,
                        local_path: dest_file.to_string_lossy().into_owned(),
                        sha256_verified: verified,
                    },
                    ReleaseUpdateKind::WasmDynamic => match extract_wasm_from_payload(&raw_bytes) {
                        Ok(wasm_bytes) => {
                            let stage_dir: PathBuf = base_dir.join(RELEASE_WASM_STAGE_DIR);
                            let staged_file: PathBuf = stage_dir.join(RELEASE_WASM_STAGED_FILENAME);
                            match write_atomic_bytes(&staged_file, &wasm_bytes) {
                                Ok(()) => ReleaseUpdateEvent::WasmReady {
                                    version,
                                    asset_name,
                                    local_path: staged_file.to_string_lossy().into_owned(),
                                    wasm_bytes,
                                    sha256_verified: verified,
                                },
                                Err(err) => ReleaseUpdateEvent::Failed(format!(
                                    "{UPDATER_ERR_WASM_STAGE_FAILED}: {err}"
                                )),
                            }
                        }
                        Err(err) => ReleaseUpdateEvent::Failed(err),
                    },
                };
                let _: Result<(), SendError<ReleaseUpdateEvent>> = tx.send(final_event);
                notify_frame_needed();
            });
            *download_worker = Some(worker);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { web_queue, .. } = self;
            let queue: WebUpdateEventQueue = Rc::clone(web_queue);
            let name_prog: String = asset_name.clone();
            let cancel_sums: Arc<AtomicBool> = Arc::clone(&next_cancel);
            web_fetch_bytes_with_progress(
                asset_url.clone(),
                queue,
                next_cancel,
                move |done: u64, header_total: u64, q: &WebUpdateEventQueue| {
                    let base_total: u64 = if header_total > 0 {
                        header_total
                    } else {
                        declared_size
                    };
                    let effective_total: u64 = if base_total > 0 && done > base_total {
                        done
                    } else {
                        base_total
                    };
                    let clamped_done: u64 = if effective_total > 0 {
                        done.min(effective_total)
                    } else {
                        done
                    };
                    if let Ok(mut guard) = q.try_borrow_mut() {
                        guard.push(ReleaseUpdateEvent::Progress {
                            kind,
                            asset_name: name_prog.clone(),
                            downloaded_bytes: clamped_done,
                            total_bytes: effective_total,
                        });
                    }
                },
                move |bytes: Vec<u8>, q: &WebUpdateEventQueue| {
                    let byte_len: u64 = bytes.len() as u64;
                    if let Ok(mut guard) = q.try_borrow_mut() {
                        guard.push(ReleaseUpdateEvent::Progress {
                            kind,
                            asset_name: asset_name.clone(),
                            downloaded_bytes: byte_len,
                            total_bytes: byte_len,
                        });
                        guard.push(ReleaseUpdateEvent::Verifying {
                            kind,
                            asset_name: asset_name.clone(),
                        });
                    }
                    let expected_name: String = asset_name.clone();
                    let emit_final: WebUpdateFinalEmitter = Box::new(
                        move |raw_bytes: Vec<u8>,
                              verified: bool,
                              target_q: &WebUpdateEventQueue| {
                            let event: ReleaseUpdateEvent = match kind {
                                ReleaseUpdateKind::WasmDynamic => {
                                    match extract_wasm_from_payload(&raw_bytes) {
                                        Ok(wasm_bytes) => ReleaseUpdateEvent::WasmReady {
                                            version,
                                            asset_name,
                                            local_path: asset_url,
                                            wasm_bytes,
                                            sha256_verified: verified,
                                        },
                                        Err(err) => ReleaseUpdateEvent::Failed(err),
                                    }
                                }
                                ReleaseUpdateKind::Installer => {
                                    ReleaseUpdateEvent::InstallerReady {
                                        version,
                                        asset_name,
                                        local_path: asset_url,
                                        sha256_verified: verified,
                                    }
                                }
                            };
                            if let Ok(mut guard) = target_q.try_borrow_mut() {
                                guard.push(event);
                            }
                        },
                    );
                    if let Some(sums_url) = checksums_url {
                        let queue_sums: WebUpdateEventQueue = Rc::clone(q);
                        web_fetch_bytes(
                            sums_url,
                            queue_sums,
                            cancel_sums,
                            move |sums_bytes: Vec<u8>, q2: &WebUpdateEventQueue| {
                                let sums_text: &str = from_utf8(&sums_bytes).unwrap_or("");
                                let map: BTreeMap<String, String> =
                                    parse_sha256sums_text(sums_text);
                                let actual_sha: String = DynamicCrypto::sha256_hex(&bytes);
                                if let Some(expected_sha) = map.get(&expected_name) {
                                    if !actual_sha.eq_ignore_ascii_case(expected_sha) {
                                        if let Ok(mut guard) = q2.try_borrow_mut() {
                                            guard.push(ReleaseUpdateEvent::Failed(
                                                UPDATER_ERR_SHA256_MISMATCH.to_string(),
                                            ));
                                        }
                                        return;
                                    }
                                    emit_final(bytes, true, q2);
                                } else {
                                    emit_final(bytes, false, q2);
                                }
                            },
                        );
                    } else {
                        emit_final(bytes, false, q);
                    }
                },
            );
        }
        notify_frame_needed();
        true
    }

    /// Cancels any active check or download and dismisses its OS progress notification.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active operation was cancelled.
    pub fn cancel(&mut self) -> bool {
        if !self.is_busy() {
            return false;
        }
        self.acknowledge_guest_faults(false);
        let notif_id: String = {
            let Self {
                cancel_flag,
                snapshot,
                notification_id,
                backgrounded_download,
                pending_guest_ready_notify,
                ..
            } = self;
            cancel_flag.store(true, Ordering::Release);
            *backgrounded_download = None;
            *pending_guest_ready_notify = None;
            let next_phase: ReleaseUpdatePhase = if snapshot.release().is_some() {
                if snapshot.has_update() {
                    ReleaseUpdatePhase::Available
                } else {
                    ReleaseUpdatePhase::UpToDate
                }
            } else {
                ReleaseUpdatePhase::Idle
            };
            snapshot.set_phase(next_phase);
            snapshot.set_downloaded_bytes(0);
            snapshot.set_sha256_verified(false);
            snapshot.set_error(String::new());
            notification_id.clone()
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { rx, .. } = self;
            *rx = None;
        }
        let _: bool = cancel_progress_notification(&notif_id);
        true
    }

    /// Records any in-flight release download when the host application enters the background so returning to the foreground can seamlessly resume stalled or OS-interrupted sockets from the preserved `.part` file.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    pub fn on_background(&mut self) {
        let Self {
            snapshot,
            backgrounded_download,
            ..
        } = self;
        if snapshot.get_phase() == ReleaseUpdatePhase::Downloading {
            *backgrounded_download = snapshot.active_kind();
        }
    }

    /// Resumes an active or background-dropped release download when the host application returns to the foreground, cancelling any silent stalled worker while preserving its `.part` file for HTTP `Range` continuation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    ///
    /// # Returns
    ///
    /// - `Option<ReleaseUpdateSnapshot>` - Updated snapshot when a download was resumed, or `None` when no resume was needed.
    pub fn on_foreground(&mut self) -> Option<ReleaseUpdateSnapshot> {
        let now_ms: i64 = context_monotonic_wall_ms() as i64;
        let resume_kind: Option<ReleaseUpdateKind> = {
            let Self {
                snapshot,
                backgrounded_download,
                last_progress_ms,
                #[cfg(not(target_arch = "wasm32"))]
                rx,
                ..
            } = self;
            let recorded_bg: Option<ReleaseUpdateKind> = backgrounded_download.take();
            match snapshot.get_phase() {
                ReleaseUpdatePhase::Downloading => {
                    let is_stalled: bool = now_ms.saturating_sub(*last_progress_ms)
                        >= UPDATER_FOREGROUND_STALL_MS as i64;
                    #[cfg(not(target_arch = "wasm32"))]
                    let worker_missing: bool = rx.is_none();
                    #[cfg(target_arch = "wasm32")]
                    let worker_missing: bool = false;
                    if is_stalled || worker_missing {
                        recorded_bg.or_else(|| snapshot.active_kind())
                    } else {
                        None
                    }
                }
                ReleaseUpdatePhase::Failed => recorded_bg,
                _ => None,
            }
        };
        let kind: ReleaseUpdateKind = resume_kind?;
        self.acknowledge_guest_faults(true);
        {
            let Self {
                cancel_flag,
                snapshot,
                ..
            } = self;
            cancel_flag.store(true, Ordering::Release);
            snapshot.set_phase(ReleaseUpdatePhase::Available);
            snapshot.set_sha256_verified(false);
            snapshot.set_error(String::new());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { rx, .. } = self;
            *rx = None;
        }
        if !self.start_download(kind) {
            return None;
        }
        {
            let Self { snapshot, .. } = self;
            snapshot.set_detail(UPDATER_DETAIL_RESUMING.to_string());
        }
        notify_frame_needed();
        Some(self.snapshot())
    }

    /// Restores and live-mounts a previously persisted dynamic `.wasm` hot update on startup when newer than the running binary.
    ///
    /// # Arguments
    ///
    /// - `Option<&WasmDynamicManager>` - Dynamic WASM manager receiving the verified module.
    /// - `&str` - Target dynamic slot identifier (defaults to `RELEASE_HOT_UPDATE_SLOT`).
    ///
    /// # Returns
    ///
    /// - `Option<ReleaseUpdateSnapshot>` - Updated `AppliedWasm` snapshot when restored, or `None` when no newer verified update is persisted.
    pub fn restore_persisted_wasm(
        &mut self,
        wasm_mgr: Option<&WasmDynamicManager>,
        slot_id: &str,
    ) -> Option<ReleaseUpdateSnapshot> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (Option<&WasmDynamicManager>, &str) = (wasm_mgr, slot_id);
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (download_dir, current_ver): (PathBuf, String) = {
                let Self {
                    download_dir,
                    current_version,
                    ..
                } = self;
                (download_dir.clone(), current_version.clone())
            };
            let record: PersistedWasmRecord = load_active_wasm_manifest(&download_dir)?;
            if !is_semver_newer(&current_ver, record.get_version()) {
                remove_active_wasm_manifest(&download_dir);
                return None;
            }
            let wasm_bytes: Vec<u8> = match fs::read(record.get_wasm_path()) {
                Ok(bytes) => bytes,
                Err(_) => {
                    remove_active_wasm_manifest(&download_dir);
                    return None;
                }
            };
            let actual_sha: String = DynamicCrypto::sha256_hex(&wasm_bytes);
            if actual_sha != *record.get_sha256() {
                remove_active_wasm_manifest(&download_dir);
                return None;
            }
            let byte_len: u64 = wasm_bytes.len() as u64;
            let byte_label: String = format_byte_size(byte_len);
            let detail: String = match apply_wasm_bytes(
                wasm_mgr,
                slot_id,
                record.get_wasm_path(),
                &wasm_bytes,
                record.get_version(),
                record.get_ver_u64(),
                &byte_label,
            ) {
                Ok(msg) => msg,
                Err(_) => {
                    remove_active_wasm_manifest(&download_dir);
                    return None;
                }
            };
            {
                let Self { snapshot, .. } = self;
                snapshot.set_phase(ReleaseUpdatePhase::AppliedWasm);
                snapshot.set_latest_version(record.get_version().clone());
                snapshot.set_active_wasm_version(record.get_version().clone());
                snapshot.set_active_kind(Some(ReleaseUpdateKind::WasmDynamic));
                snapshot.set_asset_name(record.get_asset_name().clone());
                snapshot.set_downloaded_bytes(byte_len);
                snapshot.set_total_bytes(byte_len);
                snapshot.set_local_path(record.get_wasm_path().clone());
                snapshot.set_sha256_verified(record.get_sha256_verified());
                snapshot.set_wasm_version(record.get_ver_u64());
                snapshot.set_detail(detail);
                snapshot.set_error(String::new());
            }
            Some(self.snapshot())
        }
    }

    /// Clears any recorded applied dynamic WASM patch version after restoring the built-in slot.
    pub fn clear_wasm_update(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { download_dir, .. } = self;
            remove_active_wasm_manifest(download_dir);
        }
        let Self { snapshot, .. } = self;
        snapshot.set_wasm_version(0);
        snapshot.set_active_wasm_version(String::new());
        snapshot.set_sha256_verified(false);
        if matches!(
            snapshot.get_phase(),
            ReleaseUpdatePhase::AppliedWasm
                | ReleaseUpdatePhase::UpToDate
                | ReleaseUpdatePhase::Failed
        ) {
            let next_phase: ReleaseUpdatePhase = if snapshot.release().is_some() {
                if snapshot.has_update() {
                    ReleaseUpdatePhase::Available
                } else {
                    ReleaseUpdatePhase::UpToDate
                }
            } else {
                ReleaseUpdatePhase::Idle
            };
            snapshot.set_phase(next_phase);
            snapshot.set_detail(String::new());
            snapshot.set_error(String::new());
        }
    }

    /// Launches the OS installer for a downloaded `ReadyToInstall` package.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the installer was handed off to the OS (or browser URL on Web).
    pub fn install_ready_package(&mut self) -> bool {
        let local_path: String = {
            let Self { snapshot, .. } = self;
            snapshot.get_local_path().clone()
        };
        if local_path.is_empty() {
            return false;
        }
        #[cfg(target_arch = "wasm32")]
        let launched: bool = open_external_url(&local_path);
        #[cfg(not(target_arch = "wasm32"))]
        let launched: bool = install_local_package(&local_path);
        if launched {
            let asset_name: String = {
                let Self { snapshot, .. } = self;
                snapshot.set_phase(ReleaseUpdatePhase::Installing);
                snapshot.set_detail(UPDATER_NOTIF_BODY_INSTALLING.to_string());
                snapshot.set_error(String::new());
                snapshot.get_asset_name().clone()
            };
            self.emit_notification(
                UPDATER_NOTIF_TITLE_READY,
                &format!("Installing {asset_name}"),
                Some(100),
                false,
                true,
            );
            true
        } else {
            let Self { snapshot, .. } = self;
            snapshot.set_phase(ReleaseUpdatePhase::Failed);
            snapshot.set_sha256_verified(false);
            snapshot.set_error(UPDATER_ERR_INSTALL_FAILED.to_string());
            false
        }
    }

    /// Non-blockingly drains background worker events, updates OS progress notifications, applies verified WASM updates, and auto-launches installers when configured.
    ///
    /// # Arguments
    ///
    /// - `Option<&WasmDynamicManager>` - Optional dynamic WASM manager receiving verified `.wasm` hot updates.
    /// - `&str` - Target dynamic slot identifier (defaults to `RELEASE_HOT_UPDATE_SLOT`).
    ///
    /// # Returns
    ///
    /// - `Option<ReleaseUpdateSnapshot>` - Updated snapshot when state changed, or `None` when idle/unchanged.
    pub fn poll(
        &mut self,
        wasm_mgr: Option<&WasmDynamicManager>,
        slot_id: &str,
    ) -> Option<ReleaseUpdateSnapshot> {
        let mut events: Vec<ReleaseUpdateEvent> = Vec::new();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut disconnected: bool = false;
            if let Self { rx: Some(rx), .. } = self {
                loop {
                    match rx.try_recv() {
                        Ok(ev) => events.push(ev),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            }
            if disconnected {
                let Self { rx, .. } = self;
                *rx = None;
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { web_queue, .. } = self;
            if let Ok(mut guard) = web_queue.try_borrow_mut() {
                events.append(&mut *guard);
            }
        }
        if events.is_empty() {
            return if self.sync_guest_hot_swap_snapshot() {
                Some(self.snapshot())
            } else {
                None
            };
        }
        for event in events.into_iter() {
            self.apply_event(event, wasm_mgr, slot_id);
        }
        let _: bool = self.sync_guest_hot_swap_snapshot();
        Some(self.snapshot())
    }

    /// Reconciles `snapshot` against the bound `GuestHotSwapManager` lifecycle state after atomic swaps or rollbacks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable updater controller reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `snapshot` changed to reflect a live guest state transition.
    fn sync_guest_hot_swap_snapshot(&mut self) -> bool {
        let mut notify_ready: Option<String> = None;
        let mut notify_failed: Option<String> = None;
        let changed: bool = {
            let Self {
                guest_hot_swap,
                snapshot,
                pending_guest_ready_notify,
                acknowledged_error_seq,
                acknowledged_error_text,
                acknowledged_rollback_generation,
                acknowledged_rollback_sig,
                ..
            } = self;
            let Some(mgr_rc) = guest_hot_swap.as_ref() else {
                return false;
            };
            let Ok(mgr) = mgr_rc.try_borrow() else {
                return false;
            };
            let history: Vec<GuestVersionHistoryEntry> = mgr.version_history();
            let active_src: String = mgr.active_source().to_string();
            let active_sha: String = mgr.active_sha256().to_string();
            let quarantined: Vec<String> = mgr.quarantined_sha256s();
            let has_lkg: bool = Self::has_rollback_target(&mgr);
            let prev_active_sha: String = snapshot.get_active_sha256().clone();
            let mut updated: bool = false;
            if snapshot.get_version_history() != &history {
                snapshot.set_version_history(history);
                updated = true;
            }
            if snapshot.get_active_source() != &active_src {
                snapshot.set_active_source(active_src);
                updated = true;
            }
            if snapshot.get_active_sha256() != &active_sha {
                snapshot.set_active_sha256(active_sha.clone());
                updated = true;
            }
            if snapshot.get_quarantined_sha256s() != &quarantined {
                snapshot.set_quarantined_sha256s(quarantined);
                updated = true;
            }
            if snapshot.get_has_lkg_target() != has_lkg {
                snapshot.set_has_lkg_target(has_lkg);
                updated = true;
            }
            if mgr.is_staging() || mgr.has_staged_ready() {
                return updated;
            }
            let cur_phase: ReleaseUpdatePhase = snapshot.get_phase();
            let awaiting_guest_commit: bool = pending_guest_ready_notify.is_some();
            let in_active_workflow: bool = matches!(
                cur_phase,
                ReleaseUpdatePhase::Checking
                    | ReleaseUpdatePhase::Downloading
                    | ReleaseUpdatePhase::ReadyToInstall
                    | ReleaseUpdatePhase::Installing
            ) || (cur_phase == ReleaseUpdatePhase::Verifying
                && !awaiting_guest_commit);
            if in_active_workflow {
                if let Some(active_rt) = mgr.active_runtime() {
                    let active_ver_str: String = active_rt.get_version().to_string();
                    let active_ver_u64: u64 = semver_to_u64(&active_ver_str);
                    if !snapshot.get_full_app_wasm_active()
                        || snapshot.get_active_wasm_version() != &active_ver_str
                        || snapshot.get_wasm_version() != active_ver_u64
                    {
                        snapshot.set_full_app_wasm_active(true);
                        snapshot.set_active_wasm_version(active_ver_str);
                        snapshot.set_wasm_version(active_ver_u64);
                        updated = true;
                    }
                } else if snapshot.get_full_app_wasm_active() {
                    snapshot.set_full_app_wasm_active(false);
                    snapshot.set_active_wasm_version(String::new());
                    snapshot.set_wasm_version(0);
                    updated = true;
                }
                return updated;
            }
            if mgr.last_error().is_none() {
                *acknowledged_error_text = None;
            }
            if !matches!(mgr.get_state(), GuestHotSwapState::RolledBack { .. }) {
                *acknowledged_rollback_sig = None;
            }
            let has_new_error: bool = mgr.last_error().is_some_and(|err_msg: &str| {
                mgr.error_seq() > *acknowledged_error_seq
                    || acknowledged_error_text.as_deref() != Some(err_msg)
            });
            if has_new_error && let Some(err_msg) = mgr.last_error() {
                let had_pending: bool = pending_guest_ready_notify.take().is_some();
                let active_ver_str: String = mgr
                    .active_runtime()
                    .map(|rt: &GuestAppRuntime| rt.get_version().to_string())
                    .unwrap_or_default();
                let has_active: bool = !active_ver_str.is_empty();
                let active_ver_u64: u64 = if has_active {
                    semver_to_u64(&active_ver_str)
                } else {
                    0
                };
                *acknowledged_error_seq = mgr.error_seq();
                *acknowledged_error_text = Some(err_msg.to_string());
                if let GuestHotSwapState::RolledBack { reason, .. } = mgr.get_state() {
                    *acknowledged_rollback_generation = mgr.swap_generation();
                    *acknowledged_rollback_sig = Some((has_active, reason.clone()));
                }
                let is_lkg_rollback: bool = has_active
                    && (matches!(mgr.get_state(), GuestHotSwapState::RolledBack { .. })
                        || mgr.is_last_error_lkg_rollback());
                let next_phase: ReleaseUpdatePhase = if is_lkg_rollback {
                    ReleaseUpdatePhase::AppliedWasm
                } else {
                    ReleaseUpdatePhase::Failed
                };
                snapshot.set_phase(next_phase);
                snapshot.set_error(err_msg.to_string());
                snapshot.set_sha256_verified(false);
                snapshot.set_full_app_wasm_active(has_active);
                snapshot.set_wasm_version(active_ver_u64);
                snapshot.set_active_wasm_version(active_ver_str.clone());
                if is_lkg_rollback {
                    snapshot.set_detail(format!("Rolled back to LKG v{active_ver_str}: {err_msg}"));
                }
                if had_pending {
                    notify_failed = Some(err_msg.to_string());
                }
                true
            } else {
                match mgr.get_state() {
                    GuestHotSwapState::Active { version, .. } => {
                        let ver_u64: u64 = semver_to_u64(version);
                        let ready_note: Option<String> = pending_guest_ready_notify.take();
                        let preserve_failed: bool = cur_phase == ReleaseUpdatePhase::Failed
                            && prev_active_sha == active_sha
                            && ready_note.is_none();
                        let newly_activated: bool = !snapshot.get_full_app_wasm_active()
                            || snapshot.get_wasm_version() != ver_u64
                            || snapshot.get_active_wasm_version() != version
                            || prev_active_sha != active_sha
                            || ready_note.is_some();
                        if newly_activated {
                            if !preserve_failed {
                                snapshot.set_phase(ReleaseUpdatePhase::AppliedWasm);
                                snapshot.set_error(String::new());
                            }
                            if !version.is_empty() {
                                snapshot.set_active_wasm_version(version.clone());
                                if snapshot.get_latest_version().is_empty()
                                    || semver_to_u64(version)
                                        >= semver_to_u64(snapshot.get_latest_version())
                                {
                                    snapshot.set_latest_version(version.clone());
                                }
                            }
                            snapshot.set_wasm_version(ver_u64);
                            snapshot.set_full_app_wasm_active(true);
                            if let Some(detail) = ready_note {
                                snapshot.set_detail(detail.clone());
                                notify_ready = Some(detail);
                            }
                            updated = true;
                        }
                        updated
                    }
                    GuestHotSwapState::RolledBack {
                        version, reason, ..
                    } => {
                        let has_active_lkg: bool = mgr.active_runtime().is_some();
                        let rb_sig: (bool, String) = (has_active_lkg, reason.clone());
                        let is_new_rollback: bool = mgr.swap_generation()
                            > *acknowledged_rollback_generation
                            || acknowledged_rollback_sig.as_ref() != Some(&rb_sig);
                        if is_new_rollback {
                            *acknowledged_rollback_generation = mgr.swap_generation();
                            *acknowledged_rollback_sig = Some(rb_sig);
                            let _: Option<String> = pending_guest_ready_notify.take();
                            let next_ver_str: String = if has_active_lkg {
                                version.clone()
                            } else {
                                String::new()
                            };
                            let next_ver_u64: u64 = if has_active_lkg {
                                semver_to_u64(version)
                            } else {
                                0
                            };
                            let is_user_rb: bool = reason == UPDATER_ROLLBACK_REASON_USER;
                            let next_phase: ReleaseUpdatePhase = if has_active_lkg {
                                ReleaseUpdatePhase::AppliedWasm
                            } else if is_user_rb {
                                ReleaseUpdatePhase::Idle
                            } else {
                                ReleaseUpdatePhase::Failed
                            };
                            let next_err: String = if is_user_rb {
                                String::new()
                            } else {
                                reason.clone()
                            };
                            snapshot.set_phase(next_phase);
                            snapshot.set_active_wasm_version(next_ver_str.clone());
                            snapshot.set_wasm_version(next_ver_u64);
                            snapshot.set_full_app_wasm_active(has_active_lkg);
                            snapshot.set_sha256_verified(false);
                            if has_active_lkg && !is_user_rb {
                                snapshot.set_detail(format!(
                                    "Rolled back to LKG v{next_ver_str}: {reason}"
                                ));
                            }
                            snapshot.set_error(next_err);
                            updated = true;
                        }
                        updated
                    }
                    GuestHotSwapState::Idle => {
                        let _: Option<String> = pending_guest_ready_notify.take();
                        if snapshot.get_full_app_wasm_active() {
                            snapshot.set_full_app_wasm_active(false);
                            snapshot.set_wasm_version(0);
                            snapshot.set_active_wasm_version(String::new());
                            if snapshot.get_phase() == ReleaseUpdatePhase::AppliedWasm {
                                snapshot.set_phase(ReleaseUpdatePhase::Idle);
                                snapshot.set_sha256_verified(false);
                            }
                            true
                        } else {
                            updated
                        }
                    }
                    GuestHotSwapState::Staging | GuestHotSwapState::ReadyToCommit { .. } => updated,
                }
            }
        };
        if let Some(detail) = notify_ready {
            self.emit_notification(UPDATER_NOTIF_TITLE_READY, &detail, Some(100), false, true);
        } else if let Some(err_msg) = notify_failed {
            self.emit_notification(UPDATER_NOTIF_TITLE_FAILED, &err_msg, None, false, true);
        }
        changed
    }

    /// Applies one drained `ReleaseUpdateEvent` to the controller state machine.
    ///
    /// # Arguments
    ///
    /// - `ReleaseUpdateEvent` - Event produced by the background worker or browser `fetch`.
    /// - `Option<&WasmDynamicManager>` - Optional dynamic WASM manager.
    /// - `&str` - Target dynamic WASM slot identifier.
    fn apply_event(
        &mut self,
        event: ReleaseUpdateEvent,
        wasm_mgr: Option<&WasmDynamicManager>,
        slot_id: &str,
    ) {
        match event {
            ReleaseUpdateEvent::Checked(info) => {
                let Self {
                    current_version,
                    target,
                    snapshot,
                    ..
                } = self;
                let prev_latest: String = snapshot.get_latest_version().clone();
                let selection: ReleaseAssetSelection = select_release_assets_for_version(
                    info.get_assets(),
                    target,
                    parse_semver_triple(info.get_version()),
                );
                let has_published: bool = selection.has_downloadable_asset();
                let latest_ver: String = if has_published {
                    info.get_version().clone()
                } else {
                    String::new()
                };
                let newer: bool = has_published
                    && is_semver_newer_than_effective(
                        current_version,
                        snapshot.get_wasm_version(),
                        &latest_ver,
                    );
                snapshot.set_sha256_verified(false);
                if latest_ver != prev_latest {
                    snapshot.set_local_path(String::new());
                    snapshot.set_active_kind(None);
                    snapshot.set_downloaded_bytes(0);
                    snapshot.set_total_bytes(0);
                }
                snapshot.set_latest_version(latest_ver);
                snapshot.set_selection(if has_published {
                    selection
                } else {
                    ReleaseAssetSelection::default()
                });
                snapshot.set_release(if has_published { Some(*info) } else { None });
                snapshot.set_detail(String::new());
                snapshot.set_error(String::new());
                snapshot.set_phase(if newer {
                    ReleaseUpdatePhase::Available
                } else {
                    ReleaseUpdatePhase::UpToDate
                });
                self.acknowledge_guest_faults(false);
            }
            ReleaseUpdateEvent::Progress {
                kind,
                asset_name,
                downloaded_bytes,
                total_bytes,
            } => {
                let now_ms: u64 = context_monotonic_wall_ms();
                let (pct, body): (Option<u8>, String) = {
                    let Self {
                        snapshot,
                        last_progress_ms,
                        ..
                    } = self;
                    *last_progress_ms = now_ms as i64;
                    let base_total: u64 = if total_bytes > 0 {
                        total_bytes
                    } else {
                        snapshot.get_total_bytes()
                    };
                    let effective_total: u64 = if base_total > 0 && downloaded_bytes > base_total {
                        downloaded_bytes
                    } else {
                        base_total
                    };
                    let clamped_done: u64 = if effective_total > 0 {
                        downloaded_bytes.min(effective_total)
                    } else {
                        downloaded_bytes
                    };
                    snapshot.set_phase(ReleaseUpdatePhase::Downloading);
                    snapshot.set_active_kind(Some(kind));
                    snapshot.set_asset_name(asset_name.clone());
                    snapshot.set_downloaded_bytes(clamped_done);
                    snapshot.set_total_bytes(effective_total);
                    let pct: Option<u8> = snapshot.progress_percent();
                    let body: String = if effective_total > 0 {
                        format!(
                            "{asset_name} · {} / {} ({}%)",
                            format_byte_size(clamped_done),
                            format_byte_size(effective_total),
                            pct.unwrap_or(0),
                        )
                    } else {
                        format!("{asset_name} · {}", format_byte_size(clamped_done))
                    };
                    (pct, body)
                };
                self.emit_notification(UPDATER_NOTIF_TITLE_DOWNLOADING, &body, pct, true, false);
            }
            ReleaseUpdateEvent::Verifying { kind, asset_name } => {
                {
                    let Self { snapshot, .. } = self;
                    let final_total: u64 = snapshot
                        .get_total_bytes()
                        .max(snapshot.get_downloaded_bytes());
                    if final_total > 0 {
                        snapshot.set_downloaded_bytes(final_total);
                        snapshot.set_total_bytes(final_total);
                    }
                    snapshot.set_phase(ReleaseUpdatePhase::Verifying);
                    snapshot.set_active_kind(Some(kind));
                    snapshot.set_asset_name(asset_name);
                }
                self.emit_notification(
                    UPDATER_NOTIF_TITLE_VERIFYING,
                    UPDATER_NOTIF_BODY_VERIFYING,
                    Some(100),
                    true,
                    true,
                );
            }
            ReleaseUpdateEvent::InstallerReady {
                version,
                asset_name,
                local_path,
                sha256_verified,
            } => {
                let should_auto: bool = {
                    let Self {
                        snapshot,
                        auto_install,
                        backgrounded_download,
                        ..
                    } = self;
                    *backgrounded_download = None;
                    snapshot.set_phase(ReleaseUpdatePhase::ReadyToInstall);
                    snapshot.set_latest_version(version.clone());
                    snapshot.set_asset_name(asset_name.clone());
                    snapshot.set_local_path(local_path);
                    snapshot.set_sha256_verified(sha256_verified);
                    snapshot.set_detail(format!("Downloaded {asset_name} (v{version})"));
                    snapshot.set_error(String::new());
                    *auto_install
                };
                if should_auto {
                    let _: bool = self.install_ready_package();
                } else {
                    self.emit_notification(
                        UPDATER_NOTIF_TITLE_READY,
                        &format!("{asset_name} ready to install"),
                        Some(100),
                        false,
                        true,
                    );
                }
            }
            ReleaseUpdateEvent::WasmReady {
                version,
                asset_name,
                local_path,
                wasm_bytes,
                sha256_verified,
            } => {
                let ver_u64: u64 = semver_to_u64(&version);
                let byte_label: String = format_byte_size(wasm_bytes.len() as u64);
                let is_full_app_abi: bool =
                    wasm_exports_symbol(&wasm_bytes, GUEST_EXPORT_ABI_VERSION);
                let guest_mgr_opt: Option<Rc<RefCell<GuestHotSwapManager>>> = {
                    let Self { guest_hot_swap, .. } = self;
                    guest_hot_swap.clone()
                };
                if is_full_app_abi && let Some(mgr_rc) = guest_mgr_opt {
                    let sha256: String = DynamicCrypto::sha256_hex(&wasm_bytes);
                    let repo_slug_owned: String = {
                        let Self { repo_slug, .. } = self;
                        repo_slug.clone()
                    };
                    let stage_res: Result<(), String> = if let Ok(mut mgr) = mgr_rc.try_borrow_mut()
                    {
                        let sig_opt: Option<String> = if sha256_verified {
                            mgr.sign_verified_payload_if_keyed(&wasm_bytes)
                        } else {
                            None
                        };
                        mgr.stage_wasm_bytes_async_with_source(
                            wasm_bytes,
                            version.clone(),
                            Some(sha256),
                            sig_opt,
                            GUEST_SOURCE_GITHUB.to_string(),
                            repo_slug_owned,
                        )
                        .map_err(|err: GuestRuntimeError| {
                            format!("{UPDATER_ERR_GUEST_STAGE_FAILED}: {err}")
                        })
                    } else {
                        Err(UPDATER_ERR_GUEST_STAGE_FAILED.to_string())
                    };
                    match stage_res {
                        Ok(()) => {
                            let staging_detail: String =
                                format!("Staging full-app .wasm v{version} ({byte_label})...");
                            let ready_detail: String = format!(
                                "Hot-applied full-app .wasm v{version} ({byte_label}, zero restart)"
                            );
                            let Self {
                                snapshot,
                                backgrounded_download,
                                pending_guest_ready_notify,
                                ..
                            } = self;
                            *backgrounded_download = None;
                            *pending_guest_ready_notify = Some(ready_detail);
                            snapshot.set_phase(ReleaseUpdatePhase::Verifying);
                            snapshot.set_asset_name(asset_name);
                            snapshot.set_local_path(local_path);
                            snapshot.set_sha256_verified(sha256_verified);
                            snapshot.set_detail(staging_detail);
                            snapshot.set_error(String::new());
                        }
                        Err(message) => {
                            self.acknowledge_guest_faults(false);
                            {
                                let Self {
                                    snapshot,
                                    pending_guest_ready_notify,
                                    ..
                                } = self;
                                *pending_guest_ready_notify = None;
                                snapshot.set_phase(ReleaseUpdatePhase::Failed);
                                snapshot.set_sha256_verified(false);
                                snapshot.set_error(message.clone());
                            }
                            self.emit_notification(
                                UPDATER_NOTIF_TITLE_FAILED,
                                &message,
                                None,
                                false,
                                true,
                            );
                        }
                    }
                    return;
                }
                match apply_wasm_bytes(
                    wasm_mgr,
                    slot_id,
                    &local_path,
                    &wasm_bytes,
                    &version,
                    ver_u64,
                    &byte_label,
                ) {
                    Ok(detail) => {
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            let Self { download_dir, .. } = self;
                            let record: PersistedWasmRecord = PersistedWasmRecord::new(
                                version.clone(),
                                ver_u64,
                                asset_name.clone(),
                                local_path.clone(),
                                DynamicCrypto::sha256_hex(&wasm_bytes),
                                sha256_verified,
                            );
                            let _: io::Result<()> =
                                save_active_wasm_manifest(download_dir, &record);
                        }
                        {
                            let Self { snapshot, .. } = self;
                            snapshot.set_phase(ReleaseUpdatePhase::AppliedWasm);
                            snapshot.set_latest_version(version.clone());
                            snapshot.set_active_wasm_version(version);
                            snapshot.set_asset_name(asset_name);
                            snapshot.set_local_path(local_path);
                            snapshot.set_sha256_verified(sha256_verified);
                            snapshot.set_wasm_version(ver_u64);
                            snapshot.set_detail(detail.clone());
                            snapshot.set_error(String::new());
                        }
                        self.emit_notification(
                            UPDATER_NOTIF_TITLE_READY,
                            &detail,
                            Some(100),
                            false,
                            true,
                        );
                    }
                    Err(message) => {
                        {
                            let Self { snapshot, .. } = self;
                            snapshot.set_phase(ReleaseUpdatePhase::Failed);
                            snapshot.set_sha256_verified(false);
                            snapshot.set_error(message.clone());
                        }
                        self.emit_notification(
                            UPDATER_NOTIF_TITLE_FAILED,
                            &message,
                            None,
                            false,
                            true,
                        );
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            ReleaseUpdateEvent::Cancelled => {
                let _: bool = self.cancel();
            }
            ReleaseUpdateEvent::Failed(message) => {
                self.acknowledge_guest_faults(false);
                {
                    let Self {
                        snapshot,
                        pending_guest_ready_notify,
                        ..
                    } = self;
                    *pending_guest_ready_notify = None;
                    snapshot.set_phase(ReleaseUpdatePhase::Failed);
                    snapshot.set_sha256_verified(false);
                    snapshot.set_error(message.clone());
                }
                self.emit_notification(UPDATER_NOTIF_TITLE_FAILED, &message, None, false, true);
            }
        }
    }

    /// Emits a throttled OS system notification reflecting the current updater status.
    ///
    /// # Arguments
    ///
    /// - `&str` - Notification title.
    /// - `&str` - Notification body text.
    /// - `Option<u8>` - Optional completion percentage (`0..=100`).
    /// - `bool` - `true` while ongoing.
    /// - `bool` - `true` to bypass throttling for lifecycle transitions.
    fn emit_notification(
        &mut self,
        title: &str,
        body: &str,
        progress_percent: Option<u8>,
        ongoing: bool,
        force: bool,
    ) {
        let now_ms: u64 = context_monotonic_wall_ms().max(1);
        let Self {
            last_notify_pct,
            last_notify_ms,
            notification_id,
            notification_target,
            ..
        } = self;
        if !should_emit_update_notification(
            *last_notify_pct,
            *last_notify_ms,
            progress_percent,
            now_ms,
            force,
        ) {
            return;
        }
        *last_notify_pct = progress_percent;
        *last_notify_ms = now_ms;
        let target_opt: Option<&str> =
            (!notification_target.is_empty()).then_some(notification_target.as_str());
        let _: bool = send_progress_notification(
            notification_id,
            title,
            body,
            progress_percent,
            ongoing,
            target_opt,
        );
    }
}
