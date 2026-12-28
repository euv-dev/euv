use super::*;

/// Copy handle semantics for `LocalState<T>`.
impl<ValueType> Copy for LocalState<ValueType> where ValueType: 'static {}

/// Clone handle semantics for `LocalState<T>`.
impl<ValueType> Clone for LocalState<ValueType>
where
    ValueType: 'static,
{
    /// Copies the lightweight `LocalState<T>` handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Copied handle pointing to the same local state slot.
    fn clone(&self) -> Self {
        *self
    }
}

/// Handle equality comparison for `LocalState<T>`.
impl<ValueType> PartialEq for LocalState<ValueType>
where
    ValueType: 'static,
{
    /// Compares two `LocalState<T>` handles by underlying signal identity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left handle.
    /// - `&Self` - Right handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both handles reference the same state slot.
    fn eq(&self, other: &Self) -> bool {
        let Self { signal: lhs } = *self;
        let Self { signal: rhs } = *other;
        lhs == rhs
    }
}

/// Full equality marker for `LocalState<T>`.
impl<ValueType> Eq for LocalState<ValueType> where ValueType: 'static {}

/// Scoped local state creation, reading, writing, and change observation for `LocalState<T>`.
impl<ValueType> LocalState<ValueType>
where
    ValueType: 'static,
{
    /// Creates a new reactive `LocalState<T>` owned by the active component or page `Scope`.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial local state value.
    ///
    /// # Returns
    ///
    /// - `Self` - Lightweight handle to the local reactive state.
    #[must_use]
    pub fn new(initial: ValueType) -> Self {
        Self {
            signal: Signal::new(initial),
        }
    }

    /// Returns the underlying `Signal<T>` handle for interoperability with `view!` and widgets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    ///
    /// # Returns
    ///
    /// - `Signal<ValueType>` - Underlying fine-grained reactive signal.
    #[must_use]
    pub fn signal(&self) -> Signal<ValueType> {
        let Self { signal } = *self;
        signal
    }

    /// Reads the current value reactively and registers dependency tracking on the active observer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    ///
    /// # Returns
    ///
    /// - `ValueType` - Current cloned state value.
    #[must_use]
    pub fn get(&self) -> ValueType
    where
        ValueType: Clone + Default,
    {
        self.signal().get()
    }

    /// Reads the current value without tracking dependencies.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    ///
    /// # Returns
    ///
    /// - `ValueType` - Current cloned state value.
    #[must_use]
    pub fn get_untracked(&self) -> ValueType
    where
        ValueType: Clone + Default,
    {
        self.signal().get_untracked()
    }

    /// Replaces the stored local state value and notifies active subscribers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    /// - `ValueType` - Replacement value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the state slot is still alive.
    pub fn set(&self, value: ValueType) -> bool {
        self.signal().set(value)
    }

    /// Replaces the stored value only when `value` differs from the current state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    /// - `ValueType` - Candidate replacement value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed and subscribers were notified.
    pub fn set_if_changed(&self, value: ValueType) -> bool
    where
        ValueType: PartialEq,
    {
        self.signal().set_if_changed(value)
    }

    /// Reads the current value without tracking dependencies, returning `None` if disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Current cloned state value if alive.
    #[must_use]
    pub fn try_get_untracked(&self) -> Option<ValueType>
    where
        ValueType: Clone,
    {
        self.signal().try_get_untracked()
    }

    /// Subscribes a change watcher receiving `(&previous, &next)` whenever this local state mutates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Local state handle.
    /// - `CallbackFn` - Change observer invoked on subsequent mutations (skipped during `Scope::freeze()`, coalesced on `Scope::resume()`).
    ///
    /// # Returns
    ///
    /// - `Effect` - Scope-owned watcher effect handle.
    #[must_use]
    pub fn watch<CallbackFn>(&self, mut handler: CallbackFn) -> Effect
    where
        ValueType: Clone,
        CallbackFn: FnMut(&ValueType, &ValueType) + 'static,
    {
        let sig: Signal<ValueType> = self.signal();
        let prev_cell: Rc<RefCell<Option<ValueType>>> = Rc::new(RefCell::new(None));
        Effect::new(move || {
            if let Some(next) = sig.try_get() {
                let prev_opt: Option<ValueType> = match prev_cell.try_borrow_mut() {
                    Ok(mut guard) => guard.replace(next.clone()),
                    Err(_) => None,
                };
                if let Some(prev) = prev_opt {
                    handler(&prev, &next);
                }
            }
        })
    }
}

/// Global singleton state registration, access, mutation, and scope-aware change watching for `GlobalState`.
impl GlobalState {
    /// Registers or replaces a type-keyed root-lifetime global state value of type `T`.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial or replacement global state value.
    ///
    /// # Returns
    ///
    /// - `Signal<ValueType>` - Root-lifetime reactive signal bound to global type `T`.
    pub fn provide<ValueType>(initial: ValueType) -> Signal<ValueType>
    where
        ValueType: 'static,
    {
        let (id, should_flush, old_val, old_slot): (SignalId, bool, Option<ValueType>, SignalSlot) =
            with_runtime(
                |runtime_ref: &mut ReactiveRuntime| runtime_ref.provide_global_state(initial),
                (SignalId::default(), false, None, SignalSlot::empty()),
            );
        drop(old_val);
        drop(old_slot);
        if should_flush {
            flush_effects();
        }
        Signal::from_raw_id(id)
    }

