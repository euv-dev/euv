use super::*;

/// Shared thread-safe trait object handle for pluggable release transports.
pub type SharedReleaseTransport = Arc<dyn ReleaseTransport>;
