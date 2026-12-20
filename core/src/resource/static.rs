use super::*;

/// Global process-wide [`ResourceIsolationPool`] singleton shared across UI subsystems.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static RESOURCE_ISOLATION_GLOBAL: OnceLock<ResourceIsolationPool> = OnceLock::new();

/// Global process-wide unified [`AssetLoader`] singleton accessible across all platforms.
pub(crate) static GLOBAL_ASSET_LOADER: OnceLock<AssetLoader> = OnceLock::new();
