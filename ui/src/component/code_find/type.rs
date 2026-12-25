use super::*;

/// Shared callback evaluating a find query and option set against the host code or diff lines.
pub(crate) type CodeFindSearchCallback = Rc<dyn Fn(&str, CodeFindOptions) -> CodeFindResult>;

/// Shared callback scrolling or expanding the host code or diff viewer to reveal an active match.
pub(crate) type CodeFindRevealCallback = Rc<dyn Fn(CodeFindMatch)>;

/// Optional `(expand_signals, fullscreen_open_sig)` tuple forwarded to code-block find shortcut handlers.
pub(crate) type CodeFindHostSignals = (Option<(Signal<bool>, Signal<bool>)>, Option<Signal<bool>>);
