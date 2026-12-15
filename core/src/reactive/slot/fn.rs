use super::*;

/// Returns `true` when type `T` fits inline inside the 24-byte, 8-byte-aligned SBO buffer.
///
/// # Returns
///
/// - `bool` - `true` when `size_of::<T>() <= 24` and `align_of::<T>() <= 8`.
#[must_use]
#[inline(always)]
pub(crate) const fn is_sbo_inline<ValueType>() -> bool {
    size_of::<ValueType>() <= SBO_INLINE_SIZE && align_of::<ValueType>() <= SBO_INLINE_ALIGN
}

/// Returns the runtime `TypeId` of concrete type `T` for `SignalVTable` dispatch.
///
/// # Returns
///
/// - `TypeId` - Type identifier of `T`.
#[must_use]
pub(crate) fn sbo_type_id<ValueType>() -> TypeId
where
    ValueType: 'static,
{
    TypeId::of::<ValueType>()
}

/// Drops an initialized concrete value `T` stored inside `storage` (inline or heap-spilled).
///
/// # Arguments
///
/// - `*mut SboStorage` - Exclusive pointer to initialized storage holding `T` or `*mut T`.
pub(crate) unsafe fn sbo_drop_value<ValueType>(storage: *mut SboStorage)
where
    ValueType: 'static,
{
    if is_sbo_inline::<ValueType>() {
        let value_ptr: RawPtr<ValueType> = RawPtr::from_ptr(storage).cast::<ValueType>();
        unsafe {
            value_ptr.drop_in_place();
        }
    } else {
        let slot_ptr: RawPtr<*mut ValueType> = RawPtr::from_ptr(storage).cast::<*mut ValueType>();
        unsafe {
            let boxed_ptr: *mut ValueType = slot_ptr.read_unaligned();
            drop(Box::from_raw(boxed_ptr));
        }
    }
}
