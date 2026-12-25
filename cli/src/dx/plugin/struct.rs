use super::*;

/// Result returned by `euv plugin init` after writing a new `euv-plugin.json`.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct PluginInitReport {
    /// Filesystem path where `euv-plugin.json` was written.
    pub(crate) manifest_path: PathBuf,
    /// Generated plugin manifest payload.
    pub(crate) manifest: EuvPluginManifest,
}

/// Summary row for a single discovered plugin returned by `euv plugin list`.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct PluginListEntry {
    /// Source `euv-plugin.json` path on disk.
    pub(crate) manifest_path: PathBuf,
    /// Parsed plugin manifest.
    pub(crate) manifest: EuvPluginManifest,
    /// Host SemVer and capability compatibility report.
    pub(crate) compatibility: PluginCompatibilityReport,
}

/// Aggregated report produced by `euv plugin list`.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct PluginListReport {
    /// Scanned root directory path.
    pub(crate) root_dir: PathBuf,
    /// Host `euv` semantic version evaluated against.
    pub(crate) host_version: String,
    /// Lexicographically sorted plugin discovery entries.
    pub(crate) plugins: Vec<PluginListEntry>,
}
