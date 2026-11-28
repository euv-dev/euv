/// Keyword prefix distinguishing global state lookups/initializers inside `state!(global Type [= init])`.
pub(crate) const STATE_KW_GLOBAL: &str = "global";

/// Derive trait name checked before auto-attaching `#[derive(Clone)]` on `#[state_store]` structs.
pub(crate) const STATE_DERIVE_CLONE: &str = "Clone";
