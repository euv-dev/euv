use super::*;

/// Type-erased memo recomputation closure mutating the cached SBO slot in place and returning `changed`.
pub(crate) type MemoComputeFn = Rc<RefCell<dyn FnMut(&mut SignalSlot) -> bool>>;

/// Staged memo closure and prior cached SBO slot extracted outside the runtime borrow.
pub(crate) type StagedMemo = (MemoComputeFn, SignalSlot);
