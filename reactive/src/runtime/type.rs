use super::*;

/// Type-erased memo recomputation closure mutating the cached SBO slot in place and returning `changed`.
pub(crate) type MemoComputeFn = Rc<RefCell<dyn FnMut(&mut SignalSlot) -> bool>>;

/// Type-erased reactive side-effect callback handle.
pub(crate) type EffectCallback = Rc<RefCell<dyn FnMut()>>;

/// Opaque type-erased host panic-isolation context token (e.g. an enclosing error boundary handle).
pub type ReactiveIsolationContext = Rc<dyn Any>;

/// Host hook callback capturing the active panic-isolation context when creating a memo or effect.
pub type CaptureIsolationContextHook = fn() -> Option<ReactiveIsolationContext>;

/// Host hook callback executing a closure inside a captured isolation context and returning `Err(message)` on panic.
pub type RunIsolatedInContextHook =
    fn(&ReactiveIsolationContext, &mut dyn FnMut()) -> Result<(), String>;

/// Host hook callback reporting a fault caught while executing a memo or effect inside a captured isolation context.
pub type ReportIsolatedFaultHook = fn(&ReactiveIsolationContext, String);

/// Host hook callback reporting a panic caught while executing a scope cleanup closure.
pub type ReportCleanupFaultHook = fn(String);

/// Staged effect callback paired with its optional enclosing isolation context token.
pub(crate) type StagedEffect = (EffectCallback, Option<ReactiveIsolationContext>);
