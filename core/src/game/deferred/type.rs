use super::*;

/// Owned one-shot factory building a `Send` asset bundle off the UI thread (or on Frame 1 on single-threaded hosts).
pub type DeferredBundleBuilder<BundleType> = Box<dyn FnOnce() -> BundleType + Send + 'static>;

/// Owned one-shot installer committing a built asset bundle into the live `GameScene` on the UI thread.
pub type DeferredSceneInstaller<SceneType, BundleType> =
    Box<dyn FnOnce(BundleType) -> SceneType + 'static>;

/// Fast synchronous cache probe returning `true` when asset templates are already warm and can hydrate without spawning a worker thread.
pub type DeferredFastReadyCheck = Box<dyn Fn() -> bool + 'static>;

/// Lifecycle callback invoked whenever `DeferredGameScene` transitions between `Deferred`, `Loading`, and `Ready`.
pub type DeferredStateCallback = Box<dyn FnMut(DeferredSceneState) + 'static>;

/// Custom viewport placeholder renderer invoked while `DeferredGameScene` is `Deferred` or `Loading`.
pub type DeferredLoadingRenderer =
    Box<dyn FnMut(&mut GameRenderContext<'_>, DeferredSceneState) + 'static>;
