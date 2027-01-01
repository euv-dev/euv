use super::*;

/// Type-erased memo recomputation closure mutating the cached SBO slot in place and returning `changed`.
pub(crate) type MemoComputeFn = Box<dyn FnMut(&mut SignalSlot) -> bool>;

/// Type-erased reactive side-effect callback handle.
pub(crate) type EffectCallback = Box<dyn FnMut()>;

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

/// Host hook callback wrapping a multi-effect `flush_effects` batch (e.g. to coalesce scene write locks).
pub type RunFlushBatchHook = fn(&mut dyn FnMut());

/// Staged memo recomputation closure paired with its prior cached slot and optional isolation context token.
pub(crate) type StagedMemo = (MemoComputeFn, SignalSlot, Option<ReactiveIsolationContext>);

/// Staged effect callback paired with its optional enclosing isolation context token.
pub(crate) type StagedEffect = (EffectCallback, Option<ReactiveIsolationContext>);

/// Type-erased one-shot scope disposal cleanup callback.
pub(crate) type ScopeCleanupFn = Box<dyn FnOnce()>;

/// Heap-backed cleanup callback list attached lazily to a reactive scope.
pub(crate) type ScopeCleanupList = Vec<ScopeCleanupFn>;
