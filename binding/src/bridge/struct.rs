use super::*;

/// Zero-sized namespace managing idempotent hook installation between `euv-core` and `euv-reactive`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ReactiveBridge;
