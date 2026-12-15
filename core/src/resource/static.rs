use super::*;

/// Global process-wide [`ResourceIsolationPool`] singleton shared across UI subsystems.
pub(crate) static RESOURCE_ISOLATION_GLOBAL: OnceLock<ResourceIsolationPool> = OnceLock::new();
