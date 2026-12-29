use super::*;

/// Strips optional `v`/`V` prefix and `+build` metadata, validates optional `-prerelease`, and splits `(core, prerelease)`.
///
/// # Arguments
///
/// - `&str` - Raw version or Git tag string.
///
/// # Returns
///
/// - `Option<(&str, Option<&str>)>` - Raw numeric core slice and optional prerelease suffix, or `None` when malformed.
#[must_use]
fn split_semver_segments(raw: &str) -> Option<(&str, Option<&str>)> {
    let trimmed: &str = raw.trim().trim_start_matches(['v', 'V']);
    let without_build: &str = match trimmed.split_once('+') {
        Some((left, build)) => {
            if build.is_empty()
                || !build
                    .bytes()
                    .all(|b: u8| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            {
                return None;
            }
            left
        }
        None => trimmed,
    };
    match without_build.split_once('-') {
        Some((left, suffix)) => {
            if suffix.is_empty()
                || !suffix
                    .bytes()
                    .all(|b: u8| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
            {
                return None;
            }
            Some((left, Some(suffix)))
        }
        None => Some((without_build, None)),
    }
}

/// Normalizes a raw semantic version or Git tag into `(core, prerelease)` where `core` is strictly `major.minor.patch` validated by `CompareVersion`.
///
/// # Arguments
///
/// - `&str` - Raw version or Git tag string.
///
/// # Returns
///
/// - `Option<(&str, Option<&str>)>` - Validated `major.minor.patch` slice and optional prerelease suffix, or `None` when malformed.
#[must_use]
pub(crate) fn split_strict_semver(raw: &str) -> Option<(&str, Option<&str>)> {
    let (core, pre): (&str, Option<&str>) = split_semver_segments(raw)?;
    let mut seg_count: usize = 0;
    for seg in core.split('.') {
        if seg.is_empty() || !seg.bytes().all(|b: u8| b.is_ascii_digit()) {
            return None;
        }
        seg_count += 1;
    }
    if seg_count != 3 || CompareVersion::compare_version(core, core).is_err() {
        return None;
    }
    Some((core, pre))
}

/// Normalizes a semantic version string into `(core, prerelease)` for `CompareVersion`, accepting 2-segment shorthands such as `"1.0"`.
///
/// # Arguments
///
/// - `&str` - Candidate or baseline version string.
///
/// # Returns
///
/// - `Option<(String, Option<String>)>` - Canonical `major.minor.patch` string and optional prerelease suffix, or `None` when malformed.
#[must_use]
fn normalize_lenient_semver(raw: &str) -> Option<(String, Option<String>)> {
    let (core, pre): (&str, Option<&str>) = split_semver_segments(raw)?;
    let mut seg_count: usize = 0;
    for seg in core.split('.') {
        if seg.is_empty() || !seg.bytes().all(|b: u8| b.is_ascii_digit()) {
            return None;
        }
        seg_count += 1;
    }
    let canonical: String = match seg_count {
        3 => core.to_string(),
        2 => format!("{core}.0"),
        _ => return None,
    };
    if CompareVersion::compare_version(&canonical, &canonical).is_err() {
        return None;
    }
    Some((canonical, pre.map(str::to_string)))
}

/// Returns `true` when `candidate` is greater than or equal to `baseline` using `CompareVersion::compare_version`.
///
/// # Arguments
///
/// - `&str` - Candidate version string (supports 2-segment shorthands such as `"1.0"`).
/// - `&str` - Baseline version string.
///
/// # Returns
///
/// - `bool` - `true` when `candidate >= baseline`.
#[must_use]
pub(crate) fn is_semver_at_least(candidate: &str, baseline: &str) -> bool {
    let (Some((cand_core, cand_pre)), Some((base_core, base_pre))) = (
        normalize_lenient_semver(candidate),
        normalize_lenient_semver(baseline),
    ) else {
        return candidate.trim() == baseline.trim();
    };
    match CompareVersion::compare_version(&cand_core, &base_core) {
        Ok(VersionLevel::Greater) => true,
        Ok(VersionLevel::Less) => false,
        Ok(VersionLevel::Equal) => match (cand_pre.as_deref(), base_pre.as_deref()) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(c_pre), Some(b_pre)) => c_pre >= b_pre,
        },
        Err(_) => false,
    }
}

