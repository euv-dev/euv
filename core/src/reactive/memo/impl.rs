use super::*;

/// Manual `Clone` implementation so `Memo<T>` is always `Copy`.
impl<ValueType> Clone for Memo<ValueType>
where
    ValueType: 'static,
{
    /// Copies the lightweight 8-byte memo handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle to copy.
    ///
    /// # Returns
    ///
    /// - `Self` - Identical memo handle.
    fn clone(&self) -> Self {
        *self
    }
}

/// Marker `Copy` implementation for `Memo<T>`.
impl<ValueType> Copy for Memo<ValueType> where ValueType: 'static {}

/// Equality comparison by underlying `MemoId`.
impl<ValueType> PartialEq for Memo<ValueType>
where
    ValueType: 'static,
{
    /// Compares two memo handles by arena identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left-hand memo handle.
    /// - `&Self` - Right-hand memo handle.
    ///
    /// # Returns
    ///
    /// - `bool` - True if both handles reference the same memo slot and generation.
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
    }
}

/// Reflexive equality for `Memo<T>`.
impl<ValueType> Eq for Memo<ValueType> where ValueType: 'static {}

/// Identity accessors for `Memo<T>`.
impl<ValueType> Memo<ValueType>
where
    ValueType: 'static,
{
    /// Returns the underlying `MemoId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle.
    ///
    /// # Returns
    ///
    /// - `MemoId` - Underlying arena identifier.
    #[must_use]
    pub fn id(&self) -> MemoId {
        let Self { id, .. } = *self;
        id
    }
}

/// Core reactive memoization operations for `Memo<T>`.
impl<ValueType> Memo<ValueType>
where
    ValueType: Clone + PartialEq + 'static,
{
    /// Creates a new lazy memoized derived computation evaluated on first read with value-equality short-circuiting.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Computation closure evaluated lazily on first read and whenever upstream dependencies change.
    ///
    /// # Returns
    ///
    /// - `Self` - Copyable handle to the lazy memo.
    #[must_use]
    pub fn new<CallbackFn>(mut compute: CallbackFn) -> Self
    where
        CallbackFn: FnMut() -> ValueType + 'static,
    {
        let id: MemoId = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                runtime_ref.create_memo(move |slot: &mut SignalSlot| {
                    let next_val: ValueType = compute();
                    if let Some(prev_val) = slot.downcast_mut::<ValueType>() {
                        if *prev_val == next_val {
                            return false;
                        }
                        *prev_val = next_val;
                        return true;
                    }
                    slot.replace(next_val);
                    true
                })
            },
            MemoId::default(),
        );
        Self {
            id,
            marker: PhantomData,
        }
    }

    /// Evaluates the memo if stale, tracks it in the current observer, and returns a cloned value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle to read.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Current computed value if alive.
    #[must_use]
    pub fn try_get(&self) -> Option<ValueType> {
        read_memo_fused::<ValueType>(self.id())
    }

    /// Evaluates the memo if stale and returns the value or `T::default()` if disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle to read.
    ///
    /// # Returns
    ///
    /// - `ValueType` - Computed value or default fallback.
    #[must_use]
    pub fn get(&self) -> ValueType
    where
        ValueType: Default,
    {
        self.try_get().unwrap_or_default()
    }

    /// Evaluates the memo if stale and applies `reader` directly to a shared borrowed `&T` without cloning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle to borrow.
    /// - `ReaderFn` - Read-only closure receiving `&T`.
    ///
    /// # Returns
    ///
    /// - `Option<ReturnValue>` - Closure return value if alive and readable.
    #[inline]
    pub fn try_with_ref<ReaderFn, ReturnValue>(&self, reader: ReaderFn) -> Option<ReturnValue>
    where
        ReaderFn: FnOnce(&ValueType) -> ReturnValue,
    {
        read_memo_with_ref::<ValueType, ReaderFn, ReturnValue>(self.id(), reader)
    }

    /// Evaluates the memo if stale and applies `reader` directly to a shared borrowed `&T` without cloning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle to borrow.
    /// - `ReaderFn` - Read-only closure receiving `&T`.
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

    /// Disposes this memo, unlinks all its edges in O(deg), and drops its cached value outside the runtime borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Memo handle to dispose.
    pub fn dispose(&self) {
        let id: MemoId = self.id();
        let dropped: SignalSlot = with_runtime(
            |runtime_ref: &mut ReactiveRuntime| runtime_ref.dispose_memo(id),
            SignalSlot::empty(),
        );
        drop(dropped);
    }
}
