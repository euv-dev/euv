use super::*;

/// Extension management and epoch-safe signal synchronization for `RouterReactiveExt`.
impl RouterReactiveExt {
    /// Returns or initializes the `RouterReactiveExt` attached to `router`.
    ///
    /// # Arguments
    ///
    /// - `&Router` - Target imperative router.
    ///
    /// # Returns
    ///
    /// - `Rc<Self>` - Shared reactive bridge extension attached to `router`.
    pub(crate) fn for_router(router: &Router) -> Rc<Self> {
        let ext: Rc<Self> = router.get_or_init_extension(|| Self {
            inner: RefCell::new(RouterReactiveInner {
                epoch: ReactiveRuntime::current_epoch(),
                owner_scope: None,
                current: None,
            }),
            weak_router: router.downgrade(),
            listener_id: Cell::new(0),
        });
        let Self { listener_id, .. } = ext.as_ref();
        if listener_id.get() == 0 {
            let weak_ext: Weak<Self> = Rc::downgrade(&ext);
            let id: u64 = router.on_change(move |next_path: &str| {
                if let Some(strong) = weak_ext.upgrade() {
                    strong.sync_from_core(next_path);
                }
            });
            listener_id.set(id);
        }
        ext
    }

    /// Synchronizes an imperative `Router` path transition into the reactive signal if materialized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Extension reference.
    /// - `&str` - Newly active normalized route path.
    pub(crate) fn sync_from_core(&self, next_path: &str) {
        let Self { inner, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let sig_opt: Option<Signal<String>> = match inner.try_borrow() {
            Ok(guard) => {
                if guard.epoch == current_epoch {
                    guard.current
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some(sig) = sig_opt {
            ReactiveRuntime::untracked(|| {
                let _: bool = sig.set_if_changed(next_path.to_string());
            });
        }
    }

    /// Returns the epoch-valid bidirectional `Signal<String>`, materializing it lazily when needed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Extension reference.
    /// - `&Router` - Backing imperative router supplying the initial path.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Live current-route signal.
    pub(crate) fn current_signal(&self, router: &Router) -> Signal<String> {
        let Self {
            inner, weak_router, ..
        } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let existing: Option<Signal<String>> =
            inner
                .try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, RouterReactiveInner>| {
                    if guard.epoch == current_epoch {
                        guard.current
                    } else {
                        None
                    }
                });
        if let Some(sig) = existing {
            return sig;
        }
        let initial_path: String = ReactiveRuntime::untracked(|| router.path());
        let weak_for_effect: WeakRouter = weak_router.clone();
        let (scope, sig): (Scope, Signal<String>) = ReactiveRuntime::untracked(|| {
            Scope::run_detached(|_: Scope| {
                let created: Signal<String> = Signal::new(initial_path);
                let mut initialized: bool = false;
                let _: Effect = Effect::new(move || {
                    let next_path: String = created.get();
                    if !initialized {
                        initialized = true;
                        return;
                    }
                    let _: bool = weak_for_effect.set_path(next_path);
                });
                created
            })
        });
        let stale_scope: Option<Scope> = match inner.try_borrow_mut() {
            Ok(mut guard) => {
                let old_scope: Option<Scope> = if guard.epoch == current_epoch {
                    guard.owner_scope.take()
                } else {
                    let _: Option<Scope> = guard.owner_scope.take();
                    None
                };
                guard.epoch = current_epoch;
                guard.owner_scope = Some(scope);
                guard.current = Some(sig);
                old_scope
            }
            Err(_) => Some(scope),
        };
        if let Some(old) = stale_scope {
            old.dispose();
        }
        sig
    }
}

/// Disposes the detached reactive scope owned by `RouterReactiveExt` when the router drops.
impl Drop for RouterReactiveExt {
    /// Disposes `owner_scope` if it belongs to the active reactive runtime epoch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable extension reference being dropped.
    fn drop(&mut self) {
        let Self { inner, .. } = self;
        let current_epoch: u64 = ReactiveRuntime::current_epoch();
        let to_dispose: Option<Scope> =
            inner
                .try_borrow_mut()
                .ok()
                .and_then(|mut guard: RefMut<'_, RouterReactiveInner>| {
                    let scope_opt: Option<Scope> = guard.owner_scope.take();
                    guard.current = None;
                    if guard.epoch == current_epoch {
                        scope_opt
                    } else {
                        None
                    }
                });
        if let Some(scope) = to_dispose {
            scope.dispose();
        }
    }
}

/// Implements reactive signal accessors on pure imperative `App`.
impl ReactiveAppExt for App {
    /// Returns the reactive `Signal<Option<DeepLinkEvent>>` backed by this app's `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DeepLinkEvent>>` - Reactive deep-link signal.
    fn get_deep_link(&self) -> Signal<Option<DeepLinkEvent>> {
        ReactiveBridge::ensure_installed();
        self.get_context().get_deep_link()
    }

    /// Returns the reactive `Signal<AppState>` backed by this app's `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<AppState>` - Reactive lifecycle state signal.
    fn app_state_signal(&self) -> Signal<AppState> {
        ReactiveBridge::ensure_installed();
        self.get_context().get_app_state()
    }

    /// Returns the reactive `Signal<SafeAreaInsets>` backed by this app's `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<SafeAreaInsets>` - Reactive safe-area insets signal.
    fn safe_area_signal(&self) -> Signal<SafeAreaInsets> {
        ReactiveBridge::ensure_installed();
        self.get_context().get_safe_area()
    }

    /// Returns the reactive `Signal<bool>` backed by this app's `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Application reference.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive immersive fullscreen signal.
    fn immersive_fullscreen_signal(&self) -> Signal<bool> {
        ReactiveBridge::ensure_installed();
        self.get_context().get_is_immersive_fullscreen()
    }
}

/// Implements bidirectional reactive route signals on pure imperative `Router`.
impl ReactiveRouterExt for Router {
    /// Returns the bidirectional reactive `Signal<String>` synchronized with this router's active path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `Signal<String>` - Live route signal.
    fn get_current(&self) -> Signal<String> {
        ReactiveBridge::ensure_installed();
        let ext: Rc<RouterReactiveExt> = RouterReactiveExt::for_router(self);
        ext.current_signal(self)
    }
}