/// Parses a `major.minor.patch` semantic version triple validated by `CompareVersion`.
///
/// # Arguments
///
/// - `&str` - Raw version or Git tag string.
///
/// # Returns
///
/// - `Option<(u64, u64, u64)>` - Parsed `(major, minor, patch)` tuple, or `None` when malformed.
#[must_use]
pub(crate) fn parse_semver_triple(raw: &str) -> Option<(u64, u64, u64)> {
    let (core, _): (&str, Option<&str>) = split_strict_semver(raw)?;
    let parts: Vec<&str> = core.split('.').collect();
    let major: u64 = parts.first()?.parse::<u64>().ok()?;
    let minor: u64 = parts.get(1)?.parse::<u64>().ok()?;
    let patch: u64 = parts.get(2)?.parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Returns `true` when `raw` carries a semantic-version prerelease identifier.
///
/// # Arguments
///
/// - `&str` - Raw version or Git tag string.
///
/// # Returns
///
/// - `bool` - `true` when a prerelease segment is present.
#[must_use]
fn is_semver_prerelease(raw: &str) -> bool {
    split_strict_semver(raw).is_some_and(|(_, pre): (&str, Option<&str>)| pre.is_some())
}

/// Returns `true` when `candidate` represents a strictly newer stable semantic version than `current`.
///
/// # Arguments
///
/// - `&str` - Currently installed version string.
/// - `&str` - Candidate release tag or version string.
///
/// # Returns
///
/// - `bool` - `true` when `candidate` is not a prerelease and `candidate > current` under `CompareVersion`.
#[must_use]
pub(crate) fn is_semver_newer(current: &str, candidate: &str) -> bool {
    is_semver_newer_than_effective(current, 0, candidate)
}

/// Encodes a semantic version string into a monotonic non-zero `u64` compatible with `WasmDownloadRequest`.
///
/// # Arguments
///
/// - `&str` - Version or Git tag string.
///
/// # Returns
///
/// - `u64` - Packed version integer (`>= 1`).
#[must_use]
pub(crate) fn semver_to_u64(raw: &str) -> u64 {
    match parse_semver_triple(raw) {
        Some((major, minor, patch)) => major
            .saturating_mul(1_000_000)
            .saturating_add(minor.saturating_mul(1_000))
            .saturating_add(patch)
            .max(1),
        None => 1,
    }
}

/// Decodes a packed `semver_to_u64` integer back into a `(major, minor, patch)` triple.
///
/// # Arguments
///
/// - `u64` - Packed version integer (`0` when unset).
///
/// # Returns
///
/// - `Option<(u64, u64, u64)>` - Decoded `(major, minor, patch)` triple, or `None` when `code == 0`.
#[must_use]
pub(crate) fn semver_triple_from_u64(code: u64) -> Option<(u64, u64, u64)> {
    if code == 0 {
        return None;
    }
    Some((code / 1_000_000, (code / 1_000) % 1_000, code % 1_000))
}

/// Formats a packed `semver_to_u64` integer into a canonical `major.minor.patch` string.
///
/// # Arguments
///
/// - `u64` - Packed version integer.
///
/// # Returns
///
/// - `String` - Formatted semantic version string (for example `"0.73.30"`).
#[must_use]
pub(crate) fn format_semver_code(code: u64) -> String {
    match semver_triple_from_u64(code) {
        Some((major, minor, patch)) => format!("{major}.{minor}.{patch}"),
        None => RELEASE_ZERO_VERSION.to_string(),
    }
}

/// Returns `true` when `candidate` is strictly newer than the effective version `max(current, applied_wasm_code)` using `CompareVersion::compare_version`.
///
/// # Arguments
///
/// - `&str` - Currently installed native semantic version string.
/// - `u64` - Packed numeric version of any applied dynamic WASM patch (`0` when none).
/// - `&str` - Candidate published release tag or version string.
///
/// # Returns
///
/// - `bool` - `true` when `candidate` is a stable version strictly newer than the effective running version.
#[must_use]
pub(crate) fn is_semver_newer_than_effective(
    current: &str,
    applied_wasm_code: u64,
    candidate: &str,
) -> bool {
    let Some((cand_core, cand_pre)) = split_strict_semver(candidate) else {
        return false;
    };
    if cand_pre.is_some() {
        return false;
    }
    let Some((native_core, native_pre)) = split_strict_semver(current) else {
        return false;
    };
    let wasm_ver: String = if applied_wasm_code > 0 {
        format_semver_code(applied_wasm_code)
    } else {
        String::new()
    };
    let (eff_core, eff_is_pre): (&str, bool) = if applied_wasm_code > 0 {
        match CompareVersion::compare_version(&wasm_ver, native_core) {
            Ok(VersionLevel::Greater) => (wasm_ver.as_str(), false),
            Ok(VersionLevel::Equal) if native_pre.is_some() => (wasm_ver.as_str(), false),
            _ => (native_core, native_pre.is_some()),
        }
    } else {
        (native_core, native_pre.is_some())
    };
    match CompareVersion::compare_version(cand_core, eff_core) {
        Ok(VersionLevel::Greater) => true,
        Ok(VersionLevel::Equal) => eff_is_pre,
        _ => false,
    }
}

/// Sanitizes an arbitrary identifier into a single traversal-safe filesystem path segment.
///
/// # Arguments
///
/// - `&str` - Raw repository slug, tag, or filename.
///
/// # Returns
///
/// - `String` - Safe ASCII segment containing only alphanumerics, `.`, `-`, and `_`.
#[must_use]
pub(crate) fn sanitize_path_segment(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    let trimmed: &str = cleaned.trim_matches('.');
    if trimmed.is_empty() {
        RELEASE_FALLBACK_SEGMENT.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Returns `true` when `seg` is a non-traversal ASCII repository owner or name segment.
///
/// # Arguments
///
/// - `&str` - Single path segment from a `owner/repo` slug.
///
/// # Returns
///
/// - `bool` - `true` when `seg` is valid.
#[must_use]
fn is_valid_repo_segment(seg: &str) -> bool {
    seg != "."
        && seg != ".."
        && seg
            .chars()
            .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.')
}

/// Validates a GitHub `owner/repo` slug without whitespace or path traversal.
///
/// # Arguments
///
/// - `&str` - Candidate repository slug.
///
/// # Returns
///
/// - `bool` - `true` when `slug` contains exactly two valid non-empty segments.
#[must_use]
pub(crate) fn is_valid_repo_slug(slug: &str) -> bool {
    let trimmed: &str = slug.trim();
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return false;
    }
    is_valid_repo_segment(parts[0]) && is_valid_repo_segment(parts[1])
}

/// Validates that `url` begins with `http://` or `https://` and contains no control characters or whitespace.
///
/// # Arguments
///
/// - `&str` - Candidate release asset or API URL.
///
/// # Returns
///
/// - `bool` - `true` when `url` is safe to request.
#[must_use]
pub(crate) fn is_valid_release_url(url: &str) -> bool {
    is_valid_external_url(url)
}

/// Formats a byte count into a compact human-readable label (`B`, `KB`, `MB`).
///
/// # Arguments
///
/// - `u64` - Byte count.
///
/// # Returns
///
/// - `String` - Formatted byte size string.
#[must_use]
pub(crate) fn format_byte_size(bytes: u64) -> String {
    if bytes >= 1_048_576 {
        format!("{:.2} MB", (bytes as f64) / 1_048_576.0)
    } else if bytes >= 1_024 {
        format!("{:.1} KB", (bytes as f64) / 1_024.0)
    } else {
        format!("{bytes} B")
    }
}

/// Parses a single GitHub release JSON object value into a `ReleaseInfo`.
///
/// # Arguments
///
/// - `&Value` - Parsed JSON object representing one GitHub release.
///
/// # Returns
///
/// - `Result<ReleaseInfo, String>` - Parsed release metadata or diagnostic error.
fn parse_github_release_value(root: &Value) -> Result<ReleaseInfo, String> {
    let tag_name: String = root
        .get(GH_KEY_TAG_NAME)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
        .ok_or_else(|| UPDATER_ERR_MISSING_TAG.to_string())?
        .to_string();
    let version: String = tag_name.trim_start_matches(['v', 'V']).to_string();
    let title: String = root
        .get(GH_KEY_NAME)
        .and_then(Value::as_str)
        .filter(|val: &&str| !val.trim().is_empty())
        .unwrap_or(tag_name.as_str())
        .to_string();
    let notes: String = root
        .get(GH_KEY_BODY)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let html_url: String = root
        .get(GH_KEY_HTML_URL)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let published_at: String = root
        .get(GH_KEY_PUBLISHED_AT)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let draft: bool = root
        .get(GH_KEY_DRAFT)
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let prerelease: bool = root
        .get(GH_KEY_PRERELEASE)
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut assets: Vec<ReleaseAsset> = Vec::new();
    if let Some(items) = root.get(GH_KEY_ASSETS).and_then(Value::as_array) {
        for item in items.iter() {
            let Some(name) = item
                .get(GH_KEY_NAME)
                .and_then(Value::as_str)
                .filter(|val: &&str| !val.is_empty())
            else {
                continue;
            };
            let Some(url) = item
                .get(GH_KEY_DOWNLOAD_URL)
                .and_then(Value::as_str)
                .filter(|val: &&str| is_valid_release_url(val))
            else {
                continue;
            };
            let size_bytes: u64 = item.get(GH_KEY_SIZE).and_then(Value::as_u64).unwrap_or(0);
            let content_type: String = item
                .get(GH_KEY_CONTENT_TYPE)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            assets.push(ReleaseAsset::new(
                name.to_string(),
                url.to_string(),
                size_bytes,
                content_type,
            ));
        }
    }
    Ok(ReleaseInfo {
        tag_name,
        version,
        title,
        notes,
        html_url,
        published_at,
        draft,
        prerelease,
        assets,
    })
}

/// Parses a single GitHub REST API release JSON object payload into a `ReleaseInfo`.
///
/// # Arguments
///
/// - `&str` - Raw JSON response text.
///
/// # Returns
///
/// - `Result<ReleaseInfo, String>` - Parsed release metadata or diagnostic error.
pub(crate) fn parse_github_release_json(json_text: &str) -> Result<ReleaseInfo, String> {
    let root: Value = from_str::<Value>(json_text)
        .map_err(|err: serde_json::Error| format!("invalid release JSON: {err}"))?;
    parse_github_release_value(&root)
}

/// Parses a GitHub REST API `/releases` JSON array (or single release object fallback) into a release list.
///
/// # Arguments
///
/// - `&str` - Raw JSON response text.
///
/// # Returns
///
/// - `Result<Vec<ReleaseInfo>, String>` - Parsed releases in feed order, or a diagnostic error.
pub(crate) fn parse_github_releases_json(json_text: &str) -> Result<Vec<ReleaseInfo>, String> {
    let root: Value = from_str::<Value>(json_text)
        .map_err(|err: serde_json::Error| format!("invalid release JSON: {err}"))?;
    match &root {
        Value::Array(items) => {
            let mut releases: Vec<ReleaseInfo> = Vec::with_capacity(items.len());
            for item in items.iter() {
                if let Ok(info) = parse_github_release_value(item) {
                    releases.push(info);
                }
            }
            Ok(releases)
        }
        Value::Object(_) => Ok(vec![parse_github_release_value(&root)?]),
        _ => Err(UPDATER_ERR_INVALID_RELEASES.to_string()),
    }
}

/// Parses a standard `SHA256SUMS.txt` file into a map from filename to lowercase 64-hex digest.
///
/// # Arguments
///
/// - `&str` - Raw `SHA256SUMS.txt` text.
///
/// # Returns
///
/// - `BTreeMap<String, String>` - Mapping of asset filename to lowercase SHA-256 hex digest.
#[must_use]
pub(crate) fn parse_sha256sums_text(text: &str) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed.splitn(2, char::is_whitespace).collect();
        if parts.len() != 2 {
            continue;
        }
        let digest_raw: &str = parts[0];
        let file_raw: &str = parts[1];
        let digest: String = digest_raw.trim().to_ascii_lowercase();
        let file: &str = file_raw.trim().trim_start_matches('*');
        if digest.len() == 64
            && digest.bytes().all(|b: u8| b.is_ascii_hexdigit())
            && !file.is_empty()
        {
            let _: Option<String> = map.insert(file.to_string(), digest);
        }
    }
    map
}

/// Resolves the ordered priority list of installer filename suffixes for `target`.
///
/// # Arguments
///
/// - `&ReleaseTarget` - Active platform and CPU architecture descriptor.
///
/// # Returns
///
/// - `&'static [&'static str]` - Ordered lowercase filename suffixes to match.
#[must_use]
pub(crate) fn installer_suffixes_for_target(target: &ReleaseTarget) -> &'static [&'static str] {
    let arch: String = target.get_arch().to_ascii_lowercase();
    let is_arm64: bool = arch == ARCH_AARCH64 || arch == ARCH_ARM64;
    let is_x64: bool = arch == ARCH_X86_64 || arch == ARCH_AMD64;
    let is_arm32: bool = arch == ARCH_ARM;
    match target.get_platform() {
        PlatformKind::MacOs => {
            if is_arm64 {
                &SUFFIXES_MACOS_ARM64
            } else {
                &SUFFIXES_MACOS_X64
            }
        }
        PlatformKind::Windows => {
            if is_arm64 {
                &SUFFIXES_WIN_ARM64
            } else {
                &SUFFIXES_WIN_X64
            }
        }
        PlatformKind::Linux | PlatformKind::Terminal | PlatformKind::TerminalCli => {
            if is_arm64 {
                &SUFFIXES_LINUX_ARM64
            } else if is_x64 {
                &SUFFIXES_LINUX_X64
            } else {
                &[]
            }
        }
        PlatformKind::Android => {
            if is_arm64 {
                &SUFFIXES_ANDROID_ARM64
            } else if is_arm32 {
                &SUFFIXES_ANDROID_ARMV7
            } else if is_x64 {
                &SUFFIXES_ANDROID_X64
            } else {
                &[]
            }
        }
        PlatformKind::Ios | PlatformKind::IpadOs => {
            if target.get_is_simulator() {
                if is_x64 {
                    &SUFFIXES_IOS_SIM_X64
                } else {
                    &SUFFIXES_IOS_SIM_ARM64
                }
            } else {
                &SUFFIXES_IOS_DEVICE
            }
        }
        PlatformKind::Web => &SUFFIXES_WEB,
        _ => &[],
    }
}

