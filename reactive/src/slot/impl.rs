use super::*;

/// Raw pointer helpers for 24-byte aligned `SboStorage`.
impl SboStorage {
    /// Creates uninitialized 24-byte aligned storage without touching memory.
    ///
    /// # Returns
    ///
    /// - `Self` - Uninitialized aligned storage buffer.
    #[must_use]
    #[inline(always)]
    pub(crate) const fn uninit() -> Self {
        Self {
            words: [MaybeUninit::uninit(); 3],
        }
    }

    /// Returns a raw mutable pointer to the start of the aligned buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage buffer reference.
    ///
    /// # Returns
    ///
    /// - `*mut u8` - 8-byte-aligned mutable byte pointer.
    #[must_use]
    #[inline(always)]
    pub(crate) const fn as_mut_ptr(&mut self) -> *mut u8 {
        let Self { words } = self;
        words.as_mut_ptr().cast::<u8>()
    }
}

/// Static vtable lookup for `SignalVTable`.
impl SignalVTable {
    /// Returns a `'static` vtable reference for concrete type `T`.
    ///
    /// # Returns
    ///
    /// - `&'static Self` - Static type-erased vtable for `T`.
    #[must_use]
    #[inline(always)]
    pub(crate) const fn of<ValueType>() -> &'static Self
    where
        ValueType: 'static,
    {
        const {
            &Self {
                type_id: sbo_type_id::<ValueType>,
                drop_fn: sbo_drop_value::<ValueType>,
                is_inline: is_sbo_inline::<ValueType>(),
            }
        }
    }
}

/// Default empty initialization for `SignalSlot`.
impl Default for SignalSlot {
    /// Creates an empty `SignalSlot` holding no value.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty slot.
    #[inline(always)]
    fn default() -> Self {
        Self::empty()
    }
}

/// Panic-safe drop implementation releasing any inline or heap-spilled payload stored in `SignalSlot`.
impl Drop for SignalSlot {
    /// Drops the active value if present, ensuring no double-drop even on unwind.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable slot being dropped.
    #[inline]
    fn drop(&mut self) {
        self.clear();
    }
}

/// Core SBO storage, typed access, and mutation operations for `SignalSlot`.
impl SignalSlot {
    /// Creates an empty `SignalSlot` without allocating or zero-initializing storage.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty slot with `vtable == None`.
    #[must_use]
    #[inline(always)]
    pub(crate) const fn empty() -> Self {
        Self {
            storage: SboStorage::uninit(),
            vtable: None,
            marker: PhantomData,
        }
    }

    /// Creates a `SignalSlot` storing `value` inline when `size_of::<T>() <= 24 && align_of::<T>() <= 8`, or spilled to `Box` otherwise.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Value to store.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated SBO slot owning `value`.
    #[must_use]
    #[inline]
    pub(crate) fn new<ValueType>(value: ValueType) -> Self
    where
        ValueType: 'static,
    {
        let mut storage: SboStorage = SboStorage::uninit();
        let vtable: &'static SignalVTable = SignalVTable::of::<ValueType>();
        if is_sbo_inline::<ValueType>() {
            let dst: RawPtr<ValueType> = RawPtr::from_ptr(storage.as_mut_ptr()).cast::<ValueType>();
            unsafe {
                dst.write(value);
            }
        } else {
            let boxed_ptr: *mut ValueType = Box::into_raw(Box::new(value));
            let dst: RawPtr<*mut ValueType> =
                RawPtr::from_ptr(storage.as_mut_ptr()).cast::<*mut ValueType>();
            unsafe {
                dst.write(boxed_ptr);
            }
        }
        Self {
            storage,
            vtable: Some(vtable),
            marker: PhantomData,
        }
    }

    /// Returns `true` when this slot currently holds a live value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Slot reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when populated.
    #[must_use]
    #[inline(always)]
    pub(crate) fn is_some(&self) -> bool {
        let Self { vtable, .. } = self;
        vtable.is_some()
    }

    /// Returns `true` when this slot holds no value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Slot reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    #[inline(always)]
    pub(crate) fn is_empty(&self) -> bool {
        let Self { vtable, .. } = self;
        vtable.is_none()
    }

