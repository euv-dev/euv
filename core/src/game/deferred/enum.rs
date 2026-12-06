/// Hydration lifecycle phase of a `DeferredGameScene`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeferredSceneState {
    /// Initial route-entry deferral frames are still painting page chrome before scene hydration starts.
    Deferred,
    /// Heavy scene assets are being built off-thread or pending next-frame hydration.
    Loading,
    /// Inner `GameScene` is hydrated and receiving live fixed updates and rendering.
    Ready,
}