/// Extracts an embedded `major.minor.patch` semantic version triple from a release asset filename, if present.
///
/// # Arguments
///
/// - `&str` - Release asset filename.
///
/// # Returns
///
/// - `Option<(u64, u64, u64)>` - Embedded `(major, minor, patch)` triple, or `None` when unversioned.
#[must_use]
fn extract_filename_semver(name: &str) -> Option<(u64, u64, u64)> {
    for token in name.split(['-', '_']) {
        let mut candidate: &str = token.trim_start_matches(['v', 'V']);
        loop {
            if let Some(triple) = parse_semver_triple(candidate) {
                return Some(triple);
            }
            let Some((prefix, suffix)) = candidate.rsplit_once('.') else {
                break;
            };
            if suffix.is_empty() || suffix.bytes().all(|b: u8| b.is_ascii_digit()) {
                break;
            }
            candidate = prefix;
        }
    }
    None
}

/// Returns `true` when `asset` either embeds no semantic version or embeds the expected release version.
///
/// # Arguments
///
/// - `&ReleaseAsset` - Candidate release asset.
/// - `Option<(u64, u64, u64)>` - Expected parent release semantic version triple.
///
/// # Returns
///
/// - `bool` - `true` when `asset` is consistent with the release version.
#[must_use]
fn asset_matches_release_version(asset: &ReleaseAsset, expected: Option<(u64, u64, u64)>) -> bool {
    match (expected, extract_filename_semver(asset.get_name())) {
        (Some(rel_ver), Some(asset_ver)) => asset_ver == rel_ver,
        _ => true,
    }
}

/// Finds the first release asset matching `suffix` and optional parent release semantic version.
///
/// # Arguments
///
/// - `&[ReleaseAsset]` - Release asset slice.
/// - `&str` - Lowercase filename suffix.
/// - `Option<(u64, u64, u64)>` - Optional expected parent release version triple.
///
/// # Returns
///
/// - `Option<ReleaseAsset>` - Cloned matching asset, if any.
#[must_use]
fn find_asset_by_suffix(
    assets: &[ReleaseAsset],
    suffix: &str,
    expected_ver: Option<(u64, u64, u64)>,
) -> Option<ReleaseAsset> {
    assets
        .iter()
        .find(|asset: &&ReleaseAsset| {
            asset.get_name().to_ascii_lowercase().ends_with(suffix)
                && asset_matches_release_version(asset, expected_ver)
        })
        .cloned()
}

/// Selects the matching native installer, dynamic `.wasm` asset, and `SHA256SUMS.txt` manifest for `target`, enforcing optional filename SemVer consistency.
///
/// # Arguments
///
/// - `&[ReleaseAsset]` - Release assets returned by GitHub.
/// - `&ReleaseTarget` - Active target platform descriptor.
/// - `Option<(u64, u64, u64)>` - Optional parent release semantic version triple.
///
/// # Returns
///
/// - `ReleaseAssetSelection` - Best-matching assets for `target`.
#[must_use]
pub(crate) fn select_release_assets_for_version(
    assets: &[ReleaseAsset],
    target: &ReleaseTarget,
    expected_ver: Option<(u64, u64, u64)>,
) -> ReleaseAssetSelection {
    let mut installer: Option<ReleaseAsset> = None;
    for &suffix in installer_suffixes_for_target(target) {
        if let Some(found) = find_asset_by_suffix(assets, suffix, expected_ver) {
            installer = Some(found);
            break;
        }
    }
    let wasm: Option<ReleaseAsset> =
        find_asset_by_suffix(assets, RELEASE_GUEST_WASM_GZ_SUFFIX, expected_ver)
            .or_else(|| find_asset_by_suffix(assets, RELEASE_GUEST_WASM_SUFFIX, expected_ver))
            .or_else(|| find_asset_by_suffix(assets, RELEASE_DYNAMIC_WASM_SUFFIX, expected_ver))
            .or_else(|| find_asset_by_suffix(assets, RELEASE_WASM_EXT, expected_ver))
            .or_else(|| find_asset_by_suffix(assets, RELEASE_WEB_WASM_TAR_SUFFIX, expected_ver));
    let checksums: Option<ReleaseAsset> = assets
        .iter()
        .find(|asset: &&ReleaseAsset| {
            asset
                .get_name()
                .eq_ignore_ascii_case(RELEASE_CHECKSUMS_FILENAME)
        })
        .cloned();
    ReleaseAssetSelection {
        installer,
        wasm,
        checksums,
    }
}

/// Selects the highest-version published, non-draft, non-prerelease GitHub release carrying at least one downloadable artifact for `target`.
///
/// # Arguments
///
/// - `&[ReleaseInfo]` - Candidate GitHub releases parsed from `/releases`.
/// - `&ReleaseTarget` - Active target platform and architecture descriptor.
///
/// # Returns
///
/// - `Option<(ReleaseInfo, ReleaseAssetSelection)>` - Winning published release and its matched assets, or `None` when none match.
#[must_use]
pub(crate) fn select_latest_published_release(
    releases: &[ReleaseInfo],
    target: &ReleaseTarget,
) -> Option<(ReleaseInfo, ReleaseAssetSelection)> {
    let mut best: Option<(String, ReleaseInfo, ReleaseAssetSelection)> = None;
    for rel in releases.iter() {
        if rel.get_draft() || rel.get_prerelease() || is_semver_prerelease(rel.get_version()) {
            continue;
        }
        let Some((ver_core, _)) = split_strict_semver(rel.get_version()) else {
            continue;
        };
        let selection: ReleaseAssetSelection = select_release_assets_for_version(
            rel.get_assets(),
            target,
            parse_semver_triple(rel.get_version()),
        );
        if !selection.has_downloadable_asset() {
            continue;
        }
        let replaces: bool = match &best {
            Some((best_core, _, _)) => {
                CompareVersion::compare_version(ver_core, best_core) == Ok(VersionLevel::Greater)
            }
            None => true,
        };
        if replaces {
            best = Some((ver_core.to_string(), rel.clone(), selection));
        }
    }
    best.map(|(_, rel, sel): (String, ReleaseInfo, ReleaseAssetSelection)| (rel, sel))
}

/// Extracts raw `.wasm` binary bytes from either a direct `.wasm` file or a gzip-compressed POSIX USTAR `.tar.gz` archive.
///
/// # Arguments
///
/// - `&[u8]` - Downloaded raw `.wasm` or `.tar.gz` bytes.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Validated `.wasm` bytes beginning with `\0asm`, or diagnostic error.
pub(crate) fn extract_wasm_from_payload(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.starts_with(WASM_BINARY_MAGIC) {
        return Ok(bytes.to_vec());
    }
    let tar_bytes: Vec<u8> = inflate_gzip(bytes)?;
    if tar_bytes.starts_with(WASM_BINARY_MAGIC) {
        return Ok(tar_bytes);
    }
    let mut offset: usize = 0;
    while offset.saturating_add(USTAR_BLOCK_BYTES) <= tar_bytes.len() {
        let header: &[u8] = &tar_bytes[offset..offset + USTAR_BLOCK_BYTES];
        if header.iter().all(|b: &u8| *b == 0) {
            break;
        }
        let name_end: usize = header[..100]
            .iter()
            .position(|b: &u8| *b == 0)
            .unwrap_or(100);
        let entry_name: &str = from_utf8(&header[..name_end]).unwrap_or("");
        let size_raw: &str = from_utf8(&header[124..136])
            .unwrap_or("")
            .trim_matches(|ch: char| ch == '\0' || ch == ' ');
        let entry_size: usize = usize::from_str_radix(size_raw, 8).unwrap_or(0);
        let data_start: usize = offset + USTAR_BLOCK_BYTES;
        let data_end: usize = data_start.saturating_add(entry_size);
        if data_end > tar_bytes.len() {
            break;
        }
        if entry_name.to_ascii_lowercase().ends_with(RELEASE_WASM_EXT)
            && tar_bytes[data_start..data_end].starts_with(WASM_BINARY_MAGIC)
        {
            return Ok(tar_bytes[data_start..data_end].to_vec());
        }
        let padded: usize = entry_size.div_ceil(USTAR_BLOCK_BYTES) * USTAR_BLOCK_BYTES;
        offset = data_start.saturating_add(padded);
    }
    Err(UPDATER_ERR_NO_WASM_IN_TAR.to_string())
}

