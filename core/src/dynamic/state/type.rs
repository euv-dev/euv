use super::*;

/// Shared thread-safe trait object handle for pure background state migration.
pub type SharedStateMigrator = Arc<dyn StateMigrator>;
