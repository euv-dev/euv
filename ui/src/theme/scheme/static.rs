use super::*;

/// Process-wide thread-safe registry storing user-registered `CustomDesignScheme` definitions.
pub(crate) static CUSTOM_DESIGN_SCHEMES: OnceLock<RwLock<CustomSchemeRegistry>> = OnceLock::new();