/// Parses the final non-redirect total entity byte length from a possibly redirect-chained HTTP header dump (`Content-Range` total takes precedence on HTTP 206 resumes; when HTTP 206 omits `Content-Range`, `resume_offset` is added to remaining `Content-Length`).
///
/// # Arguments
///
/// - `&str` - Raw HTTP response header text written by `curl -D`.
/// - `u64` - Existing `.part` resume byte offset before the transfer began.
///
/// # Returns
///
/// - `u64` - Final entity total length in bytes, or `0` when absent or still on a 3xx redirect hop.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn parse_final_content_length_with_resume(
    headers_text: &str,
    resume_offset: u64,
) -> u64 {
    let mut final_total: u64 = 0;
    let mut current_status: u16 = 200;
    let mut block_content_length: u64 = 0;
    let mut block_range_total: u64 = 0;
    for raw_line in headers_text.lines() {
        let trimmed: &str = raw_line.trim();
        let lower: String = trimmed.to_ascii_lowercase();
        if lower.starts_with("http/") {
            if (200..300).contains(&current_status) {
                let candidate: u64 = if block_range_total > 0 {
                    block_range_total
                } else if current_status == 206 && block_content_length > 0 {
                    resume_offset.saturating_add(block_content_length)
                } else {
                    block_content_length
                };
                if candidate > 0 {
                    final_total = candidate;
                }
            }
            current_status = lower
                .split_whitespace()
                .nth(1)
                .and_then(|code: &str| code.parse::<u16>().ok())
                .unwrap_or(0);
            block_content_length = 0;
            block_range_total = 0;
        } else if let Some(rest) = lower.strip_prefix(HTTP_HDR_CONTENT_RANGE) {
            if let Some((_, total_str)) = rest.rsplit_once('/')
                && let Ok(parsed) = total_str.trim().parse::<u64>()
                && parsed > 0
            {
                block_range_total = parsed;
            }
        } else if let Some(rest) = lower.strip_prefix(HTTP_HDR_CONTENT_LENGTH)
            && let Ok(parsed) = rest.trim().parse::<u64>()
        {
            block_content_length = parsed;
        }
    }
    if (200..300).contains(&current_status) {
        let candidate: u64 = if block_range_total > 0 {
            block_range_total
        } else if current_status == 206 && block_content_length > 0 {
            resume_offset.saturating_add(block_content_length)
        } else {
            block_content_length
        };
        if candidate > 0 {
            final_total = candidate;
        }
    }
    final_total
}

/// Determines whether an updated OS progress notification should be emitted now without spamming the OS bar.
///
/// # Arguments
///
/// - `Option<u8>` - Previously emitted percentage.
/// - `u64` - Timestamp (ms) of the previous notification.
/// - `Option<u8>` - Current percentage (`None` when indeterminate).
/// - `u64` - Current timestamp (ms).
/// - `bool` - Forces emission for lifecycle boundaries (start, verifying, ready, failed).
///
/// # Returns
///
/// - `bool` - `true` when the notification should be emitted.
#[must_use]
pub(crate) fn should_emit_update_notification(
    last_pct: Option<u8>,
    last_ms: u64,
    next_pct: Option<u8>,
    now_ms: u64,
    force: bool,
) -> bool {
    if force || last_ms == 0 {
        return true;
    }
    let elapsed_ok: bool = now_ms.saturating_sub(last_ms) >= RELEASE_NOTIFY_INTERVAL_MS;
    match (last_pct, next_pct) {
        (Some(prev), Some(next)) => {
            if next == 100 && prev < 100 {
                true
            } else {
                next.abs_diff(prev) >= RELEASE_NOTIFY_MIN_PCT_STEP && elapsed_ok
            }
        }
        (None, Some(_)) => true,
        _ => elapsed_ok,
    }
}

/// Builds deterministic `curl` CLI arguments for a streaming release transfer.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` URL.
/// - `&str` - Temporary header dump path.
/// - `&str` - Destination `.part` file path.
/// - `bool` - Whether to pass `-C -` to resume partial transfers.
/// - `bool` - Whether to include the GitHub JSON `Accept` header.
///
/// # Returns
///
/// - `Vec<String>` - Argument vector passed to `curl`.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn build_curl_args(
    url: &str,
    hdr_path: &str,
    part_path: &str,
    resume: bool,
    json_accept: bool,
) -> Vec<String> {
    let mut args: Vec<String> = vec![
        UPDATER_CURL_FLAGS.to_string(),
        UPDATER_CURL_NO_BUFFER.to_string(),
        UPDATER_CURL_RETRY.to_string(),
        "2".to_string(),
        UPDATER_CURL_CONNECT_TIMEOUT.to_string(),
        "15".to_string(),
        UPDATER_CURL_MAX_TIME.to_string(),
        "600".to_string(),
        UPDATER_CURL_SPEED_LIMIT_FLAG.to_string(),
        UPDATER_CURL_SPEED_LIMIT_BYTES.to_string(),
        UPDATER_CURL_SPEED_TIME_FLAG.to_string(),
        UPDATER_CURL_SPEED_TIME_SECS.to_string(),
        "-A".to_string(),
        UPDATER_USER_AGENT.to_string(),
    ];
    if json_accept {
        args.push("-H".to_string());
        args.push(UPDATER_ACCEPT_HEADER.to_string());
    }
    if resume {
        args.push("-C".to_string());
        args.push("-".to_string());
    }
    args.push("-D".to_string());
    args.push(hdr_path.to_string());
    args.push("-o".to_string());
    args.push(part_path.to_string());
    args.push(url.to_string());
    args
}

/// Resolves the compile-time default target platform and architecture descriptor.
///
/// # Returns
///
/// - `ReleaseTarget` - Active runtime target descriptor.
#[must_use]
pub(crate) fn current_release_target() -> ReleaseTarget {
    if let Some(overridden) = ReleaseTarget::guest_host_override() {
        return overridden;
    }
    let platform: PlatformKind = detect_current_platform();
    let arch: &'static str = if cfg!(target_arch = "aarch64") {
        ARCH_AARCH64
    } else if cfg!(target_arch = "x86_64") {
        ARCH_X86_64
    } else if cfg!(target_arch = "arm") {
        ARCH_ARM
    } else {
        ARCH_WASM32
    };
    let is_simulator: bool = cfg!(target_abi = "sim");
    ReleaseTarget::new(platform, arch.to_string(), is_simulator)
}

/// Resolves the default download staging directory for `repo_slug`.
///
/// # Arguments
///
/// - `&str` - GitHub `owner/repo` slug.
///
/// # Returns
///
/// - `PathBuf` - Default staging directory path.
#[must_use]
pub(crate) fn default_updates_dir(repo_slug: &str) -> PathBuf {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let base: PathBuf = resolve_persistent_updates_root();
        base.join(sanitize_path_segment(repo_slug))
    }
    #[cfg(target_arch = "wasm32")]
    {
        PathBuf::from(sanitize_path_segment(repo_slug))
    }
}

/// Resolves the persistent root directory storing cached updates and active dynamic `.wasm` state.
///
/// # Returns
///
/// - `PathBuf` - Persistent root directory path (falling back to OS temp only when data env vars are unset).
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn resolve_persistent_updates_root() -> PathBuf {
    if let Some(raw) = env::var_os(ENV_EUV_UPDATES_DIR)
        && !raw.is_empty()
    {
        return PathBuf::from(raw);
    }
    if let Some(xdg) = env::var_os(ENV_XDG_DATA_HOME)
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join(RELEASE_UPDATES_DIR_NAME);
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = env::var_os(ENV_HOME)
        && !home.is_empty()
    {
        return PathBuf::from(home)
            .join(MACOS_APP_SUPPORT_REL)
            .join(RELEASE_UPDATES_DIR_NAME);
    }
    #[cfg(windows)]
    if let Some(local) = env::var_os(ENV_LOCALAPPDATA)
        && !local.is_empty()
    {
        return PathBuf::from(local).join(RELEASE_UPDATES_DIR_NAME);
    }
    #[cfg(all(not(target_os = "macos"), not(windows)))]
    if let Some(home) = env::var_os(ENV_HOME)
        && !home.is_empty()
    {
        return PathBuf::from(home)
            .join(LINUX_LOCAL_SHARE_REL)
            .join(RELEASE_UPDATES_DIR_NAME);
    }
    env::temp_dir().join(RELEASE_UPDATES_DIR_NAME)
}

