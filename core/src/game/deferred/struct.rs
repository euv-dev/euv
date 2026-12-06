use super::*;

/// Configuration governing zero-hitch deferred route entry and loading presentation for `DeferredGameScene`.
#[derive(Clone, Data, Debug)]
pub struct DeferredSceneConfig {
    /// Number of presentation frames to defer before hydrating heavy scene assets (`1` keeps route-switch Frame 0 hitch-free).
    #[get(type(copy))]
    pub(crate) entry_defer_frames: u8,
    /// Whether cold asset bundle construction may execute on a background worker thread on native hosts.
    #[get(type(copy))]
    pub(crate) background_loading: bool,
    /// Title rendered inside the default loading placeholder while hydrating.
    pub(crate) loading_title: String,
    /// Viewport clear color rendered behind the default loading placeholder.
    #[get(type(copy))]
    pub(crate) loading_backdrop: Color,
    /// Accent text color rendered inside the default loading placeholder pill.
    #[get(type(copy))]
    pub(crate) loading_accent: Color,
}

/// Standardized zero-hitch `GameScene` wrapper deferring heavy asset initialization off Frame 0 and supporting non-blocking background hydration.
#[derive(CustomDebug)]
pub struct DeferredGameScene<SceneType, BundleType = SceneType>
where
    SceneType: GameScene,
    BundleType: Send + 'static,
{
    /// Active deferral and loading presentation configuration.
    pub(crate) config: DeferredSceneConfig,
    /// Remaining Frame-0 presentation deferrals before hydration commits.
    pub(crate) remaining_defer_frames: u8,
    /// Optional shared runtime toggle controlling whether background worker loading is active.
    pub(crate) bg_enabled_flag: Option<Rc<Cell<bool>>>,
    /// One-shot builder constructing the `Send` asset bundle.
    #[debug(skip)]
    pub(crate) bundle_builder: Option<DeferredBundleBuilder<BundleType>>,
    /// One-shot installer converting the built bundle into the live `SceneType` on the UI thread.
    #[debug(skip)]
    pub(crate) scene_installer: Option<DeferredSceneInstaller<SceneType, BundleType>>,
    /// Optional probe detecting warm global asset caches for direct Frame-1 hydration.
    #[debug(skip)]
    pub(crate) fast_ready_check: Option<DeferredFastReadyCheck>,
    /// Optional callback notified on `DeferredSceneState` transitions.
    #[debug(skip)]
    pub(crate) on_state_change: Option<DeferredStateCallback>,
    /// Optional custom loading canvas renderer overriding the built-in placeholder card.
    #[debug(skip)]
    pub(crate) loading_renderer: Option<DeferredLoadingRenderer>,
    /// Active non-blocking background worker building `BundleType` off the UI thread.
    #[debug(skip)]
    pub(crate) bg_task: Option<BackgroundTask<BundleType>>,
    /// Hydrated live inner `GameScene` once committed.
    #[debug(skip)]
    pub(crate) scene: Option<SceneType>,
    /// Most recently published lifecycle state.
    pub(crate) last_state: DeferredSceneState,
    /// Whether `on_state_change` has emitted its initial non-ready state at least once.
    pub(crate) notified_initial_state: bool,
}
