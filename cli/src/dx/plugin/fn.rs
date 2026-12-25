use super::*;

/// Derives a sanitized canonical plugin identifier from a display name when `--id` is omitted.
///
/// # Arguments
///
/// - `&str` - Human-readable plugin name.
///
/// # Returns
///
/// - `String` - Canonical lowercase reverse-DNS plugin identifier.
#[must_use]
pub(crate) fn derive_plugin_id(name: &str) -> String {
    let mut slug: String = String::with_capacity(name.len());
    let mut prev_dash: bool = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let clean_slug: &str = slug.trim_matches('-');
    if clean_slug.is_empty() {
        format!("{CLI_PLUGIN_ID_PREFIX}sample")
    } else {
        format!("{CLI_PLUGIN_ID_PREFIX}{clean_slug}")
    }
}

/// Resolves a file or directory path into its concrete `euv-plugin.json` manifest path.
///
/// # Arguments
///
/// - `&Path` - User-supplied manifest file path or plugin directory.
///
/// # Returns
///
/// - `PathBuf` - Resolved `euv-plugin.json` file path.
#[must_use]
pub(crate) fn resolve_plugin_manifest_path(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.join(PLUGIN_MANIFEST_FILENAME)
    } else {
        path.to_path_buf()
    }
}

/// Scaffolds a valid `euv-plugin.json` manifest under `target_dir`.
///
/// # Arguments
///
/// - `&str` - Human-readable plugin display name.
/// - `Option<&str>` - Optional explicit plugin identifier.
/// - `&Path` - Target directory where `euv-plugin.json` will be written.
/// - `&str` - Minimum `euv` host version stamped onto the manifest.
///
/// # Returns
///
/// - `io::Result<PluginInitReport>` - Created manifest metadata or I/O validation error.
pub(crate) fn init_plugin_manifest(
    name: &str,
    explicit_id: Option<&str>,
    target_dir: &Path,
    min_euv_version: &str,
) -> io::Result<PluginInitReport> {
    let plugin_id: String = explicit_id
        .map(str::trim)
        .filter(|raw: &&str| !raw.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| derive_plugin_id(name));
    if let Err(err) = EuvPluginManifest::validate_plugin_id(&plugin_id) {
        return Err(Error::new(ErrorKind::InvalidInput, err.to_string()));
    }
    let effective_min: &str = if min_euv_version.trim().is_empty() {
        PLUGIN_DEFAULT_MIN_EUV_VERSION
    } else {
        min_euv_version.trim()
    };
    if EuvPluginManifest::normalize_semver_core(effective_min).is_none() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("invalid min euv version: {effective_min}"),
        ));
    }
    fs::create_dir_all(target_dir)?;
    let manifest_path: PathBuf = target_dir.join(PLUGIN_MANIFEST_FILENAME);
    if manifest_path.exists() {
        return Err(Error::new(
            ErrorKind::AlreadyExists,
            format!(
                "{CLI_PLUGIN_ERR_ALREADY_EXISTS}: {}",
                manifest_path.display()
            ),
        ));
    }
    let mut manifest: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        plugin_id,
        name.trim().to_string(),
        CLI_PLUGIN_DEFAULT_VERSION.to_string(),
        effective_min.to_string(),
    );
    let _: &mut EuvPluginManifest = manifest
        .set_author(CLI_PLUGIN_DEFAULT_AUTHOR.to_string())
        .set_description(CLI_PLUGIN_DEFAULT_DESC.to_string())
        .set_capabilities(vec![
            PluginCapability::UiComponents,
            PluginCapability::DynamicCommands,
        ])
        .set_entry_point(PLUGIN_DEFAULT_ENTRY_POINT.to_string());
    let json_body: String = manifest
        .to_json_pretty()
        .map_err(|err: serde_json::Error| Error::other(err.to_string()))?;
    fs::write(&manifest_path, format!("{json_body}\n"))?;
    Ok(PluginInitReport::new(manifest_path, manifest))
}

/// Parses and validates an `euv-plugin.json` manifest against `host_version`.
///
/// # Arguments
///
/// - `&Path` - Manifest file path or directory containing `euv-plugin.json`.
/// - `&str` - Active `euv` host semantic version string.
///
/// # Returns
///
/// - `io::Result<PluginCompatibilityReport>` - Compatibility verdict or file/parse error.
pub(crate) fn validate_plugin_manifest_file(
    path: &Path,
    host_version: &str,
) -> io::Result<PluginCompatibilityReport> {
    let manifest_path: PathBuf = resolve_plugin_manifest_path(path);
    if !manifest_path.is_file() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("{CLI_PLUGIN_ERR_MISSING_PATH}: {}", manifest_path.display()),
        ));
    }
    let raw: String = fs::read_to_string(&manifest_path)?;
    let manifest: EuvPluginManifest = EuvPluginManifest::from_json_str(&raw)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    let registry: EuvPluginRegistry = EuvPluginRegistry::for_host_version(host_version.to_string());
    Ok(registry.validate_manifest(&manifest))
}