/// Atomically writes `bytes` to `dest` via a sibling temporary file and rename.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
/// - `&[u8]` - Raw file bytes to write.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` on atomic commit, or underlying filesystem I/O error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_atomic_bytes(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let tmp_path: PathBuf = PathBuf::from(format!("{}{RELEASE_TMP_EXT}", dest.display()));
    if let Err(err) = fs::write(&tmp_path, bytes) {
        let _: io::Result<()> = fs::remove_file(&tmp_path);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp_path, dest) {
        let _: io::Result<()> = fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

/// Returns the path of the persisted active dynamic `.wasm` manifest inside `download_dir`.
///
/// # Arguments
///
/// - `&Path` - Updater download root directory.
///
/// # Returns
///
/// - `PathBuf` - Path to `active_wasm.json`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn active_wasm_manifest_path(download_dir: &Path) -> PathBuf {
    download_dir.join(RELEASE_ACTIVE_WASM_MANIFEST)
}

/// Atomically writes `record` to `<download_dir>/active_wasm.json`.
///
/// # Arguments
///
/// - `&Path` - Updater download root directory.
/// - `&PersistedWasmRecord` - Verified active dynamic `.wasm` record.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when persisted atomically, or I/O/serialization error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_active_wasm_manifest(
    download_dir: &Path,
    record: &PersistedWasmRecord,
) -> io::Result<()> {
    let payload: String = match to_string_pretty(record) {
        Ok(text) => text,
        Err(err) => return Err(io::Error::new(ErrorKind::InvalidData, err)),
    };
    let manifest_path: PathBuf = active_wasm_manifest_path(download_dir);
    write_atomic_bytes(&manifest_path, payload.as_bytes())
}

/// Loads and parses `<download_dir>/active_wasm.json`, returning `None` when absent or corrupt.
///
/// # Arguments
///
/// - `&Path` - Updater download root directory.
///
/// # Returns
///
/// - `Option<PersistedWasmRecord>` - Parsed active dynamic `.wasm` record, if present and valid.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_active_wasm_manifest(download_dir: &Path) -> Option<PersistedWasmRecord> {
    let manifest_path: PathBuf = active_wasm_manifest_path(download_dir);
    let raw: String = fs::read_to_string(&manifest_path).ok()?;
    from_str::<PersistedWasmRecord>(&raw).ok()
}

/// Removes `<download_dir>/active_wasm.json` if present.
///
/// # Arguments
///
/// - `&Path` - Updater download root directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn remove_active_wasm_manifest(download_dir: &Path) {
    let manifest_path: PathBuf = active_wasm_manifest_path(download_dir);
    let _: io::Result<()> = fs::remove_file(manifest_path);
}

/// Determines whether an interrupted `.part` file should be deleted after a failed `curl` download.
///
/// # Arguments
///
/// - `bool` - Whether the caller requested cleaning up the target on failure.
/// - `u64` - Observed `.part` file length in bytes.
/// - `&str` - Trimmed `curl` stderr diagnostic text.
///
/// # Returns
///
/// - `bool` - `true` when the `.part` file should be removed instead of preserved for HTTP `Range` resume.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) fn should_remove_partial_file(
    cleanup_target: bool,
    part_len: u64,
    detail: &str,
) -> bool {
    cleanup_target || part_len == 0 || detail.contains(UPDATER_HTTP_RANGE_ERR_MARKER)
}

/// Streams a URL on native targets using any registered custom `ReleaseHttpHandler` or desktop `curl`.
///
/// # Arguments
///
/// - `&str` - Target `http://` or `https://` URL.
/// - `Option<&Path>` - Optional destination file path (when `None`, returns bytes in memory).
/// - `bool` - Whether to send GitHub REST JSON `Accept` header.
/// - `&dyn Fn(u64, u64)` - Progress callback `(downloaded_bytes, total_bytes)`.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Empty vector when written to `dest_path`, or response bytes when `None`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn fetch_url_native(
    url: &str,
    dest_path: Option<&Path>,
    json_accept: bool,
    on_progress: &dyn Fn(u64, u64),
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    if !is_valid_release_url(url) {
        return Err(UPDATER_ERR_INVALID_URL.to_string());
    }
    if cancel.load(Ordering::Acquire) {
        return Err(UPDATER_ERR_CANCELLED.to_string());
    }
    let custom_opt: Option<ReleaseHttpHandler> = safe_rwlock_read(&EXTERNAL_RELEASE_HTTP_HANDLER)
        .and_then(|guard: RwLockReadGuard<'_, Option<ReleaseHttpHandler>>| guard.clone());
    if let Some(handler) = custom_opt {
        return handler(url, dest_path, on_progress, cancel);
    }
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    {
        curl_download_native(url, dest_path, json_accept, on_progress, cancel)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: (Option<&Path>, bool) = (dest_path, json_accept);
        Err(UPDATER_ERR_NO_HTTP_HANDLER.to_string())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
unsafe extern "C" {
    /// Returns the OS process identifier of the current process.
    ///
    /// # Returns
    ///
    /// - `i32` - Active POSIX process identifier.
    fn getpid() -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Returns the OS process identifier of the current Windows process.
    ///
    /// # Returns
    ///
    /// - `u32` - Active Windows process identifier.
    fn GetCurrentProcessId() -> u32;
}

/// Returns the current operating system process identifier for collision-free temporary file naming.
///
/// # Returns
///
/// - `u32` - Process identifier (`0` if unavailable).
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
#[must_use]
fn current_process_id() -> u32 {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        unsafe { getpid().max(0) as u32 }
    }
    #[cfg(target_os = "windows")]
    {
        unsafe { GetCurrentProcessId() }
    }
}

/// Returns a per-destination lock serializing concurrent downloads targeting the same `.part` and `.headers` files.
///
/// # Arguments
///
/// - `&Path` - Destination artifact path.
///
/// # Returns
///
/// - `Arc<RwLock<()>>` - Shared lock dedicated to `dest_path`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn download_dest_lock(dest_path: &Path) -> Arc<RwLock<()>> {
    let table: &RwLock<HashMap<PathBuf, Arc<RwLock<()>>>> =
        DOWNLOAD_DEST_LOCKS.get_or_init(|| RwLock::new(HashMap::new()));
    if let Some(guard) = safe_rwlock_read(table)
        && let Some(existing) = guard.get(dest_path)
    {
        return Arc::clone(existing);
    }
    if let Some(mut guard) = safe_rwlock_write(table) {
        return Arc::clone(
            guard
                .entry(dest_path.to_path_buf())
                .or_insert_with(|| Arc::new(RwLock::new(()))),
        );
    }
    Arc::new(RwLock::new(()))
}

/// Executes a streaming `curl` transfer on desktop hosts with polling progress and immediate kill on cancel.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` URL.
/// - `Option<&Path>` - Optional destination file path.
/// - `bool` - Whether to pass the GitHub JSON `Accept` header.
/// - `&dyn Fn(u64, u64)` - Progress callback `(downloaded_bytes, total_bytes)`.
/// - `&AtomicBool` - Cooperative cancellation flag.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Empty vector for file destination, or response bytes for in-memory fetch.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
fn curl_download_native(
    url: &str,
    dest_path: Option<&Path>,
    json_accept: bool,
    on_progress: &dyn Fn(u64, u64),
    cancel: &AtomicBool,
) -> Result<Vec<u8>, String> {
    let stamp: u64 = context_monotonic_wall_ms();
    let seq: u64 = CURL_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid: u32 = current_process_id();
    let (target_file, cleanup_target): (PathBuf, bool) = match dest_path {
        Some(path) => (path.to_path_buf(), false),
        None => (
            env::temp_dir().join(format!(
                "{RELEASE_UPDATES_DIR_NAME}-{pid}-{stamp}-{seq}.tmp"
            )),
            true,
        ),
    };
    if let Some(parent) = target_file.parent() {
        fs::create_dir_all(parent)
            .map_err(|err: io::Error| format!("failed to create download dir: {err}"))?;
    }
    let part_path: PathBuf = PathBuf::from(format!("{}{RELEASE_PART_EXT}", target_file.display()));
    let hdr_path: PathBuf = PathBuf::from(format!("{}{RELEASE_HDR_EXT}", target_file.display()));
    let initial_resume_offset: u64 = if !cleanup_target && part_path.is_file() {
        fs::metadata(&part_path)
            .map(|meta: fs::Metadata| meta.len())
            .unwrap_or(0)
    } else {
        0
    };
    let resume: bool = initial_resume_offset > 0;
    let args: Vec<String> = build_curl_args(
        url,
        &hdr_path.to_string_lossy(),
        &part_path.to_string_lossy(),
        resume,
        json_accept,
    );
    let mut child: Child = Command::new(UPDATER_CMD_CURL)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err: io::Error| format!("failed to spawn curl: {err}"))?;
    let mut last_bytes: u64 = initial_resume_offset;
    let mut last_total: u64 = 0;
    loop {
        if cancel.load(Ordering::Acquire) {
            let _: io::Result<()> = child.kill();
            let _: io::Result<ExitStatus> = child.wait();
            let _: io::Result<()> = fs::remove_file(&hdr_path);
            if cleanup_target {
                let _: io::Result<()> = fs::remove_file(&part_path);
            }
            return Err(UPDATER_ERR_CANCELLED.to_string());
        }
        let cur_bytes: u64 = fs::metadata(&part_path)
            .map(|meta: fs::Metadata| meta.len())
            .unwrap_or(0);
        let parsed_total: u64 = fs::read_to_string(&hdr_path)
            .map(|txt: String| parse_final_content_length_with_resume(&txt, initial_resume_offset))
            .unwrap_or(0);
        let cur_total: u64 = if parsed_total > 0 {
            parsed_total
        } else {
            last_total
        };
        if cur_bytes != last_bytes || cur_total != last_total {
            last_bytes = cur_bytes;
            last_total = cur_total;
            on_progress(cur_bytes, cur_total);
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let _: io::Result<()> = fs::remove_file(&hdr_path);
                if !status.success() {
                    let mut err_buf: String = String::new();
                    if let Some(mut stderr_pipe) = child.stderr.take() {
                        let _: io::Result<usize> = stderr_pipe.read_to_string(&mut err_buf);
                    }
                    let detail: &str = err_buf.trim();
                    let part_len: u64 = fs::metadata(&part_path)
                        .map(|meta: fs::Metadata| meta.len())
                        .unwrap_or(0);
                    if should_remove_partial_file(cleanup_target, part_len, detail) {
                        let _: io::Result<()> = fs::remove_file(&part_path);
                    }
                    return Err(format!("download failed ({status}): {detail}"));
                }
                break;
            }
            Ok(None) => sleep(Duration::from_millis(25)),
            Err(err) => {
                let _: io::Result<()> = child.kill();
                let _: io::Result<()> = fs::remove_file(&hdr_path);
                return Err(format!("download wait failed: {err}"));
            }
        }
    }
    if cleanup_target {
        let bytes: Vec<u8> = fs::read(&part_path)
            .map_err(|err: io::Error| format!("failed to read fetched payload: {err}"))?;
        let _: io::Result<()> = fs::remove_file(&part_path);
        return Ok(bytes);
    }
    if target_file.exists() {
        let _: io::Result<()> = fs::remove_file(&target_file);
    }
    fs::rename(&part_path, &target_file)
        .map_err(|err: io::Error| format!("failed to finalize downloaded file: {err}"))?;
    let final_size: u64 = fs::metadata(&target_file)
        .map(|meta: fs::Metadata| meta.len())
        .unwrap_or(last_bytes);
    on_progress(final_size, final_size);
    Ok(Vec::new())
}

