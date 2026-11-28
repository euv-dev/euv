use super::*;

thread_local! {
    /// UI-thread counter recording dynamic module invocations for zero-overhead steady-state frame assertions.
    pub(crate) static DYNAMIC_MODULE_CALL_COUNT: Cell<u64> = const { Cell::new(0) };

    /// UI-thread counter recording cross-boundary Props/Event serializations.
    pub(crate) static DYNAMIC_SERIALIZATION_COUNT: Cell<u64> = const { Cell::new(0) };

    /// UI-thread counter recording manifest / slot-binding lookups.
    pub(crate) static DYNAMIC_MANIFEST_LOOKUP_COUNT: Cell<u64> = const { Cell::new(0) };
}
