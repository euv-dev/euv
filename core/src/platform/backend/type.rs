use super::*;

/// Thread-local live-resize callback entry `(trampoline_fn, context_addr)`.
pub(crate) type LiveResizeTrampolineEntry = (fn(usize, NativeLiveResizeAction), usize);