    /// Returns `true` when this slot holds a live value stored inline without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Slot reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when populated and stored inline.
    #[must_use]
    #[inline(always)]
    pub(crate) fn is_inline(&self) -> bool {
        let Self { vtable, .. } = self;
        vtable.is_some_and(|vt: &'static SignalVTable| vt.is_inline)
    }

    /// Returns a shared reference `&T` if this slot holds a live value of concrete type `T`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Slot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&ValueType>` - Borrowed value reference when live and matching `T`.
    #[must_use]
    #[inline(always)]
    pub(crate) fn downcast_ref<ValueType>(&self) -> Option<&ValueType>
    where
        ValueType: 'static,
    {
        let Self {
            storage, vtable, ..
        } = self;
        let vt: &'static SignalVTable = (*vtable)?;
        let same_type: bool = from_ref(vt) == from_ref(SignalVTable::of::<ValueType>())
            || (vt.type_id)() == TypeId::of::<ValueType>();
        if !same_type {
            return None;
        }
        if is_sbo_inline::<ValueType>() {
            let src: RawPtr<ValueType> = RawPtr::from_ref(storage).cast::<ValueType>();
            Some(unsafe { src.as_ref() })
        } else {
            let slot_ptr: RawPtr<*mut ValueType> =
                RawPtr::from_ref(storage).cast::<*mut ValueType>();
            unsafe {
                let boxed_ptr: RawPtr<ValueType> = RawPtr::from_ptr(slot_ptr.read_unaligned());
                Some(boxed_ptr.as_ref())
            }
        }
    }

    /// Returns a mutable reference `&mut T` if this slot holds a live value of concrete type `T`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable slot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&mut ValueType>` - Exclusive mutable reference when live and matching `T`.
    #[must_use]
    #[inline(always)]
    pub(crate) fn downcast_mut<ValueType>(&mut self) -> Option<&mut ValueType>
    where
        ValueType: 'static,
    {
        let Self {
            storage, vtable, ..
        } = self;
        let vt: &'static SignalVTable = (*vtable)?;
        let same_type: bool = from_ref(vt) == from_ref(SignalVTable::of::<ValueType>())
            || (vt.type_id)() == TypeId::of::<ValueType>();
        if !same_type {
            return None;
        }
        if is_sbo_inline::<ValueType>() {
            let src: RawPtr<ValueType> = RawPtr::from_mut(storage).cast::<ValueType>();
            Some(unsafe { src.as_mut() })
        } else {
            let slot_ptr: RawPtr<*mut ValueType> =
                RawPtr::from_mut(storage).cast::<*mut ValueType>();
            unsafe {
                let boxed_ptr: RawPtr<ValueType> = RawPtr::from_ptr(slot_ptr.read_unaligned());
                Some(boxed_ptr.as_mut())
            }
        }
    }

    /// Swaps `value` into this slot without dropping the previous payload while a caller holds `&mut ReactiveRuntime`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable slot reference.
    /// - `ValueType` - Replacement value.
    ///
    /// # Returns
    ///
    /// - `(Option<ValueType>, Self)` - Previous typed value (zero-allocation swap when types match) or previous type-erased slot to drop after releasing borrows.
    #[must_use]
    #[inline]
    pub(crate) fn swap_value<ValueType>(&mut self, value: ValueType) -> (Option<ValueType>, Self)
    where
        ValueType: 'static,
    {
        if let Some(existing) = Self::downcast_mut::<ValueType>(self) {
            (Some(replace(existing, value)), Self::empty())
        } else {
            (None, replace(self, Self::new(value)))
        }
    }

    /// Writes `value` into this slot, reusing existing inline or heap-spilled storage in place when types match.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable slot reference.
    /// - `ValueType` - Replacement value.
    #[inline]
    pub(crate) fn replace<ValueType>(&mut self, value: ValueType)
    where
        ValueType: 'static,
    {
        if let Some(existing) = Self::downcast_mut::<ValueType>(self) {
            *existing = value;
        } else {
            *self = Self::new(value);
        }
    }

    /// Moves the active payload slot out, leaving `Self::empty()` behind with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable slot reference.
    ///
    /// # Returns
    ///
    /// - `Self` - Previously stored slot contents.
    #[must_use]
    #[inline(always)]
    pub(crate) fn take(&mut self) -> Self {
        take(self)
    }

    /// Drops any stored value and resets this slot to empty safely even if `T::drop` panics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable slot reference.
    #[inline]
    pub(crate) fn clear(&mut self) {
        let Self {
            storage, vtable, ..
        } = self;
        if let Some(vt) = vtable.take() {
            // SAFETY: `vtable` was cleared to `None` BEFORE invoking `drop_fn`, guaranteeing
            // that `Drop` cannot double-drop `storage` even if `T::drop` unwinds.
            unsafe {
                (vt.drop_fn)(storage);
            }
        }
    }
}
