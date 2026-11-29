use super::*;

/// Type-erased memo recomputation closure mutating the cached SBO slot in place and returning `changed`.
pub(crate) type MemoComputeFn = Rc<RefCell<dyn FnMut(&mut SignalSlot) -> bool>>;
