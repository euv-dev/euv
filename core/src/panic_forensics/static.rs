use super::*;

/// Atomic idempotency guard ensuring `install_panic_forensics_hook` installs exactly once per process.
pub(crate) static PANIC_FORENSICS_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Atomic flag tracking whether an interactive TUI terminal needs ANSI restore sequences before emitting panic forensics.
pub(crate) static PANIC_TERMINAL_RESTORE_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Global zero-allocation runtime context and chronological breadcrumb ring shared across threads.
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) static PANIC_RUNTIME_CONTEXT: OnceLock<RwLock<InlineRuntimeContextState>> =
    OnceLock::new();

/// Global bounded ring buffer storing captured `PanicForensicsRecord` entries for live query and tests.
pub(crate) static PANIC_FORENSICS_RING: RwLock<VecDeque<PanicForensicsRecord>> =
    RwLock::const_new(VecDeque::new());
