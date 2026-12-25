use super::*;

/// Human-readable formatting for `PluginRegistryError`.
impl fmt::Display for PluginRegistryError {
    /// Formats `PluginRegistryError` as a concise diagnostic sentence.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error variant reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyId => f.write_str(PLUGIN_ERR_EMPTY_ID),
            Self::InvalidId(id) => write!(f, "{PLUGIN_ERR_INVALID_ID}: {id}"),
            Self::UnsupportedSchema(ver) => write!(f, "{PLUGIN_ERR_SCHEMA_MISMATCH}: v{ver}"),
            Self::InvalidVersion(ver) => write!(f, "{PLUGIN_ERR_INVALID_VERSION}: {ver}"),
            Self::DuplicatePlugin(id) => write!(f, "{PLUGIN_ERR_DUPLICATE}: {id}"),
            Self::HostVersionMismatch {
                plugin_id,
                host_version,
                min_euv_version,
                max_euv_version,
            } => write!(
                f,
                "{plugin_id}: host {host_version} outside [{min_euv_version}, {:?}]",
                max_euv_version
            ),
            Self::CapabilityDenied {
                plugin_id,
                capability,
            } => write!(
                f,
                "{PLUGIN_ERR_CAPABILITY_DENIED}: {plugin_id} ({capability:?})"
            ),
            Self::DependencyMissing {
                plugin_id,
                dependency_id,
            } => write!(
                f,
                "{PLUGIN_ERR_DEP_MISSING}: {plugin_id} -> {dependency_id}"
            ),
            Self::DependencyVersionMismatch {
                plugin_id,
                dependency_id,
                installed_version,
                min_version,
            } => write!(
                f,
                "{PLUGIN_ERR_DEP_VERSION}: {plugin_id} requires {dependency_id} >= {min_version}, found {installed_version}"
            ),
            Self::DependencyCycle(nodes) => write!(f, "{PLUGIN_ERR_DEP_CYCLE}: {nodes:?}"),
            Self::NotFound(id) => write!(f, "{PLUGIN_ERR_NOT_FOUND}: {id}"),
            Self::CapacityExceeded(limit) => write!(f, "{PLUGIN_ERR_CAPACITY}: max={limit}"),
        }
    }
}

/// Standard `Error` trait marker for `PluginRegistryError`.
impl Error for PluginRegistryError {}

/// Safe optional accessor helpers for `PluginDependencySpec`.
impl PluginDependencySpec {
    /// Returns the optional inclusive maximum version string slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dependency specification reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Maximum semantic version constraint when configured.
    #[must_use]
    pub fn max_version_ref(&self) -> Option<&str> {
        let Self { max_version, .. } = self;
        max_version.as_deref()
    }
}

/// Validation, capability, and JSON serialization helpers for `EuvPluginManifest`.
impl EuvPluginManifest {
    /// Returns the optional inclusive maximum compatible `euv` host version slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Plugin manifest reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Maximum host semantic version when configured.
    #[must_use]
    pub fn max_euv_version_ref(&self) -> Option<&str> {
        let Self {
            max_euv_version, ..
        } = self;
        max_euv_version.as_deref()
    }

