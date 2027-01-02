use super::*;

/// Lock-free flag indicating reactive or scene mutations require a new rendered frame.
pub(crate) static FRAME_NEEDED: AtomicBool = AtomicBool::new(false);

/// Lock-free platform frame-wakeup callback pointer registered via `register_frame_wakeup`.
pub(crate) static FRAME_WAKEUP_HOOK: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Process-lifetime monotonic origin instant anchoring cross-platform context timeout deadlines on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static CONTEXT_MONOTONIC_ORIGIN: OnceLock<Instant> = OnceLock::new();

thread_local! {
    /// Active ambient `Context` managed automatically by `App::mount`, `with_context`, and `view!`.
    pub(crate) static ACTIVE_CONTEXT: RefCell<Option<Context>> = const { RefCell::new(None) };
    /// Nesting depth of active `SceneTree` borrows on the current thread.
    pub(crate) static SCENE_BORROW_DEPTH: Cell<u32> = const { Cell::new(0) };
    /// Active scoped mount-batch scene handle pointer `(inner_addr, tree_ptr)` enabling zero-overhead single-borrow tree construction.
    pub(crate) static ACTIVE_MOUNT_TREE: Cell<Option<(usize, NonNull<SceneTree>)>> =
        const { Cell::new(None) };
    /// Weak reference to the most recently created `SceneHandle` on this thread for single-borrow reactive flush coalescing.
    pub(crate) static LAST_AMBIENT_SCENE: RefCell<Weak<SceneHandleInner>> =
        const { RefCell::new(Weak::new()) };
    /// Flag set when `flush_effects` deferred flushing because a `SceneTree` borrow was active.
    pub(crate) static DEFERRED_EFFECT_FLUSH: Cell<bool> = const { Cell::new(false) };
    /// Thread-local request flag instructing `App` to immediately cancel active scroll inertia and smooth-scroll momentum.
    pub(crate) static SCROLL_INERTIA_CANCEL_REQUESTED: Cell<bool> = const { Cell::new(false) };
    /// Thread-local request flag instructing `App` to toggle desktop window maximization/restore.
    pub(crate) static WINDOW_MAXIMIZE_TOGGLE_REQUESTED: Cell<bool> = const { Cell::new(false) };
    /// Thread-local decoded RGBA8 image cache keyed by resolved asset URL.
    pub(crate) static NETWORK_IMAGE_CACHE: RefCell<HashMap<String, ImageBuffer>> =
        RefCell::new(HashMap::new());
    /// Thread-local in-flight callback registry deduplicating concurrent fetches for the same URL.
    pub(crate) static NETWORK_IMAGE_WAITERS: RefCell<HashMap<String, Vec<NetworkImageCallback>>> =
        RefCell::new(HashMap::new());
}
