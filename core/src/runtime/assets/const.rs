/// Default CPU RAM byte ceiling enforced by `AssetManager` (`64 MiB`).
pub const DEFAULT_ASSET_RAM_BUDGET_BYTES: usize = 64 * 1024 * 1024;

/// Default GPU VRAM byte ceiling enforced by `AssetManager` (`128 MiB`).
pub const DEFAULT_ASSET_VRAM_BUDGET_BYTES: usize = 128 * 1024 * 1024;

/// Diagnostic error message when an asset exceeds configured RAM or VRAM budgets even after LRU eviction.
pub(crate) const ASSET_ERR_BUDGET_EXCEEDED: &str = "asset exceeds configured memory budget";

/// Diagnostic error message when completing a load request that was already canceled.
pub(crate) const ASSET_ERR_CANCELED: &str = "asset load request was canceled";

/// Diagnostic error message when referencing a stale, released, or evicted `AssetHandle`.
pub(crate) const ASSET_ERR_INVALID_HANDLE: &str = "asset handle is stale or evicted";
