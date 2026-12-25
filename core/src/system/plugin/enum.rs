use super::*;

/// Explicit host capability declared by an `EuvPluginManifest` and enforced by `EuvPluginRegistry`.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginCapability {
    /// Registers custom native `euv-ui` widgets or dynamic UI component templates.
    UiComponents,
    /// Supplies light/dark design theme palettes and typography presets.
    ThemePack,
    /// Registers slash commands or action-bar hooks.
    DynamicCommands,
    /// Reads or writes isolated plugin-scoped persistent storage.
    StorageAccess,
    /// Performs outbound network requests within sandbox allowlists.
    NetworkAccess,
    /// Invokes native OS platform bridges (notifications, biometrics, file pickers).
    PlatformBridge,
    /// Supplies custom media decoders or audio DSP nodes.
    MediaCodec,
    /// Extends 2D/3D game scenes, shaders, or procedural asset pipelines.
    Game3dExtension,
    /// Contributes developer inspector panels, telemetry collectors, or profilers.
    DevTools,
    /// Extends accessibility semantics, screen-reader bridges, or localization packs.
    Accessibility,
}

/// Overall compatibility verdict produced when validating an `EuvPluginManifest` against a host version and registry.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum PluginCompatibilityStatus {
    /// Manifest schema, versions, capabilities, and dependencies satisfy host constraints.
    #[default]
    Compatible,
    /// Active `euv` host version is older than the plugin's `min_euv_version`.
    HostTooOld,
    /// Active `euv` host version exceeds the plugin's `max_euv_version`.
    HostTooNew,
    /// Manifest identifier, schema version, or semantic version string is malformed.
    InvalidManifest,
    /// One or more declared capabilities are disallowed by host policy.
    CapabilityDenied,
    /// One or more declared plugin dependencies are missing or incompatible.
    DependencyIncompatible,
}

/// Structured error returned by `EuvPluginRegistry` lifecycle and validation operations.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PluginRegistryError {
    /// Manifest identifier was empty or whitespace-only.
    EmptyId,
    /// Manifest identifier violated syntax or length constraints.
    InvalidId(String),
    /// Manifest schema version did not match `PLUGIN_MANIFEST_SCHEMA_V1`.
    UnsupportedSchema(u32),
    /// A semantic version string failed `CompareVersion` validation.
    InvalidVersion(String),
    /// Plugin identifier is already present in the registry.
    DuplicatePlugin(String),
    /// Host `euv` version did not satisfy `[min_euv_version, max_euv_version]`.
    HostVersionMismatch {
        /// Plugin identifier being checked.
        plugin_id: String,
        /// Active host `euv` version string.
        host_version: String,
        /// Minimum required host version.
        min_euv_version: String,
        /// Optional maximum supported host version.
        max_euv_version: Option<String>,
    },
    /// Plugin declared a capability not present in the registry allowlist.
    CapabilityDenied {
        /// Plugin identifier requesting the capability.
        plugin_id: String,
        /// Denied capability variant.
        capability: PluginCapability,
    },
    /// Declared dependency was not registered before load-order resolution.
    DependencyMissing {
        /// Dependent plugin identifier.
        plugin_id: String,
        /// Missing dependency identifier.
        dependency_id: String,
    },
    /// Registered dependency version fell outside the caller's declared range.
    DependencyVersionMismatch {
        /// Dependent plugin identifier.
        plugin_id: String,
        /// Registered dependency identifier.
        dependency_id: String,
        /// Installed version of the dependency.
        installed_version: String,
        /// Minimum version required by the dependent plugin.
        min_version: String,
    },
    /// Dependency graph across registered plugins contains a cycle.
    DependencyCycle(Vec<String>),
    /// Requested plugin identifier was not found in the registry.
    NotFound(String),
    /// Registry reached `max_plugins` capacity.
    CapacityExceeded(usize),
}
