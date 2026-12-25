/// Current JSON manifest schema version for third-party `euv` plugins.
pub const PLUGIN_MANIFEST_SCHEMA_V1: u32 = 1;

/// Default maximum number of registered plugins permitted in one `EuvPluginRegistry`.
pub const PLUGIN_REGISTRY_DEFAULT_MAX_PLUGINS: usize = 256;

/// Canonical manifest filename recognized by `euv plugin` discovery commands.
pub const PLUGIN_MANIFEST_FILENAME: &str = "euv-plugin.json";

/// Maximum permitted length in bytes for a canonical reverse-DNS or kebab-case plugin identifier.
pub const PLUGIN_ID_MAX_LEN: usize = 96;

/// Default minimum `euv` host version stamped onto newly scaffolded plugin manifests.
pub const PLUGIN_DEFAULT_MIN_EUV_VERSION: &str = "0.77.0";

/// Default entry-point symbol exported by newly scaffolded plugin crates.
pub const PLUGIN_DEFAULT_ENTRY_POINT: &str = "euv_plugin_register";

/// Diagnostic message emitted when a plugin manifest omits its identifier.
pub(crate) const PLUGIN_ERR_EMPTY_ID: &str = "plugin identifier must not be empty";

/// Diagnostic message emitted when a plugin identifier contains disallowed characters or exceeds bounds.
pub(crate) const PLUGIN_ERR_INVALID_ID: &str =
    "plugin identifier must use ASCII letters, digits, '.', '-', or '_'";

/// Diagnostic message emitted when a manifest schema version does not match `PLUGIN_MANIFEST_SCHEMA_V1`.
pub(crate) const PLUGIN_ERR_SCHEMA_MISMATCH: &str = "unsupported plugin manifest schema version";

/// Diagnostic message emitted when a plugin semantic version fails `CompareVersion` validation.
pub(crate) const PLUGIN_ERR_INVALID_VERSION: &str =
    "invalid semantic version (expected major.minor.patch)";

/// Diagnostic message emitted when the active `euv` host version is older than `min_euv_version`.
pub(crate) const PLUGIN_ERR_HOST_TOO_OLD: &str = "host euv version is below plugin minimum";

/// Diagnostic message emitted when the active `euv` host version exceeds `max_euv_version`.
pub(crate) const PLUGIN_ERR_HOST_TOO_NEW: &str = "host euv version exceeds plugin maximum";

/// Diagnostic message emitted when registering an already registered plugin identifier.
pub(crate) const PLUGIN_ERR_DUPLICATE: &str = "plugin identifier is already registered";

/// Diagnostic message emitted when a plugin requests a capability denied by registry policy.
pub(crate) const PLUGIN_ERR_CAPABILITY_DENIED: &str = "plugin capability denied by host policy";

/// Diagnostic message emitted when a declared plugin dependency is not registered.
pub(crate) const PLUGIN_ERR_DEP_MISSING: &str = "required plugin dependency is not registered";

/// Diagnostic message emitted when a registered dependency violates the requested version range.
pub(crate) const PLUGIN_ERR_DEP_VERSION: &str = "plugin dependency version is out of range";

/// Diagnostic message emitted when plugin dependencies form a cycle.
pub(crate) const PLUGIN_ERR_DEP_CYCLE: &str = "cyclic dependency detected across plugins";

/// Diagnostic message emitted when a lookup targets an unregistered plugin identifier.
pub(crate) const PLUGIN_ERR_NOT_FOUND: &str = "plugin identifier is not registered";

/// Diagnostic message emitted when `EuvPluginRegistry` reaches its configured capacity limit.
pub(crate) const PLUGIN_ERR_CAPACITY: &str = "plugin registry capacity exceeded";
