use super::*;

/// Fast relaxed flag avoiding repeated `OnceLock` initialization checks after the bridge is active.
pub(crate) static BRIDGE_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Process-lifetime storage backing the installed `CoreRuntimeHooks` table.
pub(crate) static CORE_HOOKS_SLOT: OnceLock<CoreRuntimeHooks> = OnceLock::new();

/// Process-lifetime storage backing the installed `ReactiveHostHooks` table.
pub(crate) static REACTIVE_HOOKS_SLOT: OnceLock<ReactiveHostHooks> = OnceLock::new();
