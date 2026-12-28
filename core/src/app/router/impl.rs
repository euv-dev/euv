use super::*;

/// Default router initialized at `"/"`.
impl Default for Router {
    /// Creates a router starting at `DEFAULT_ROUTE_PATH`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized router.
    fn default() -> Self {
        Self::at(DEFAULT_ROUTE_PATH.to_string())
    }
}

/// Internal listener notification helpers on `RouterShared`.
impl RouterShared {
    /// Invokes all registered route-change listeners outside any `RefCell` borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared router storage.
    /// - `&str` - Newly active normalized route path.
    pub(crate) fn notify_change(&self, path: &str) {
        let mut single: Option<RouterChangeCallback> = None;
        let mut many: Vec<RouterChangeCallback> = Vec::new();
        {
            let Self { listeners, .. } = self;
            if let Ok(entries) = listeners.try_borrow() {
                match entries.len() {
                    0 => return,
                    1 => {
                        single = Some(Rc::clone(&entries[0].1));
                    }
                    _ => {
                        many.reserve(entries.len());
                        for entry in entries.iter() {
                            many.push(Rc::clone(&entry.1));
                        }
                    }
                }
            }
        }
        if let Some(callback) = single {
            callback(path);
        } else {
            for callback in many.into_iter() {
                callback(path);
            }
        }
    }

    /// Updates the active route path directly, pushing onto history when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared router storage.
    /// - `String` - Destination route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active path changed.
    pub(crate) fn set_path_inner(&self, path: String) -> bool {
        let normalized: String = if path.starts_with('/') {
            path
        } else {
            format!("/{path}")
        };
        let changed: bool = {
            let Self { state, .. } = self;
            match state.try_borrow_mut() {
                Ok(mut guard) => {
                    if guard.current == normalized {
                        false
                    } else {
                        let next_len: usize = guard.cursor + 1;
                        guard.history.truncate(next_len);
                        guard.history.push(normalized.clone());
                        guard.cursor = next_len;
                        guard.current = normalized.clone();
                        true
                    }
                }
                Err(_) => false,
            }
        };
        if changed {
            self.notify_change(&normalized);
        }
        changed
    }
}

/// Non-owning synchronization helpers on `WeakRouter`.
impl WeakRouter {
    /// Returns `true` when the backing `Router` is still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak router reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the router still exists.
    #[must_use]
    pub fn is_alive(&self) -> bool {
        let Self { shared } = self;
        shared.strong_count() > 0
    }

    /// Updates the backing `Router`'s active path if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak router reference.
    /// - `String` - Destination route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active path changed.
    pub fn set_path(&self, path: String) -> bool {
        let Self { shared } = self;
        match shared.upgrade() {
            Some(strong) => strong.set_path_inner(path),
            None => false,
        }
    }
}

/// Navigation history, listener, and typed extension operations for `Router`.
impl Router {
    /// Creates a pure imperative router initialized at `initial_path`.
    ///
    /// # Arguments
    ///
    /// - `String` - Initial route path.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed router.
    #[must_use]
    pub fn at(initial_path: String) -> Self {
        let normalized: String = if initial_path.starts_with('/') {
            initial_path
        } else {
            format!("/{initial_path}")
        };
        Self {
            shared: Rc::new(RouterShared {
                state: RefCell::new(RouterState {
                    current: normalized.clone(),
                    history: vec![normalized],
                    cursor: 0,
                }),
                next_listener_id: Cell::new(0),
                listeners: RefCell::new(Vec::new()),
                extensions: RefCell::new(HashMap::new()),
            }),
        }
    }

    /// Creates a non-owning `WeakRouter` handle referencing this router's backing state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `WeakRouter` - Weak router handle.
    #[must_use]
    pub fn downgrade(&self) -> WeakRouter {
        let Self { shared } = self;
        WeakRouter {
            shared: Rc::downgrade(shared),
        }
    }