/// Reads HTTP `Content-Length` from a browser `Response` object via `Reflect`.
///
/// # Arguments
///
/// - `&Response` - Fulfilled browser Fetch `Response`.
///
/// # Returns
///
/// - `u64` - Parsed `Content-Length` in bytes, or `0` when absent or unavailable.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_response_content_length(resp: &Response) -> u64 {
    let Ok(headers_val) = Reflect::get(resp.as_ref(), &JsValue::from_str(UPDATER_JS_PROP_HEADERS))
    else {
        return 0;
    };
    let Ok(get_val) = Reflect::get(&headers_val, &JsValue::from_str(UPDATER_JS_METHOD_GET)) else {
        return 0;
    };
    let Ok(get_fn) = get_val.dyn_into::<Function>() else {
        return 0;
    };
    if let Ok(enc_val) = get_fn.call1(
        &headers_val,
        &JsValue::from_str(UPDATER_JS_HDR_CONTENT_ENCODING),
    ) && let Some(enc_str) = enc_val.as_string()
    {
        let trimmed: &str = enc_str.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case(UPDATER_HDR_IDENTITY) {
            return 0;
        }
    }
    let Ok(len_val) = get_fn.call1(
        &headers_val,
        &JsValue::from_str(UPDATER_JS_HDR_CONTENT_LENGTH),
    ) else {
        return 0;
    };
    len_val
        .as_string()
        .and_then(|txt: String| txt.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

/// Recursively pumps chunks from a browser `ReadableStreamDefaultReader` into `accum`, reporting live progress after every chunk.
///
/// # Arguments
///
/// - `JsValue` - Active browser `ReadableStreamDefaultReader` handle.
/// - `Rc<RefCell<Vec<u8>>>` - Shared accumulated byte buffer.
/// - `u64` - Authoritative `Content-Length` header value (`0` if unknown).
/// - `WebUpdateEventQueue` - Shared UI-thread event queue.
/// - `Arc<AtomicBool>` - Cooperative cancellation flag.
/// - `Rc<dyn Fn(u64, u64, &WebUpdateEventQueue)>` - Live chunk progress callback.
/// - `Rc<RefCell<Option<Box<dyn FnOnce(Vec<u8>, &WebUpdateEventQueue)>>>>` - Completion callback slot invoked once EOF arrives.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_pump_stream_reader(
    reader: JsValue,
    accum: Rc<RefCell<Vec<u8>>>,
    header_total: u64,
    queue: WebUpdateEventQueue,
    cancel: Arc<AtomicBool>,
    on_progress: Rc<dyn Fn(u64, u64, &WebUpdateEventQueue)>,
    on_done_slot: Rc<RefCell<Option<Box<dyn FnOnce(Vec<u8>, &WebUpdateEventQueue)>>>>,
) {
    if cancel.load(Ordering::Acquire) {
        return;
    }
    let Ok(read_val) = Reflect::get(&reader, &JsValue::from_str(UPDATER_JS_METHOD_READ)) else {
        return;
    };
    let Ok(read_fn) = read_val.dyn_into::<Function>() else {
        return;
    };
    let Ok(read_promise_val) = read_fn.call0(&reader) else {
        return;
    };
    let Ok(read_promise) = read_promise_val.dyn_into::<Promise>() else {
        return;
    };
    let q_ok: WebUpdateEventQueue = Rc::clone(&queue);
    let c_ok: Arc<AtomicBool> = Arc::clone(&cancel);
    let on_chunk: JsValue = Closure::once_into_js(move |chunk_res: JsValue| {
        if c_ok.load(Ordering::Acquire) {
            return;
        }
        let is_done: bool = Reflect::get(&chunk_res, &JsValue::from_str(UPDATER_JS_PROP_DONE))
            .ok()
            .and_then(|v: JsValue| v.as_bool())
            .unwrap_or(true);
        if is_done {
            let final_bytes: Vec<u8> = accum
                .try_borrow_mut()
                .map(|mut g: RefMut<'_, Vec<u8>>| take(&mut *g))
                .unwrap_or_default();
            if let Ok(mut done_guard) = on_done_slot.try_borrow_mut()
                && let Some(done_fn) = done_guard.take()
            {
                done_fn(final_bytes, &q_ok);
            }
            notify_frame_needed();
            return;
        }
        if let Ok(val) = Reflect::get(&chunk_res, &JsValue::from_str(UPDATER_JS_PROP_VALUE))
            && !val.is_null()
            && !val.is_undefined()
        {
            let arr: Uint8Array = Uint8Array::new(&val);
            let chunk_bytes: Vec<u8> = arr.to_vec();
            let cur_len: u64 = if let Ok(mut buf) = accum.try_borrow_mut() {
                buf.extend_from_slice(&chunk_bytes);
                buf.len() as u64
            } else {
                0
            };
            on_progress(cur_len, header_total, &q_ok);
            notify_frame_needed();
        }
        web_pump_stream_reader(
            reader,
            accum,
            header_total,
            q_ok,
            c_ok,
            on_progress,
            on_done_slot,
        );
    });
    let q_err: WebUpdateEventQueue = Rc::clone(&queue);
    let c_err: Arc<AtomicBool> = Arc::clone(&cancel);
    let on_err: JsValue = Closure::once_into_js(move |err_val: JsValue| {
        if c_err.load(Ordering::Acquire) {
            return;
        }
        if let Ok(mut guard) = q_err.try_borrow_mut() {
            guard.push(ReleaseUpdateEvent::Failed(format!("{err_val:?}")));
        }
        notify_frame_needed();
    });
    web_attach_promise_then2(&read_promise, &on_chunk, &on_err);
}

/// Fetches a release URL asynchronously in the browser via `window.fetch`, streaming chunks via `ReadableStream` for live progress updates and delivering complete bytes to `on_done` (no-op under `guest-wasm` where the host manages update downloads).
///
/// # Arguments
///
/// - `String` - Validated `http://` or `https://` URL.
/// - `WebUpdateEventQueue` - Shared UI-thread event queue.
/// - `Arc<AtomicBool>` - Cancellation flag checked before emitting results.
/// - `ProgFn` - Live chunk progress callback invoked with `(downloaded_bytes, header_total_bytes, queue)`.
/// - `DoneFn` - Callback invoked with downloaded response bytes.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_fetch_bytes_with_progress<ProgFn, DoneFn>(
    url: String,
    queue: WebUpdateEventQueue,
    cancel: Arc<AtomicBool>,
    on_progress: ProgFn,
    on_done: DoneFn,
) where
    ProgFn: Fn(u64, u64, &WebUpdateEventQueue) + 'static,
    DoneFn: FnOnce(Vec<u8>, &WebUpdateEventQueue) + 'static,
{
    #[cfg(feature = "guest-wasm")]
    {
        let _: (String, WebUpdateEventQueue, Arc<AtomicBool>, ProgFn, DoneFn) =
            (url, queue, cancel, on_progress, on_done);
    }
    #[cfg(not(feature = "guest-wasm"))]
    {
        let Some(win) = window() else {
            if let Ok(mut guard) = queue.try_borrow_mut() {
                guard.push(ReleaseUpdateEvent::Failed(
                    UPDATER_ERR_INVALID_URL.to_string(),
                ));
            }
            return;
        };
        let promise: Promise = win.fetch_with_str(&url);
        let q_ok: WebUpdateEventQueue = Rc::clone(&queue);
        let c_ok: Arc<AtomicBool> = Arc::clone(&cancel);
        let prog_rc: Rc<dyn Fn(u64, u64, &WebUpdateEventQueue)> = Rc::new(on_progress);
        let on_resp: JsValue = Closure::once_into_js(move |resp_val: JsValue| {
            if c_ok.load(Ordering::Acquire) {
                return;
            }
            let Ok(resp) = resp_val.dyn_into::<Response>() else {
                if let Ok(mut guard) = q_ok.try_borrow_mut() {
                    guard.push(ReleaseUpdateEvent::Failed(
                        UPDATER_ERR_INVALID_URL.to_string(),
                    ));
                }
                notify_frame_needed();
                return;
            };
            if !resp.ok() {
                let status: u16 = resp.status();
                if let Ok(mut guard) = q_ok.try_borrow_mut() {
                    guard.push(ReleaseUpdateEvent::Failed(format!("HTTP {status}")));
                }
                notify_frame_needed();
                return;
            }
            let header_total: u64 = web_response_content_length(&resp);
            if header_total > 0 {
                prog_rc(0, header_total, &q_ok);
                notify_frame_needed();
            }
            if let Ok(body_val) =
                Reflect::get(resp.as_ref(), &JsValue::from_str(UPDATER_JS_PROP_BODY))
                && !body_val.is_null()
                && !body_val.is_undefined()
                && let Ok(get_reader_val) =
                    Reflect::get(&body_val, &JsValue::from_str(UPDATER_JS_METHOD_GET_READER))
                && let Ok(get_reader_fn) = get_reader_val.dyn_into::<Function>()
                && let Ok(reader) = get_reader_fn.call0(&body_val)
            {
                let initial_cap: usize = usize::try_from(header_total)
                    .unwrap_or(0)
                    .min(64 * 1024 * 1024);
                let accum: Rc<RefCell<Vec<u8>>> =
                    Rc::new(RefCell::new(Vec::with_capacity(initial_cap)));
                let done_slot: Rc<RefCell<Option<Box<dyn FnOnce(Vec<u8>, &WebUpdateEventQueue)>>>> =
                    Rc::new(RefCell::new(Some(Box::new(on_done))));
                web_pump_stream_reader(reader, accum, header_total, q_ok, c_ok, prog_rc, done_slot);
                return;
            }
            let Ok(buf_promise) = resp.array_buffer() else {
                notify_frame_needed();
                return;
            };
            let q_buf: WebUpdateEventQueue = Rc::clone(&q_ok);
            let c_buf: Arc<AtomicBool> = Arc::clone(&c_ok);
            let on_buf: JsValue = Closure::once_into_js(move |ab_val: JsValue| {
                if c_buf.load(Ordering::Acquire) {
                    return;
                }
                let bytes: Vec<u8> = match ab_val.dyn_into::<ArrayBuffer>() {
                    Ok(ab) => Uint8Array::new(&ab).to_vec(),
                    Err(_) => Vec::new(),
                };
                on_done(bytes, &q_buf);
                notify_frame_needed();
            });
            let q_berr: WebUpdateEventQueue = Rc::clone(&q_ok);
            let on_berr: JsValue = Closure::once_into_js(move |err_val: JsValue| {
                if let Ok(mut guard) = q_berr.try_borrow_mut() {
                    guard.push(ReleaseUpdateEvent::Failed(format!("{err_val:?}")));
                }
                notify_frame_needed();
            });
            web_attach_promise_then2(&buf_promise, &on_buf, &on_berr);
        });
        let on_err: JsValue = Closure::once_into_js(move |err_val: JsValue| {
            if cancel.load(Ordering::Acquire) {
                return;
            }
            if let Ok(mut guard) = queue.try_borrow_mut() {
                guard.push(ReleaseUpdateEvent::Failed(format!("{err_val:?}")));
            }
            notify_frame_needed();
        });
        web_attach_promise_then2(&promise, &on_resp, &on_err);
    }
}

