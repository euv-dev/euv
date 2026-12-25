use super::*;

/// Semantic version range dependency declared by an `EuvPluginManifest`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PluginDependencySpec {
    /// Target plugin identifier required by the declaring plugin.
    pub(crate) plugin_id: String,
    /// Inclusive minimum semantic version (`major.minor.patch`) required for `plugin_id`.
    pub(crate) min_version: String,
    /// Optional inclusive maximum semantic version (`major.minor.patch`) supported for `plugin_id`.
    #[new(skip)]
    #[get(skip)]
    pub(crate) max_version: Option<String>,
}

/// Versioned, serializable manifest describing a third-party or built-in `euv` ecosystem plugin.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct EuvPluginManifest {
    /// Manifest schema version (must equal `PLUGIN_MANIFEST_SCHEMA_V1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Globally unique canonical plugin identifier (e.g. `"com.example.markdown-pro"`).
    pub(crate) id: String,
    /// Human-readable display name.
    pub(crate) name: String,
    /// Plugin semantic version string (`major.minor.patch`).
    pub(crate) version: String,
    /// Minimum compatible `euv` host semantic version (`major.minor.patch`).
    pub(crate) min_euv_version: String,
    /// Optional inclusive maximum compatible `euv` host semantic version (`major.minor.patch`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) max_euv_version: Option<String>,
    /// Author or publisher attribution string.
    #[new(skip)]
    pub(crate) author: String,
    /// Concise summary of the plugin's functionality.
    #[new(skip)]
    pub(crate) description: String,
    /// Capabilities requested by the plugin and validated by `EuvPluginRegistry`.
    #[new(skip)]
    pub(crate) capabilities: Vec<PluginCapability>,
    /// Ordered list of plugin dependencies with SemVer version bounds.
    #[new(skip)]
    pub(crate) dependencies: Vec<PluginDependencySpec>,
    /// Entry-point registration symbol or module path.
    #[new(skip)]
    pub(crate) entry_point: String,
}

/// Structured compatibility audit output returned by `EuvPluginRegistry::validate_manifest`.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct PluginCompatibilityReport {
    /// Audited plugin identifier.
    pub(crate) plugin_id: String,
    /// Audited plugin semantic version.
    pub(crate) plugin_version: String,
    /// Active `euv` host semantic version evaluated against.
    pub(crate) host_version: String,
    /// Overall compatibility status verdict.
    #[get(type(copy))]
    pub(crate) status: PluginCompatibilityStatus,
    /// Human-readable list of detected compatibility or policy issues (empty when compatible).
    pub(crate) issues: Vec<String>,
}

/// Deterministic, lexicographically ordered, capability-gated registry for `euv` ecosystem plugins.
#[derive(Clone, Data, Debug)]
pub struct EuvPluginRegistry {
    /// Active `euv` host framework semantic version used for SemVer compatibility checks.
    pub(crate) host_version: String,
    /// Maximum number of plugins permitted simultaneously in this registry.
    #[get(type(copy))]
    pub(crate) max_plugins: usize,
    /// Set of host capabilities allowed for newly registered plugins.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) allowed_capabilities: BTreeSet<PluginCapability>,
    /// Registered plugin manifests stored in deterministic lexicographic order by `id`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) manifests: BTreeMap<String, EuvPluginManifest>,
    /// Set of currently enabled plugin identifiers.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) enabled_ids: BTreeSet<String>,
}