    /// Looks up a previously registered global state signal of type `T`.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<ValueType>>` - Registered global signal if present.
    #[must_use]
    pub fn use_state<ValueType>() -> Option<Signal<ValueType>>
    where
        ValueType: 'static,
    {
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.lookup_global_state::<ValueType>(),
            None,
        )
        .map(Signal::from_raw_id)
    }

    /// Returns the registered global state signal of type `T`, lazily initializing it with `init` when absent.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Lazy initializer invoked only when global state `T` has not yet been registered.
    ///
    /// # Returns
    ///
    /// - `Signal<ValueType>` - Root-lifetime reactive signal for global state `T`.
    #[must_use]
    pub fn use_or_init<ValueType, CallbackFn>(init: CallbackFn) -> Signal<ValueType>
    where
        ValueType: 'static,
        CallbackFn: FnOnce() -> ValueType,
    {
        let id: SignalId = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.get_or_init_global_state(init),
            SignalId::default(),
        );
        Signal::from_raw_id(id)
    }

    /// Reactively reads the current value of global state `T`, tracking dependency on the active observer.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Current global state value if registered.
    #[must_use]
    pub fn get<ValueType>() -> Option<ValueType>
    where
        ValueType: Clone + 'static,
    {
        Self::use_state::<ValueType>().and_then(|sig: Signal<ValueType>| sig.try_get())
    }

    /// Reads the current value of global state `T` without tracking reactive dependencies.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Current global state value if registered.
    #[must_use]
    pub fn get_untracked<ValueType>() -> Option<ValueType>
    where
        ValueType: Clone + 'static,
    {
        Self::use_state::<ValueType>().and_then(|sig: Signal<ValueType>| sig.try_get_untracked())
    }

    /// Replaces the registered global state `T` and notifies all active observers.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Replacement global state value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when global state `T` existed and was updated.
    pub fn set<ValueType>(value: ValueType) -> bool
    where
        ValueType: 'static,
    {
        match Self::use_state::<ValueType>() {
            Some(sig) => sig.set(value),
            None => false,
        }
    }

    /// Replaces global state `T` only when `value` differs from the stored value.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Candidate replacement value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the state changed.
    pub fn set_if_changed<ValueType>(value: ValueType) -> bool
    where
        ValueType: PartialEq + 'static,
    {
        match Self::use_state::<ValueType>() {
            Some(sig) => sig.set_if_changed(value),
            None => false,
        }
    }

    /// Subscribes a scope-owned change watcher receiving `(&previous, &next)` whenever global state `T` updates.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Change callback (automatically suspended when owning page is frozen and coalesced on resume).
    ///
    /// # Returns
    ///
    /// - `Option<Effect>` - Watcher effect handle if global state `T` is registered.
    #[must_use]
    pub fn watch<ValueType, CallbackFn>(mut handler: CallbackFn) -> Option<Effect>
    where
        ValueType: Clone + 'static,
        CallbackFn: FnMut(&ValueType, &ValueType) + 'static,
    {
        let sig: Signal<ValueType> = Self::use_state::<ValueType>()?;
        let prev_cell: Rc<RefCell<Option<ValueType>>> = Rc::new(RefCell::new(None));
        Some(Effect::new(move || {
            if let Some(next) = sig.try_get() {
                let prev_opt: Option<ValueType> = match prev_cell.try_borrow_mut() {
                    Ok(mut guard) => guard.replace(next.clone()),
                    Err(_) => None,
                };
                if let Some(prev) = prev_opt {
                    handler(&prev, &next);
                }
            }
        }))
    }

    /// Registers or replaces a string-keyed global state channel storing `T`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Channel name.
    /// - `ValueType` - Initial or replacement value.
    ///
    /// # Returns
    ///
    /// - `Signal<ValueType>` - Root-lifetime signal handle.
    pub fn provide_named<ValueType>(name: &str, initial: ValueType) -> Signal<ValueType>
    where
        ValueType: 'static,
    {
        let (id, should_flush, old_val, old_slot): (SignalId, bool, Option<ValueType>, SignalSlot) =
            with_runtime(
                |runtime_ref: &mut ReactiveRuntime| {
                    runtime_ref.provide_named_global_state(name, initial)
                },
                (SignalId::default(), false, None, SignalSlot::empty()),
            );
        drop(old_val);
        drop(old_slot);
        if should_flush {
            flush_effects();
        }
        Signal::from_raw_id(id)
    }

    /// Looks up a string-keyed global state channel storing `T`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Channel name.
    ///
    /// # Returns
    ///
    /// - `Option<Signal<ValueType>>` - Registered signal handle if present.
    #[must_use]
    pub fn use_named<ValueType>(name: &str) -> Option<Signal<ValueType>>
    where
        ValueType: 'static,
    {
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.lookup_named_global_state(name),
            None,
        )
        .map(Signal::from_raw_id)
    }

    /// Subscribes a scope-owned watcher receiving `(&previous, &next)` for a string-keyed global state channel.
    ///
    /// # Arguments
    ///
    /// - `&str` - Channel name.
    /// - `CallbackFn` - Change callback.
    ///
    /// # Returns
    ///
    /// - `Option<Effect>` - Watcher effect handle if the named channel exists.
    #[must_use]
    pub fn watch_named<ValueType, CallbackFn>(name: &str, mut handler: CallbackFn) -> Option<Effect>
    where
        ValueType: Clone + 'static,
        CallbackFn: FnMut(&ValueType, &ValueType) + 'static,
    {
        let sig: Signal<ValueType> = Self::use_named::<ValueType>(name)?;
        let prev_cell: Rc<RefCell<Option<ValueType>>> = Rc::new(RefCell::new(None));
        Some(Effect::new(move || {
            if let Some(next) = sig.try_get() {
                let prev_opt: Option<ValueType> = match prev_cell.try_borrow_mut() {
                    Ok(mut guard) => guard.replace(next.clone()),
                    Err(_) => None,
                };
                if let Some(prev) = prev_opt {
                    handler(&prev, &next);
                }
            }
        }))
    }
}
