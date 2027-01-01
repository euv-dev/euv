use super::*;

/// Manual `Clone` implementation so `Signal<T>` is always `Copy` regardless of `T`.
impl<ValueType> Clone for Signal<ValueType>
where
    ValueType: 'static,
{
    /// Copies the lightweight 8-byte signal handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to copy.
    ///
    /// # Returns
    ///
    /// - `Self` - Identical signal handle.
    fn clone(&self) -> Self {
        *self
    }
}

/// Marker `Copy` implementation for `Signal<T>`.
impl<ValueType> Copy for Signal<ValueType> where ValueType: 'static {}

/// Zero-allocation dangling `Default` handle for `Signal<T>`, used when initializing component prop descriptors.
impl<ValueType> Default for Signal<ValueType>
where
    ValueType: 'static,
{
    /// Constructs an unallocated placeholder `Signal<T>` handle with `SignalId::default()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-cost placeholder signal handle.
    fn default() -> Self {
        Self {
            id: SignalId::default(),
            marker: PhantomData,
        }
    }
}

/// Equality comparison by underlying `SignalId`.
impl<ValueType> PartialEq for Signal<ValueType>
where
    ValueType: 'static,
{
    /// Compares two signal handles by arena identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left-hand signal handle.
    /// - `&Self` - Right-hand signal handle.
    ///
    /// # Returns
    ///
    /// - `bool` - True if both handles reference the same arena slot and generation.
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

/// Reflexive equality for `Signal<T>`.
impl<ValueType> Eq for Signal<ValueType> where ValueType: 'static {}

/// Hash implementation based on underlying `SignalId`.
impl<ValueType> Hash for Signal<ValueType>
where
    ValueType: 'static,
{
    /// Hashes the underlying arena signal identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to hash.
    /// - `&mut HasherType` - Hasher state.
    fn hash<HasherType>(&self, state: &mut HasherType)
    where
        HasherType: Hasher,
    {
        self.id().hash(state);
    }
}

/// Core reactive operations for `Signal<T>`.
impl<ValueType> Signal<ValueType>
where
    ValueType: 'static,
{
    /// Allocates a new reactive signal initialized with `initial_value`.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial signal value.
    ///
    /// # Returns
    ///
    /// - `Self` - Copyable handle to the created signal.
    #[must_use]
    pub fn new(initial_value: ValueType) -> Self {
        let id: SignalId = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.create_signal(initial_value),
            SignalId::default(),
        );
        Self {
            id,
            marker: PhantomData,
        }
    }

    /// Allocates a new reactive signal detached from any enclosing transient `Scope` so hub/store state survives UI rebuilds.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial signal value.
    ///
    /// # Returns
    ///
    /// - `Self` - Copyable handle to the created detached signal.
    #[must_use]
    pub fn new_detached(initial_value: ValueType) -> Self {
        let id: SignalId = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.create_detached_signal(initial_value),
            SignalId::default(),
        );
        Self {
            id,
            marker: PhantomData,
        }
    }

    /// Reconstructs a typed `Signal<T>` handle from an arena `SignalId`.
    ///
    /// # Arguments
    ///
    /// - `SignalId` - Arena signal identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Lightweight copyable signal handle.
    #[must_use]
    pub(crate) fn from_raw_id(id: SignalId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }

    /// Returns the underlying `SignalId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle.
    ///
    /// # Returns
    ///
    /// - `SignalId` - Underlying arena identifier.
    #[must_use]
    #[inline(always)]
    pub fn id(&self) -> SignalId {
        let Self { id, .. } = *self;
        id
    }

    /// Returns whether this signal currently has at least one active downstream subscriber.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the signal is alive and observed by at least one memo or effect.
    #[must_use]
    #[inline(always)]
    pub fn has_subscribers(&self) -> bool {
        let id: SignalId = self.id();
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.signal_has_subscribers(id),
            false,
        )
    }

    /// Returns the number of active downstream subscribers observing this signal in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of live memo or effect subscribers, or `0` if disposed.
    #[must_use]
    #[inline(always)]
    pub fn subscriber_count(&self) -> usize {
        let id: SignalId = self.id();
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.signal_subscriber_count(id),
            0,
        )
    }

    /// Returns whether this live signal stores its value inline inside the 24-byte SBO buffer without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when alive and stored inline in SBO storage.
    #[must_use]
    #[inline(always)]
    pub fn is_inline(&self) -> bool {
        let id: SignalId = self.id();
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.signal_is_inline(id),
            false,
        )
    }

    /// Records a dependency on this signal in the active observer without cloning its value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to track.
    #[inline(always)]
    pub fn track(&self) {
        track_or_defer_dependency(DependencyId::Signal(self.id()));
    }

    /// Reads the current value by cloning and tracks the active observer dependency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to read.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Current value if the signal is still alive.
    #[must_use]
    #[inline(always)]
    pub fn try_get(&self) -> Option<ValueType>
    where
        ValueType: Clone,
    {
        let id: SignalId = self.id();
        if !is_tracking_active() {
            return with_runtime_ref(
                |runtime_ref: &ReactiveRuntime| runtime_ref.read_signal_untracked::<ValueType>(id),
                None,
            );
        }
        if ref_borrow_depth() > 0 {
            return read_signal_with_ref::<ValueType, _, ValueType>(id, true, |val: &ValueType| {
                val.clone()
            });
        }
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.read_signal_cloned::<ValueType>(id),
            None,
        )
    }

    /// Reads the current value, returning `T::default()` if the signal was disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to read.
    ///
    /// # Returns
    ///
    /// - `ValueType` - Current value or default fallback.
    #[must_use]
    #[inline(always)]
    pub fn get(&self) -> ValueType
    where
        ValueType: Clone + Default,
    {
        self.try_get().unwrap_or_default()
    }

    /// Reads the current value without tracking any reactive dependency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to inspect.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Current value if alive.
    #[must_use]
    #[inline(always)]
    pub fn try_get_untracked(&self) -> Option<ValueType>
    where
        ValueType: Clone,
    {
        let id: SignalId = self.id();
        with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| runtime_ref.read_signal_untracked::<ValueType>(id),
            None,
        )
    }

    /// Reads the current value untracked, returning `T::default()` if disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to inspect.
    ///
    /// # Returns
    ///
    /// - `ValueType` - Current value or default fallback.
    #[must_use]
    #[inline(always)]
    pub fn get_untracked(&self) -> ValueType
    where
        ValueType: Clone + Default,
    {
        self.try_get_untracked().unwrap_or_default()
    }

    /// Applies `reader` directly to a shared borrowed `&T` inside the arena without cloning, returning `None` if disposed or mutably borrowed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to borrow.
    /// - `ReaderFn` - Read-only closure receiving `&T` (nested `with_ref` calls are supported).
    ///
    /// # Returns
    ///
    /// - `Option<ReturnValue>` - Closure return value when the signal is alive and readable.
    #[inline]
    pub fn try_with_ref<ReaderFn, ReturnValue>(&self, reader: ReaderFn) -> Option<ReturnValue>
    where
        ReaderFn: FnOnce(&ValueType) -> ReturnValue,
    {
        read_signal_with_ref::<ValueType, ReaderFn, ReturnValue>(self.id(), true, reader)
    }

    /// Applies `reader` directly to a shared borrowed `&T` without tracking dependencies or cloning, returning `None` if disposed or mutably borrowed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to borrow untracked.
    /// - `ReaderFn` - Read-only closure receiving `&T`.
    ///
    /// # Returns
    ///
    /// - `Option<ReturnValue>` - Closure return value when the signal is alive and readable.
    #[inline]
    pub fn try_with_ref_untracked<ReaderFn, ReturnValue>(
        &self,
        reader: ReaderFn,
    ) -> Option<ReturnValue>
    where
        ReaderFn: FnOnce(&ValueType) -> ReturnValue,
    {
        read_signal_with_ref::<ValueType, ReaderFn, ReturnValue>(self.id(), false, reader)
    }

    /// Applies `reader` directly to a shared borrowed `&T` inside the arena without cloning and tracks the active observer dependency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to borrow.
    /// - `ReaderFn` - Read-only closure receiving `&T` (nested read-only `with_ref` calls are supported; do not mutate signals inside `reader`).
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `reader`.
    #[inline]
    pub fn with_ref<ReaderFn, ReturnValue>(&self, reader: ReaderFn) -> ReturnValue
    where
        ReaderFn: FnOnce(&ValueType) -> ReturnValue,
        ReturnValue: Default,
    {
        self.try_with_ref(reader).unwrap_or_default()
    }

    /// Applies `reader` directly to a shared borrowed `&T` inside the arena without cloning or tracking dependencies.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to borrow untracked.
    /// - `ReaderFn` - Read-only closure receiving `&T`.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `reader`, or `ReturnValue::default()` if disposed or mutably borrowed.
    #[inline]
    pub fn with_ref_untracked<ReaderFn, ReturnValue>(&self, reader: ReaderFn) -> ReturnValue
    where
        ReaderFn: FnOnce(&ValueType) -> ReturnValue,
        ReturnValue: Default,
    {
        self.try_with_ref_untracked(reader).unwrap_or_default()
    }

    /// Applies `reader` to a cloned snapshot outside any `RefCell` borrow so re-entrant mutating callbacks remain safe.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to read.
    /// - `CallbackFn` - Reader closure receiving `&T`.
    ///
    /// # Returns
    ///
    /// - `Option<ReturnValue>` - Closure return value if the signal is alive.
    #[inline]
    pub fn with<CallbackFn, ReturnValue>(&self, reader: CallbackFn) -> Option<ReturnValue>
    where
        ValueType: Clone,
        CallbackFn: FnOnce(&ValueType) -> ReturnValue,
    {
        let snapshot: ValueType = self.try_get()?;
        Some(reader(&snapshot))
    }

    /// Replaces the stored value and flushes downstream reactive effects, dropping any displaced value outside the runtime borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to write.
    /// - `ValueType` - Replacement value.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the signal was alive and updated.
    #[inline(always)]
    pub fn set(&self, value: ValueType) -> bool {
        let id: SignalId = self.id();
        let (updated, should_flush, old_val, old_slot): (
            bool,
            bool,
            Option<ValueType>,
            SignalSlot,
        ) = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.write_signal(id, value),
            (false, false, None, SignalSlot::empty()),
        );
        drop(old_val);
        drop(old_slot);
        if should_flush {
            flush_effects();
        }
        updated
    }

    /// Replaces the stored value only when `value` differs from the current stored value, dropping the displaced value outside the runtime borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to write.
    /// - `ValueType` - Candidate value.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the value changed and downstream effects were scheduled.
    #[inline(always)]
    pub fn set_if_changed(&self, value: ValueType) -> bool
    where
        ValueType: PartialEq,
    {
        let id: SignalId = self.id();
        let (updated, should_flush, dropped_val): (bool, bool, Option<ValueType>) = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.write_signal_if_changed(id, value),
            (false, false, None),
        );
        drop(dropped_val);
        if should_flush {
            flush_effects();
        }
        updated
    }

    /// Mutates the stored value in place without cloning and flushes downstream effects only when `updater` returns `true`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to mutate in place.
    /// - `UpdateFn` - Mutator closure receiving `&mut ValueType` and returning `true` when downstream observers must be notified.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - `Some(changed)` when the signal was alive and mutable, or `None` when disposed or re-entrantly borrowed.
    pub fn try_update<UpdateFn>(&self, updater: UpdateFn) -> Option<bool>
    where
        UpdateFn: FnOnce(&mut ValueType) -> bool,
    {
        let id: SignalId = self.id();
        let (result, should_flush): (Option<bool>, bool) = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.update_signal_in_place(id, updater),
            (None, false),
        );
        if should_flush {
            flush_effects();
        }
        result
    }

    /// Mutates the stored value in place without cloning, returning `true` when the signal was alive and `updater` reported a change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to mutate in place.
    /// - `UpdateFn` - Mutator closure receiving `&mut ValueType` and returning `true` when downstream observers must be notified.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the signal was alive, mutated, and reported a change.
    pub fn update<UpdateFn>(&self, updater: UpdateFn) -> bool
    where
        UpdateFn: FnOnce(&mut ValueType) -> bool,
    {
        self.try_update(updater).unwrap_or(false)
    }

    /// Disposes this signal, unlinks its edges in O(deg), and drops its payload outside the runtime borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Signal handle to dispose.
    pub fn dispose(&self) {
        let id: SignalId = self.id();
        let dropped: SignalSlot = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.dispose_signal(id),
            SignalSlot::empty(),
        );
        drop(dropped);
    }
}
