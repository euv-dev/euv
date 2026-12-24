use super::*;

/// Process-wide deduplicated interning table mapping compact 12-bit template IDs to inline `GridTrackTemplate` values.
pub(crate) static GRID_TEMPLATE_REGISTRY: OnceLock<RwLock<Vec<GridTrackTemplate>>> =
    OnceLock::new();
