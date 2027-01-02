use super::*;

/// Non-reentrant browser DOM event buffered when the Web runtime is already borrowed mid-frame or mid-callback.
#[derive(Clone, Debug, PartialEq)]
pub enum WebDeferredEvent {
    /// Deferred pointer press delivered on the next non-reentrant drain.
    PointerDown(PointerEvent),
    /// Deferred pointer release delivered on the next non-reentrant drain.
    PointerUp(PointerEvent),
    /// Deferred pointer cancellation (`0` cancels all active pointers).
    PointerCancel(u64),
    /// Deferred key down with optional printable text delivery flag.
    KeyDown {
        /// DOM `KeyboardEvent.key` string.
        key: String,
        /// DOM `KeyboardEvent.code` physical key name.
        code: String,
        /// Active keyboard modifier bitset.
        mods: Modifiers,
        /// Whether this key event is an auto-repeat.
        repeat: bool,
        /// Whether browser IME was active when the key fired.
        ime_active: bool,
    },
    /// Deferred key release delivered on the next non-reentrant drain.
    KeyUp {
        /// DOM `KeyboardEvent.key` string.
        key: String,
        /// DOM `KeyboardEvent.code` physical key name.
        code: String,
        /// Active keyboard modifier bitset.
        mods: Modifiers,
    },
    /// Deferred committed text input from IME or clipboard paste.
    TextInput(String),
    /// Deferred active IME pre-edit composition string (`""` clears pre-edit).
    ImePreedit(String),
    /// Deferred cross-platform system or lifecycle event.
    System(SystemEvent),
    /// Deferred OS/browser appearance mode change.
    ThemeChanged(ThemeMode),
    /// Deferred browser fullscreen exit reconciliation.
    FullscreenExited,
    /// Deferred full-tree relayout trigger after `document.fonts.ready` resolves.
    FontsReady,
    /// Deferred browser `popstate`/`hashchange` route synchronization carrying raw `location.hash`.
    HistoryRouteSync(String),
}