    /// Parses a JSON string into an `EuvPluginManifest`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON manifest text.
    ///
    /// # Returns
    ///
    /// - `Result<Self, serde_json::Error>` - Parsed manifest or JSON syntax error.
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        from_str(raw)
    }

    /// Serializes `self` as pretty-printed JSON.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Plugin manifest reference.
    ///
    /// # Returns
    ///
    /// - `Result<String, serde_json::Error>` - Pretty JSON string or serialization error.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        to_string_pretty(self)
    }

    /// Validates whether `id` is a non-empty canonical plugin identifier (`[A-Za-z0-9._-]`, bounded length).
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate plugin identifier.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginRegistryError>` - `Ok(())` when valid.
    pub fn validate_plugin_id(id: &str) -> Result<(), PluginRegistryError> {
        let trimmed: &str = id.trim();
        if trimmed.is_empty() {
            return Err(PluginRegistryError::EmptyId);
        }
        let chars_valid: bool = trimmed.bytes().all(|byte: u8| {
            byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-' || byte == b'_'
        });
        if trimmed.len() > PLUGIN_ID_MAX_LEN
            || trimmed.starts_with('.')
            || trimmed.ends_with('.')
            || trimmed.contains("..")
            || !chars_valid
        {
            return Err(PluginRegistryError::InvalidId(id.to_string()));
        }
        Ok(())
    }

    /// Normalizes a strict 3-segment `major.minor.patch` semantic version string validated by `CompareVersion`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw semantic version string (optional leading `'v'` or `'V'`).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Normalized `major.minor.patch` core string, or `None` when invalid.
    #[must_use]
    pub fn normalize_semver_core(raw: &str) -> Option<String> {
        let trimmed: &str = raw.trim().trim_start_matches(['v', 'V']);
        let core: &str = trimmed.split(['-', '+']).next()?;
        let segs: Vec<&str> = core.split('.').collect();
        let has_invalid_seg: bool = segs
            .iter()
            .any(|seg: &&str| seg.is_empty() || !seg.bytes().all(|byte: u8| byte.is_ascii_digit()));
        if segs.len() != 3 || has_invalid_seg {
            return None;
        }
        if CompareVersion::compare_version(core, core).is_err() {
            return None;
        }
        Some(core.to_string())
    }

    /// Compares two validated semantic version strings via `CompareVersion::compare_version`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Left-hand semantic version string.
    /// - `&str` - Right-hand semantic version string.
    ///
    /// # Returns
    ///
    /// - `Result<VersionLevel, PluginRegistryError>` - Comparison ordering or `InvalidVersion`.
    pub fn compare_semver(lhs: &str, rhs: &str) -> Result<VersionLevel, PluginRegistryError> {
        let left_core: String = Self::normalize_semver_core(lhs)
            .ok_or_else(|| PluginRegistryError::InvalidVersion(lhs.to_string()))?;
        let right_core: String = Self::normalize_semver_core(rhs)
            .ok_or_else(|| PluginRegistryError::InvalidVersion(rhs.to_string()))?;
        CompareVersion::compare_version(&left_core, &right_core)
            .map_err(|_| PluginRegistryError::InvalidVersion(format!("{lhs} vs {rhs}")))
    }

    /// Returns `true` when `candidate` lies inside the inclusive SemVer interval `[min_ver, max_ver]`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate semantic version string.
    /// - `&str` - Inclusive minimum semantic version string.
    /// - `Option<&str>` - Optional inclusive maximum semantic version string.
    ///
    /// # Returns
    ///
    /// - `Result<bool, PluginRegistryError>` - `true` when within range.
    pub fn version_satisfies_range(
        candidate: &str,
        min_ver: &str,
        max_ver: Option<&str>,
    ) -> Result<bool, PluginRegistryError> {
        let lower: VersionLevel = Self::compare_semver(candidate, min_ver)?;
        if lower == VersionLevel::Less {
            return Ok(false);
        }
        if let Some(upper_raw) = max_ver {
            let upper: VersionLevel = Self::compare_semver(candidate, upper_raw)?;
            if upper == VersionLevel::Greater {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Convenience status queries on `PluginCompatibilityReport`.
impl PluginCompatibilityReport {
    /// Returns `true` when `status` is `PluginCompatibilityStatus::Compatible`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the plugin passed all compatibility checks.
    #[must_use]
    pub fn is_compatible(&self) -> bool {
        self.get_status() == PluginCompatibilityStatus::Compatible
    }
}

/// Default `EuvPluginRegistry` permitting all built-in ecosystem capabilities for the current `euv-core` crate version.
impl Default for EuvPluginRegistry {
    /// Creates an empty registry pinned to `env!("CARGO_PKG_VERSION")` with all standard capabilities allowed.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `EuvPluginRegistry`.
    fn default() -> Self {
        Self::for_host_version(env!("CARGO_PKG_VERSION").to_string())
    }
}

/// Capability-gated plugin registration, SemVer compatibility verification, and topological load-order resolution.
impl EuvPluginRegistry {
    /// Creates a new plugin registry pinned to `host_version` with all standard capabilities allowed.
    ///
    /// # Arguments
    ///
    /// - `String` - Active `euv` host semantic version string.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized `EuvPluginRegistry`.
    #[must_use]
    pub fn for_host_version(host_version: String) -> Self {
        let mut allowed: BTreeSet<PluginCapability> = BTreeSet::new();
        for cap in [
            PluginCapability::UiComponents,
            PluginCapability::ThemePack,
            PluginCapability::DynamicCommands,
            PluginCapability::StorageAccess,
            PluginCapability::NetworkAccess,
            PluginCapability::PlatformBridge,
            PluginCapability::MediaCodec,
            PluginCapability::Game3dExtension,
            PluginCapability::DevTools,
            PluginCapability::Accessibility,
        ] {
            let _: bool = allowed.insert(cap);
        }
        Self {
            host_version,
            max_plugins: PLUGIN_REGISTRY_DEFAULT_MAX_PLUGINS,
            allowed_capabilities: allowed,
            manifests: BTreeMap::new(),
            enabled_ids: BTreeSet::new(),
        }
    }

    /// Replaces the allowed host capability set enforced on registration and validation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry reference.
    /// - `Iter` - Iterator yielding allowed `PluginCapability` values.
    pub fn set_allowed_capabilities<Iter>(&mut self, caps: Iter)
    where
        Iter: IntoIterator<Item = PluginCapability>,
    {
        let Self {
            allowed_capabilities,
            ..
        } = self;
        allowed_capabilities.clear();
        for cap in caps {
            let _: bool = allowed_capabilities.insert(cap);
        }
    }

    /// Returns `true` when `capability` is permitted by this registry's policy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    /// - `PluginCapability` - Capability variant to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when permitted.
    #[must_use]
    pub fn is_capability_allowed(&self, capability: PluginCapability) -> bool {
        let Self {
            allowed_capabilities,
            ..
        } = self;
        allowed_capabilities.contains(&capability)
    }

    /// Returns the number of registered plugins.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of registered manifests.
    #[must_use]
    pub fn len(&self) -> usize {
        let Self { manifests, .. } = self;
        manifests.len()
    }

    /// Returns `true` when no plugins are registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Audits `manifest` against schema version, identifier grammar, `CompareVersion` SemVer bounds, capability policy, and currently registered dependencies.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference providing host version, policy, and existing manifests.
    /// - `&EuvPluginManifest` - Candidate plugin manifest to audit.
    ///
    /// # Returns
    ///
    /// - `PluginCompatibilityReport` - Detailed compatibility verdict and issue list.
    #[must_use]
    pub fn validate_manifest(&self, manifest: &EuvPluginManifest) -> PluginCompatibilityReport {
        let host_ver: &str = self.get_host_version().as_str();
        let mut status: PluginCompatibilityStatus = PluginCompatibilityStatus::Compatible;
        let mut issues: Vec<String> = Vec::new();
        if let Err(err) = EuvPluginManifest::validate_plugin_id(manifest.get_id()) {
            status = PluginCompatibilityStatus::InvalidManifest;
            issues.push(err.to_string());
        }
        if manifest.get_schema_version() != PLUGIN_MANIFEST_SCHEMA_V1 {
            status = PluginCompatibilityStatus::InvalidManifest;
            issues.push(format!(
                "{PLUGIN_ERR_SCHEMA_MISMATCH}: v{}",
                manifest.get_schema_version()
            ));
        }
        if EuvPluginManifest::normalize_semver_core(manifest.get_version()).is_none() {
            status = PluginCompatibilityStatus::InvalidManifest;
            issues.push(format!(
                "{PLUGIN_ERR_INVALID_VERSION}: {}",
                manifest.get_version()
            ));
        }
        match EuvPluginManifest::compare_semver(host_ver, manifest.get_min_euv_version()) {
            Ok(VersionLevel::Less) => {
                if status == PluginCompatibilityStatus::Compatible {
                    status = PluginCompatibilityStatus::HostTooOld;
                }
                issues.push(format!(
                    "{PLUGIN_ERR_HOST_TOO_OLD}: host {host_ver} < min {}",
                    manifest.get_min_euv_version()
                ));
            }
            Err(err) => {
                status = PluginCompatibilityStatus::InvalidManifest;
                issues.push(err.to_string());
            }
            Ok(VersionLevel::Equal | VersionLevel::Greater) => {}
        }
        if let Some(max_host) = manifest.max_euv_version_ref() {
            match EuvPluginManifest::compare_semver(host_ver, max_host) {
                Ok(VersionLevel::Greater) => {
                    if status == PluginCompatibilityStatus::Compatible {
                        status = PluginCompatibilityStatus::HostTooNew;
                    }
                    issues.push(format!(
                        "{PLUGIN_ERR_HOST_TOO_NEW}: host {host_ver} > max {max_host}"
                    ));
                }
                Err(err) => {
                    status = PluginCompatibilityStatus::InvalidManifest;
                    issues.push(err.to_string());
                }
                Ok(VersionLevel::Equal | VersionLevel::Less) => {}
            }
        }
        for cap in manifest.get_capabilities().iter() {
            if !self.is_capability_allowed(*cap) {
                if status == PluginCompatibilityStatus::Compatible {
                    status = PluginCompatibilityStatus::CapabilityDenied;
                }
                issues.push(format!("{PLUGIN_ERR_CAPABILITY_DENIED}: {cap:?}"));
            }
        }
        let Self { manifests, .. } = self;
        for dep in manifest.get_dependencies().iter() {
            let dep_id: &str = dep.get_plugin_id().as_str();
            if let Some(installed) = manifests.get(dep_id) {
                match EuvPluginManifest::version_satisfies_range(
                    installed.get_version(),
                    dep.get_min_version(),
                    dep.max_version_ref(),
                ) {
                    Ok(true) => {}
                    Ok(false) => {
                        if status == PluginCompatibilityStatus::Compatible {
                            status = PluginCompatibilityStatus::DependencyIncompatible;
                        }
                        issues.push(format!(
                            "{PLUGIN_ERR_DEP_VERSION}: {dep_id}={} requires >= {}",
                            installed.get_version(),
                            dep.get_min_version()
                        ));
                    }
                    Err(err) => {
                        status = PluginCompatibilityStatus::InvalidManifest;
                        issues.push(err.to_string());
                    }
                }
            }
        }
        PluginCompatibilityReport::new(
            manifest.get_id().clone(),
            manifest.get_version().clone(),
            host_ver.to_string(),
            status,
            issues,
        )
    }

    /// Validates and registers `manifest` in deterministic lexicographic order, enabling it by default.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry reference.
    /// - `EuvPluginManifest` - Plugin manifest to register.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginRegistryError>` - `Ok(())` on acceptance or typed rejection reason.
    pub fn register(&mut self, manifest: EuvPluginManifest) -> Result<(), PluginRegistryError> {
        let cap_limit: usize = self.get_max_plugins();
        if self.len() >= cap_limit {
            return Err(PluginRegistryError::CapacityExceeded(cap_limit));
        }
        EuvPluginManifest::validate_plugin_id(manifest.get_id())?;
        if manifest.get_schema_version() != PLUGIN_MANIFEST_SCHEMA_V1 {
            return Err(PluginRegistryError::UnsupportedSchema(
                manifest.get_schema_version(),
            ));
        }
        if EuvPluginManifest::normalize_semver_core(manifest.get_version()).is_none() {
            return Err(PluginRegistryError::InvalidVersion(
                manifest.get_version().clone(),
            ));
        }
        let host_ver: String = self.get_host_version().clone();
        let host_ok: bool = EuvPluginManifest::version_satisfies_range(
            &host_ver,
            manifest.get_min_euv_version(),
            manifest.max_euv_version_ref(),
        )?;
        if !host_ok {
            return Err(PluginRegistryError::HostVersionMismatch {
                plugin_id: manifest.get_id().clone(),
                host_version: host_ver,
                min_euv_version: manifest.get_min_euv_version().clone(),
                max_euv_version: manifest.max_euv_version_ref().map(str::to_string),
            });
        }
        for cap in manifest.get_capabilities().iter() {
            if !self.is_capability_allowed(*cap) {
                return Err(PluginRegistryError::CapabilityDenied {
                    plugin_id: manifest.get_id().clone(),
                    capability: *cap,
                });
            }
        }
        for dep in manifest.get_dependencies().iter() {
            EuvPluginManifest::validate_plugin_id(dep.get_plugin_id())?;
            if EuvPluginManifest::normalize_semver_core(dep.get_min_version()).is_none() {
                return Err(PluginRegistryError::InvalidVersion(
                    dep.get_min_version().clone(),
                ));
            }
            if let Some(max_dep) = dep.max_version_ref()
                && EuvPluginManifest::normalize_semver_core(max_dep).is_none()
            {
                return Err(PluginRegistryError::InvalidVersion(max_dep.to_string()));
            }
        }
        let Self {
            manifests,
            enabled_ids,
            ..
        } = self;
        let plugin_id: String = manifest.get_id().clone();
        if manifests.contains_key(&plugin_id) {
            return Err(PluginRegistryError::DuplicatePlugin(plugin_id));
        }
        let _: Option<EuvPluginManifest> = manifests.insert(plugin_id.clone(), manifest);
        let _: bool = enabled_ids.insert(plugin_id);
        Ok(())
    }

    /// Removes `plugin_id` from the registry and enabled set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry reference.
    /// - `&str` - Plugin identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the plugin existed and was removed.
    pub fn unregister(&mut self, plugin_id: &str) -> bool {
        let Self {
            manifests,
            enabled_ids,
            ..
        } = self;
        let _: bool = enabled_ids.remove(plugin_id);
        manifests.remove(plugin_id).is_some()
    }

    /// Sets the runtime enabled state for a registered plugin.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry reference.
    /// - `&str` - Registered plugin identifier.
    /// - `bool` - Target enabled flag.
    ///
    /// # Returns
    ///
    /// - `Result<(), PluginRegistryError>` - `Ok(())` or `NotFound`.
    pub fn set_enabled(
        &mut self,
        plugin_id: &str,
        enabled: bool,
    ) -> Result<(), PluginRegistryError> {
        let Self {
            manifests,
            enabled_ids,
            ..
        } = self;
        if !manifests.contains_key(plugin_id) {
            return Err(PluginRegistryError::NotFound(plugin_id.to_string()));
        }
        if enabled {
            let _: bool = enabled_ids.insert(plugin_id.to_string());
        } else {
            let _: bool = enabled_ids.remove(plugin_id);
        }
        Ok(())
    }

    /// Returns `true` when `plugin_id` is currently registered and enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    /// - `&str` - Plugin identifier to query.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when enabled.
    #[must_use]
    pub fn is_enabled(&self, plugin_id: &str) -> bool {
        let Self { enabled_ids, .. } = self;
        enabled_ids.contains(plugin_id)
    }

    /// Looks up a registered manifest by identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    /// - `&str` - Plugin identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&EuvPluginManifest>` - Matching manifest reference.
    #[must_use]
    pub fn find(&self, plugin_id: &str) -> Option<&EuvPluginManifest> {
        let Self { manifests, .. } = self;
        manifests.get(plugin_id)
    }

    /// Returns all registered plugin manifests sorted lexicographically by canonical identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    ///
    /// # Returns
    ///
    /// - `Vec<&EuvPluginManifest>` - Deterministically sorted manifest references.
    #[must_use]
    pub fn list_sorted(&self) -> Vec<&EuvPluginManifest> {
        let Self { manifests, .. } = self;
        manifests.values().collect()
    }

    /// Computes a deterministic dependency-first topological load order across all enabled plugins using Kahn's algorithm with lexicographic tie-breaking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<String>, PluginRegistryError>` - Ordered plugin identifiers ready for initialization, or dependency/cycle error.
    pub fn resolve_load_order(&self) -> Result<Vec<String>, PluginRegistryError> {
        let Self {
            manifests,
            enabled_ids,
            ..
        } = self;
        let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
        let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for pid in enabled_ids.iter() {
            let _: Option<usize> = indegree.insert(pid.clone(), 0);
            let _: Option<Vec<String>> = dependents.insert(pid.clone(), Vec::new());
        }
        for pid in enabled_ids.iter() {
            let Some(manifest) = manifests.get(pid) else {
                continue;
            };
            for dep in manifest.get_dependencies().iter() {
                let dep_id: &str = dep.get_plugin_id().as_str();
                if !enabled_ids.contains(dep_id) {
                    return Err(PluginRegistryError::DependencyMissing {
                        plugin_id: pid.clone(),
                        dependency_id: dep_id.to_string(),
                    });
                }
                let Some(dep_manifest) = manifests.get(dep_id) else {
                    return Err(PluginRegistryError::DependencyMissing {
                        plugin_id: pid.clone(),
                        dependency_id: dep_id.to_string(),
                    });
                };
                let range_ok: bool = EuvPluginManifest::version_satisfies_range(
                    dep_manifest.get_version(),
                    dep.get_min_version(),
                    dep.max_version_ref(),
                )?;
                if !range_ok {
                    return Err(PluginRegistryError::DependencyVersionMismatch {
                        plugin_id: pid.clone(),
                        dependency_id: dep_id.to_string(),
                        installed_version: dep_manifest.get_version().clone(),
                        min_version: dep.get_min_version().clone(),
                    });
                }
                if let Some(deg) = indegree.get_mut(pid) {
                    *deg = deg.saturating_add(1);
                }
                if let Some(children) = dependents.get_mut(dep_id) {
                    children.push(pid.clone());
                }
            }
        }
        let mut ready: BTreeSet<String> = BTreeSet::new();
        for (pid, deg) in indegree.iter() {
            if *deg == 0 {
                let _: bool = ready.insert(pid.clone());
            }
        }
        let mut ordered: Vec<String> = Vec::with_capacity(enabled_ids.len());
        while let Some(next_id) = ready.pop_first() {
            ordered.push(next_id.clone());
            if let Some(children) = dependents.get(&next_id) {
                for child in children.iter() {
                    if let Some(deg) = indegree.get_mut(child) {
                        *deg = deg.saturating_sub(1);
                        if *deg == 0 {
                            let _: bool = ready.insert(child.clone());
                        }
                    }
                }
            }
        }
        if ordered.len() != enabled_ids.len() {
            let cycle_nodes: Vec<String> = indegree
                .into_iter()
                .filter_map(|(pid, deg): (String, usize)| if deg > 0 { Some(pid) } else { None })
                .collect();
            return Err(PluginRegistryError::DependencyCycle(cycle_nodes));
        }
        Ok(ordered)
    }
}