/// Fetches a release URL asynchronously in the browser via `window.fetch` and delivers bytes to `on_done` (no-op under `guest-wasm` where the host manages update downloads).
///
/// # Arguments
///
/// - `String` - Validated `http://` or `https://` URL.
/// - `WebUpdateEventQueue` - Shared UI-thread event queue.
/// - `Arc<AtomicBool>` - Cancellation flag checked before emitting results.
/// - `DoneFn` - Callback invoked with downloaded response bytes.
#[cfg(target_arch = "wasm32")]
pub(crate) fn web_fetch_bytes<DoneFn>(
    url: String,
    queue: WebUpdateEventQueue,
    cancel: Arc<AtomicBool>,
    on_done: DoneFn,
) where
    DoneFn: FnOnce(Vec<u8>, &WebUpdateEventQueue) + 'static,
{
    web_fetch_bytes_with_progress(
        url,
        queue,
        cancel,
        |_: u64, _: u64, _: &WebUpdateEventQueue| {},
        on_done,
    );
}

/// Attaches one-shot JavaScript `resolve` and `reject` callbacks to a browser `Promise` via `Promise.prototype.then`.
///
/// # Arguments
///
/// - `&Promise` - Browser `Promise` handle.
/// - `&JsValue` - One-shot fulfillment callback value.
/// - `&JsValue` - One-shot rejection callback value.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_attach_promise_then2(promise: &Promise, on_ok: &JsValue, on_err: &JsValue) {
    let promise_ref: &JsValue = promise.as_ref();
    if let Ok(then_val) = Reflect::get(promise_ref, &JsValue::from_str(UPDATER_JS_METHOD_THEN))
        && let Ok(then_fn) = then_val.dyn_into::<Function>()
    {
        let _: Result<JsValue, JsValue> = then_fn.call2(promise_ref, on_ok, on_err);
    }
}

/// Builds the `<artifact>.sha256` sidecar path paired with a cached release artifact.
///
/// # Arguments
///
/// - `&Path` - Local release artifact path.
///
/// # Returns
///
/// - `PathBuf` - Sidecar file path storing the verified lowercase SHA-256 digest.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn sha256_sidecar_path(artifact: &Path) -> PathBuf {
    PathBuf::from(format!("{}{RELEASE_SHA256_EXT}", artifact.display()))
}

/// Removes a cached release artifact and its paired `.sha256` sidecar if either exists.
///
/// # Arguments
///
/// - `&Path` - Local release artifact path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn remove_cached_artifact(artifact: &Path) {
    let _: io::Result<()> = fs::remove_file(artifact);
    let _: io::Result<()> = fs::remove_file(sha256_sidecar_path(artifact));
}

/// Persists a verified lowercase 64-hex SHA-256 digest beside a cached release artifact.
///
/// # Arguments
///
/// - `&Path` - Local release artifact path.
/// - `&str` - Verified lowercase 64-hex SHA-256 digest.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_sha256_sidecar(artifact: &Path, digest: &str) {
    let sidecar: PathBuf = sha256_sidecar_path(artifact);
    let tmp_path: PathBuf = sidecar.with_extension("sha256.tmp");
    if fs::write(&tmp_path, digest).is_ok() && fs::rename(&tmp_path, &sidecar).is_err() {
        let _: io::Result<()> = fs::remove_file(&tmp_path);
        let _: io::Result<()> = fs::write(&sidecar, digest);
    }
}

/// Reads and validates a persisted lowercase 64-hex SHA-256 sidecar digest for `artifact`.
///
/// # Arguments
///
/// - `&Path` - Local release artifact path.
///
/// # Returns
///
/// - `Option<String>` - Valid lowercase 64-hex digest, or `None` when missing or malformed.
#[cfg(not(target_arch = "wasm32"))]
fn read_sha256_sidecar(artifact: &Path) -> Option<String> {
    let text: String = fs::read_to_string(sha256_sidecar_path(artifact)).ok()?;
    let digest: String = text.trim().to_ascii_lowercase();
    is_valid_sha256_hex(&digest).then_some(digest)
}

