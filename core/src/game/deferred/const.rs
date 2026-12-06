/// Default number of presentation frames deferred on initial route entry so page chrome paints hitch-free before heavy scene hydration.
pub const DEFAULT_DEFERRED_ENTRY_FRAMES: u8 = 1;

/// Default number of simulation frames deferred after `GameEngineHost::resume_clean()` so cached viewports blit hitch-free on route re-entry.
pub const DEFAULT_DEFERRED_RESUME_FRAMES: u8 = 1;

/// Default loading banner title shown on the deferred frame before a game scene finishes hydrating.
pub const DEFAULT_DEFERRED_LOADING_TITLE: &str = "Loading interactive scene...";