/// Discovers, validates, and lexicographically sorts all `euv-plugin.json` manifests under `root_dir`.
///
/// # Arguments
///
/// - `&Path` - Directory containing plugin manifests or plugin subdirectories.
/// - `&str` - Active `euv` host semantic version string.
///
/// # Returns
///
/// - `io::Result<PluginListReport>` - Sorted discovery and compatibility summary.
pub(crate) fn list_plugins_in_dir(
    root_dir: &Path,
    host_version: &str,
) -> io::Result<PluginListReport> {
    if !root_dir.is_dir() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("{CLI_PLUGIN_ERR_MISSING_PATH}: {}", root_dir.display()),
        ));
    }
    let mut candidate_paths: Vec<PathBuf> = Vec::new();
    let root_manifest: PathBuf = root_dir.join(PLUGIN_MANIFEST_FILENAME);
    if root_manifest.is_file() {
        candidate_paths.push(root_manifest);
    }
    for entry_res in fs::read_dir(root_dir)? {
        let entry: DirEntry = entry_res?;
        let child_path: PathBuf = entry.path();
        if child_path.is_dir() {
            let nested: PathBuf = child_path.join(PLUGIN_MANIFEST_FILENAME);
            if nested.is_file() {
                candidate_paths.push(nested);
            }
        }
    }
    let registry: EuvPluginRegistry = EuvPluginRegistry::for_host_version(host_version.to_string());
    let mut entries: Vec<PluginListEntry> = Vec::with_capacity(candidate_paths.len());
    for manifest_path in candidate_paths.into_iter() {
        let raw: String = fs::read_to_string(&manifest_path)?;
        let manifest: EuvPluginManifest =
            EuvPluginManifest::from_json_str(&raw).map_err(|err: serde_json::Error| {
                Error::new(ErrorKind::InvalidData, err.to_string())
            })?;
        let compat: PluginCompatibilityReport = registry.validate_manifest(&manifest);
        entries.push(PluginListEntry::new(manifest_path, manifest, compat));
    }
    entries.sort_by(|lhs: &PluginListEntry, rhs: &PluginListEntry| {
        lhs.get_manifest().get_id().cmp(rhs.get_manifest().get_id())
    });
    Ok(PluginListReport::new(
        root_dir.to_path_buf(),
        host_version.to_string(),
        entries,
    ))
}

/// Formats a `PluginInitReport` for terminal display.
///
/// # Arguments
///
/// - `&PluginInitReport` - Created plugin manifest report.
///
/// # Returns
///
/// - `String` - Human-readable creation summary.
#[must_use]
pub(crate) fn format_plugin_init_report(report: &PluginInitReport) -> String {
    format!(
        "Created euv plugin manifest {} (id: {}, v{})",
        report.get_manifest_path().display(),
        report.get_manifest().get_id(),
        report.get_manifest().get_version(),
    )
}

/// Formats a `PluginCompatibilityReport` for terminal display.
///
/// # Arguments
///
/// - `&PluginCompatibilityReport` - Validation verdict.
///
/// # Returns
///
/// - `String` - Human-readable validation output.
#[must_use]
pub(crate) fn format_plugin_compatibility_report(report: &PluginCompatibilityReport) -> String {
    let badge: &str = if report.is_compatible() {
        CLI_PLUGIN_STATUS_OK
    } else {
        CLI_PLUGIN_STATUS_FAIL
    };
    let mut out: String = format!(
        "[{badge}] {} v{} (host euv v{}, status={:?})",
        report.get_plugin_id(),
        report.get_plugin_version(),
        report.get_host_version(),
        report.get_status(),
    );
    for issue in report.get_issues().iter() {
        out.push_str(&format!("\n  - {issue}"));
    }
    out
}

/// Formats a `PluginListReport` as a clean lexicographically sorted summary table.
///
/// # Arguments
///
/// - `&PluginListReport` - Discovered plugin list report.
///
/// # Returns
///
/// - `String` - Formatted plugin inventory output.
#[must_use]
pub(crate) fn format_plugin_list_report(report: &PluginListReport) -> String {
    let mut out: String = format!(
        "Plugins in {} (host euv v{}, total={}):",
        report.get_root_dir().display(),
        report.get_host_version(),
        report.get_plugins().len(),
    );
    for item in report.get_plugins().iter() {
        let badge: &str = if item.get_compatibility().is_compatible() {
            CLI_PLUGIN_STATUS_OK
        } else {
            CLI_PLUGIN_STATUS_FAIL
        };
        out.push_str(&format!(
            "\n  - [{}] {} v{} — {}",
            badge,
            item.get_manifest().get_id(),
            item.get_manifest().get_version(),
            item.get_manifest().get_name(),
        ));
    }
    out
}
