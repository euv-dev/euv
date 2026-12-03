use super::*;

/// Pluggable callback invoked when `euv dev` rebuilds ecosystem targets (`harmony`, `wearable`, `miniapp`, `quickapp`).
pub type DevRebuildHook =
    Arc<dyn Fn(&DevServerConfig, &[String]) -> io::Result<String> + Send + Sync>;