    /// Returns the current active route path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `String` - Active route path.
    #[must_use]
    pub fn path(&self) -> String {
        core_on_router_read(self);
        let Self { shared } = self;
        shared
            .state
            .try_borrow()
            .map(|guard: Ref<'_, RouterState>| guard.current.clone())
            .unwrap_or_else(|_| DEFAULT_ROUTE_PATH.to_string())
    }

    /// Returns the current cursor index in the navigation history stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Current history cursor index.
    #[must_use]
    pub fn get_cursor(&self) -> usize {
        let Self { shared } = self;
        shared
            .state
            .try_borrow()
            .map(|guard: Ref<'_, RouterState>| guard.cursor)
            .unwrap_or(0)
    }

    /// Pushes a new route path onto the history stack and notifies listeners if changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router.
    /// - `String` - Destination route path.
    pub fn push(&mut self, path: String) {
        let _: bool = self.set_path(path);
    }

    /// Updates the active route path through a shared reference, pushing onto history and notifying listeners if changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `String` - Destination route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the route changed.
    pub fn set_path(&self, path: String) -> bool {
        let Self { shared } = self;
        shared.set_path_inner(path)
    }

    /// Navigates backward in history if possible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router.
    ///
    /// # Returns
    ///
    /// - `bool` - True if the route changed.
    pub fn back(&mut self) -> bool {
        let Self { shared } = self;
        let next_path: Option<String> = match shared.state.try_borrow_mut() {
            Ok(mut guard) => {
                if guard.cursor == 0 {
                    None
                } else {
                    let next_idx: usize = guard.cursor - 1;
                    if let Some(target) = guard.history.get(next_idx).cloned() {
                        guard.cursor = next_idx;
                        guard.current = target.clone();
                        Some(target)
                    } else {
                        None
                    }
                }
            }
            Err(_) => None,
        };
        if let Some(target) = next_path {
            shared.notify_change(&target);
            true
        } else {
            false
        }
    }

    /// Navigates forward in history if possible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable router.
    ///
    /// # Returns
    ///
    /// - `bool` - True if the route changed.
    pub fn forward(&mut self) -> bool {
        let Self { shared } = self;
        let next_path: Option<String> = match shared.state.try_borrow_mut() {
            Ok(mut guard) => {
                let next_idx: usize = guard.cursor + 1;
                if let Some(target) = guard.history.get(next_idx).cloned() {
                    guard.cursor = next_idx;
                    guard.current = target.clone();
                    Some(target)
                } else {
                    None
                }
            }
            Err(_) => None,
        };
        if let Some(target) = next_path {
            shared.notify_change(&target);
            true
        } else {
            false
        }
    }

    /// Returns whether backward navigation is available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `cursor > 0`.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        self.get_cursor() > 0
    }

    /// Registers an imperative listener invoked whenever the active route path changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `CallbackFn` - Listener receiving the newly active route path slice.
    ///
    /// # Returns
    ///
    /// - `u64` - Listener identifier accepted by `off_change`.
    pub fn on_change<CallbackFn>(&self, listener: CallbackFn) -> u64
    where
        CallbackFn: Fn(&str) + 'static,
    {
        let Self { shared } = self;
        let id: u64 = shared.next_listener_id.get().wrapping_add(1).max(1);
        shared.next_listener_id.set(id);
        let callback: RouterChangeCallback = Rc::new(listener);
        if let Ok(mut listeners) = shared.listeners.try_borrow_mut() {
            listeners.push((id, callback));
        }
        id
    }

    /// Unregisters a previously registered `on_change` listener by identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `u64` - Listener identifier returned by `on_change`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching listener was removed.
    pub fn off_change(&self, id: u64) -> bool {
        let Self { shared } = self;
        if let Ok(mut listeners) = shared.listeners.try_borrow_mut() {
            let before: usize = listeners.len();
            listeners.retain(|entry: &(u64, RouterChangeCallback)| entry.0 != id);
            return listeners.len() != before;
        }
        false
    }

    /// Retrieves or lazily initializes a typed per-router extension value without holding the extension-map borrow during `init`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Router reference.
    /// - `CallbackFn` - Initializer invoked once if no extension of type `ExtType` is attached yet.
    ///
    /// # Returns
    ///
    /// - `Rc<ExtType>` - Shared handle to the attached typed extension.
    #[must_use]
    pub fn get_or_init_extension<ExtType, CallbackFn>(&self, init: CallbackFn) -> Rc<ExtType>
    where
        ExtType: 'static,
        CallbackFn: FnOnce() -> ExtType,
    {
        let Self { shared } = self;
        let type_id: TypeId = TypeId::of::<ExtType>();
        let existing: Option<Rc<ExtType>> = shared.extensions.try_borrow().ok().and_then(
            |map: Ref<'_, HashMap<TypeId, Rc<dyn Any>>>| {
                map.get(&type_id)
                    .and_then(|entry: &Rc<dyn Any>| Rc::clone(entry).downcast::<ExtType>().ok())
            },
        );
        if let Some(found) = existing {
            return found;
        }
        let created: Rc<ExtType> = Rc::new(init());
        if let Ok(mut map) = shared.extensions.try_borrow_mut() {
            if let Some(raced) = map
                .get(&type_id)
                .and_then(|entry: &Rc<dyn Any>| Rc::clone(entry).downcast::<ExtType>().ok())
            {
                return raced;
            }
            let cloned: Rc<ExtType> = Rc::clone(&created);
            let erased: Rc<dyn Any> = cloned;
            let _: Option<Rc<dyn Any>> = map.insert(type_id, erased);
        }
        created
    }
}
