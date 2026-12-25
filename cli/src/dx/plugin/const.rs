/// Default reverse-DNS prefix used when deriving a plugin ID from a plugin display name.
pub(crate) const CLI_PLUGIN_ID_PREFIX: &str = "com.euv.plugin.";

/// Default semantic version stamped onto newly scaffolded plugin manifests.
pub(crate) const CLI_PLUGIN_DEFAULT_VERSION: &str = "0.1.0";

/// Default author string stamped onto newly scaffolded plugin manifests.
pub(crate) const CLI_PLUGIN_DEFAULT_AUTHOR: &str = "EUV Plugin Author";

/// Default description template stamped onto newly scaffolded plugin manifests.
pub(crate) const CLI_PLUGIN_DEFAULT_DESC: &str =
    "Cross-platform native euv ecosystem plugin package.";

/// Error message when a requested plugin manifest path does not exist.
pub(crate) const CLI_PLUGIN_ERR_MISSING_PATH: &str = "plugin manifest path does not exist";

/// Error message when a scaffolded plugin manifest already exists on disk.
pub(crate) const CLI_PLUGIN_ERR_ALREADY_EXISTS: &str = "plugin manifest already exists";

/// Status token printed for compatible plugins in tabular CLI output.
pub(crate) const CLI_PLUGIN_STATUS_OK: &str = "COMPATIBLE";

/// Status token printed for incompatible plugins in tabular CLI output.
pub(crate) const CLI_PLUGIN_STATUS_FAIL: &str = "INCOMPATIBLE";
