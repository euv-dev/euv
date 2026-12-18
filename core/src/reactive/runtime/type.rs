use super::*;

/// Type-erased memo recomputation closure mutating the cached SBO slot in place and returning `changed`.
pub(crate) type MemoComputeFn = Rc<RefCell<dyn FnMut(&mut SignalSlot) -> bool>>;

/// Type-erased reactive side-effect callback handle.
pub(crate) type EffectCallback = Rc<RefCell<dyn FnMut()>>;

/// Staged effect callback paired with its optional enclosing scene error boundary tripper.
pub(crate) type StagedEffect = (EffectCallback, Option<Rc<ErrorBoundaryTripper>>);
