use super::*;

/// Async-signal-safe flag set by Unix `SIGWINCH` when the hosting PTY changes dimensions.
pub(crate) static TERMINAL_SIGWINCH_FLAG: AtomicBool = AtomicBool::new(false);

/// Guard ensuring the process-wide Unix `SIGWINCH` signal handler is installed at most once.
#[cfg(unix)]
pub(crate) static TERMINAL_SIGWINCH_INSTALLED: AtomicBool = AtomicBool::new(false);
