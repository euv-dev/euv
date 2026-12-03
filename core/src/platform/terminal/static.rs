use super::*;

/// Async-signal-safe flag set by Unix `SIGWINCH` when the hosting PTY changes dimensions.
pub(crate) static TERMINAL_SIGWINCH_FLAG: AtomicBool = AtomicBool::new(false);

/// Guard ensuring the process-wide Unix `SIGWINCH` signal handler is installed at most once.
#[cfg(unix)]
pub(crate) static TERMINAL_SIGWINCH_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Read end of the non-blocking Unix self-pipe woken by `SIGWINCH` (`-1` when uninitialized).
#[cfg(unix)]
pub(crate) static TERMINAL_SIGWINCH_PIPE_READ: AtomicI32 = AtomicI32::new(UNIX_INVALID_FD);

/// Write end of the non-blocking Unix self-pipe signaled inside `terminal_sigwinch_handler` (`-1` when uninitialized).
#[cfg(unix)]
pub(crate) static TERMINAL_SIGWINCH_PIPE_WRITE: AtomicI32 = AtomicI32::new(UNIX_INVALID_FD);