/// Fetches `SHA256SUMS.txt` when configured and extracts the expected lowercase digest for `asset_name`.
///
/// # Arguments
///
/// - `&str` - Asset filename recorded in `SHA256SUMS.txt`.
/// - `Option<&str>` - Optional `SHA256SUMS.txt` download URL.
/// - `&AtomicBool` - Cancellation flag.
///
/// # Returns
///
/// - `Option<String>` - Expected lowercase 64-hex digest when reachable and present.
#[cfg(not(target_arch = "wasm32"))]
fn fetch_expected_sha256_native(
    asset_name: &str,
    checksums_url: Option<&str>,
    cancel: &AtomicBool,
) -> Option<String> {
    let sums_url: &str = checksums_url?;
    let sums_bytes: Vec<u8> =
        fetch_url_native(sums_url, None, false, &noop_progress, cancel).ok()?;
    let sums_text: &str = from_utf8(&sums_bytes).ok()?;
    let map: BTreeMap<String, String> = parse_sha256sums_text(sums_text);
    map.get(asset_name).cloned()
}

/// Loads an already-downloaded `dest_file` when non-empty, size-matched, and SHA-256 verified via `SHA256SUMS.txt` or its `.sha256` sidecar.
///
/// # Arguments
///
/// - `&Path` - Expected local release artifact path.
/// - `&str` - Asset filename recorded in `SHA256SUMS.txt`.
/// - `u64` - Declared asset byte size (`0` when unknown).
/// - `Option<&str>` - Optional `SHA256SUMS.txt` download URL.
/// - `&AtomicBool` - Cancellation flag.
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Verified cached artifact bytes ready for reuse, or `None` after removing corrupt/stale cache files.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn try_load_cached_artifact_native(
    dest_file: &Path,
    asset_name: &str,
    declared_size: u64,
    checksums_url: Option<&str>,
    cancel: &AtomicBool,
) -> Option<Vec<u8>> {
    if cancel.load(Ordering::Acquire) {
        return None;
    }
    let Ok(meta) = fs::metadata(dest_file) else {
        return None;
    };
    let file_len: u64 = meta.len();
    let size_bad: bool = !meta.is_file() || file_len == 0;
    let declared_bad: bool = declared_size > 0 && file_len != declared_size;
    if size_bad || declared_bad {
        remove_cached_artifact(dest_file);
        return None;
    }
    let Ok(raw_bytes) = fs::read(dest_file) else {
        return None;
    };
    let actual: String = sha256_hex(&raw_bytes);
    let remote_expected: Option<String> =
        fetch_expected_sha256_native(asset_name, checksums_url, cancel);
    let expected: Option<String> = match remote_expected {
        Some(digest) => Some(digest),
        None => {
            if cancel.load(Ordering::Acquire) {
                return None;
            }
            read_sha256_sidecar(dest_file)
        }
    };
    if expected.as_deref() == Some(actual.as_str()) {
        write_sha256_sidecar(dest_file, &actual);
        return Some(raw_bytes);
    }
    remove_cached_artifact(dest_file);
    None
}

/// Resolves and verifies an optional expected SHA-256 digest from `SHA256SUMS.txt` against `payload_bytes`.
///
/// # Arguments
///
/// - `&str` - Asset filename recorded in `SHA256SUMS.txt`.
/// - `&[u8]` - Downloaded payload bytes.
/// - `Option<&str>` - Optional `SHA256SUMS.txt` download URL.
/// - `&AtomicBool` - Cancellation flag.
///
/// # Returns
///
/// - `Result<Option<String>, String>` - `Ok(Some(digest))` when verified, `Ok(None)` when no checksum entry was available, or `Err` on mismatch.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn verify_optional_sha256_native(
    asset_name: &str,
    payload_bytes: &[u8],
    checksums_url: Option<&str>,
    cancel: &AtomicBool,
) -> Result<Option<String>, String> {
    let Some(expected) = fetch_expected_sha256_native(asset_name, checksums_url, cancel) else {
        return Ok(None);
    };
    let actual: String = sha256_hex(payload_bytes);
    if actual != expected {
        return Err(format!(
            "{UPDATER_ERR_SHA256_MISMATCH}: expected {expected}, got {actual}"
        ));
    }
    Ok(Some(actual))
}

/// No-op transfer progress listener used for small metadata and checksum requests.
///
/// # Arguments
///
/// - `u64` - Downloaded bytes (ignored).
/// - `u64` - Total bytes (ignored).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn noop_progress(downloaded: u64, total: u64) {
    let _: (u64, u64) = (downloaded, total);
}

/// Validates and live-mounts verified `.wasm` bytes via `WasmDynamicManager::mount_verified_bytes`, failing explicitly when unmountable.
///
/// # Arguments
///
/// - `Option<&WasmDynamicManager>` - Dynamic WASM manager receiving the verified module.
/// - `&str` - Target dynamic slot identifier.
/// - `&str` - Diagnostic source label (staged local path or browser URL).
/// - `&[u8]` - Verified raw `.wasm` binary bytes.
/// - `&str` - Human-readable release version.
/// - `u64` - Packed monotonic numeric version.
/// - `&str` - Human-readable byte size label.
///
/// # Returns
///
/// - `Result<String, String>` - Concise user-facing detail when mounted live, or diagnostic error message on rejection.
pub(crate) fn apply_wasm_bytes(
    wasm_mgr: Option<&WasmDynamicManager>,
    slot_id: &str,
    source_label: &str,
    wasm_bytes: &[u8],
    version: &str,
    ver_u64: u64,
    byte_label: &str,
) -> Result<String, String> {
    let Some(mgr) = wasm_mgr else {
        return Err(UPDATER_ERR_NO_WASM_MANAGER.to_string());
    };
    let sandbox_cfg: WasmSandboxConfig = WasmSandboxConfig::default();
    let parsed: WasmParsedModule = parse_wasm_binary(wasm_bytes, &sandbox_cfg)
        .map_err(|err: WasmDynamicError| format!("{UPDATER_ERR_INVALID_DYNAMIC_WASM}: {err}"))?;
    if !parsed.get_exports().contains_key(WASM_EXPORT_RENDER) {
        return Err(UPDATER_ERR_INVALID_DYNAMIC_WASM.to_string());
    }
    let target_slot: &str = if slot_id.is_empty() {
        RELEASE_HOT_UPDATE_SLOT
    } else {
        slot_id
    };
    let scope: WasmDynamicScope = if let Some(route) = target_slot.strip_prefix("page:") {
        WasmDynamicScope::page(route)
    } else if target_slot.starts_with('/') {
        WasmDynamicScope::page(target_slot)
    } else {
        WasmDynamicScope::component(target_slot)
    };
    mgr.mount_verified_bytes(scope, ver_u64, wasm_bytes.to_vec(), source_label)
        .map(|_: u64| format!("Hot-applied dynamic .wasm v{version} ({byte_label}, zero restart)"))
        .map_err(|err: WasmDynamicError| format!("{UPDATER_ERR_WASM_APPLY_FAILED}: {err}"))
}

/// Scans a raw WebAssembly binary's Export section (`id = 7`) in O(sections) without restricting opcodes, returning `true` when `export_name` is exported.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.wasm` binary bytes.
/// - `&str` - Exported symbol name to detect (for example `GUEST_EXPORT_ABI_VERSION`).
///
/// # Returns
///
/// - `bool` - `true` when `bytes` is a valid WebAssembly binary exporting `export_name`.
pub(crate) fn wasm_exports_symbol(bytes: &[u8], export_name: &str) -> bool {
    if bytes.len() < 8
        || !bytes.starts_with(WASM_BINARY_MAGIC)
        || bytes[4..8] != *WASM_BINARY_VERSION
    {
        return false;
    }
    let mut cursor: usize = 8;
    while cursor < bytes.len() {
        let sec_id: u8 = bytes[cursor];
        cursor += 1;
        let Ok(sec_len_u32) = read_uleb128(bytes, &mut cursor) else {
            return false;
        };
        let sec_len: usize = sec_len_u32 as usize;
        let Some(sec_end) = cursor.checked_add(sec_len) else {
            return false;
        };
        if sec_end > bytes.len() {
            return false;
        }
        if sec_id == WASM_SEC_EXPORT {
            let mut exp_cursor: usize = cursor;
            let Ok(count) = read_uleb128(bytes, &mut exp_cursor) else {
                return false;
            };
            for _ in 0..count {
                let Ok(name_len_u32) = read_uleb128(bytes, &mut exp_cursor) else {
                    return false;
                };
                let name_len: usize = name_len_u32 as usize;
                let Some(name_end) = exp_cursor.checked_add(name_len) else {
                    return false;
                };
                if name_end > sec_end {
                    return false;
                }
                let matched: bool = from_utf8(&bytes[exp_cursor..name_end])
                    .map(|sym: &str| sym == export_name)
                    .unwrap_or(false);
                exp_cursor = name_end;
                if exp_cursor >= sec_end {
                    return false;
                }
                exp_cursor += 1;
                if read_uleb128(bytes, &mut exp_cursor).is_err() || exp_cursor > sec_end {
                    return false;
                }
                if matched {
                    return true;
                }
            }
            return false;
        }
        cursor = sec_end;
    }
    false
}
