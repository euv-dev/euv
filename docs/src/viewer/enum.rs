use super::*;

/// Non-reentrant browser DOM event buffered while `WEB_DOCS_RUNTIME` is borrowed mid-frame or mid-callback.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum WebDocsDeferredEvent {
    /// Deferred pointer press/release/cancel with touch/pressure metadata.
    Pointer {
        /// Event kind (`1` down, `2` up, `3` cancel).
        kind: u8,
        /// Browser `PointerEvent.pointerId`.
        pointer_id: u32,
        /// Whether pointer is a touch contact.
        is_touch: bool,
        /// Logical X coordinate inside canvas.
        pos_x: f32,
        /// Logical Y coordinate inside canvas.
        pos_y: f32,
        /// Normalized pressure (`0.0..=1.0`).
        pressure: f32,
    },
    /// Deferred keyboard event with modifier flags.
    KeyDown {
        /// DOM `KeyboardEvent.key` string.
        key: String,
        /// Control modifier.
        ctrl: bool,
        /// Shift modifier.
        shift: bool,
        /// Alt modifier.
        alt: bool,
        /// Meta modifier.
        meta: bool,
    },
    /// Deferred committed UTF-8 text input (IME or paste).
    TextInput(String),
    /// Deferred active IME pre-edit composition string (`""` clears pre-edit).
    ImePreedit(String),
    /// Deferred browser fullscreen exit reconciliation.
    FullscreenExited,
    /// Deferred browser color-scheme transition.
    ThemeChanged(ThemeMode),
}

/// Owned browser DOM event listener handle removed and dropped cleanly without `Closure::forget`.
#[cfg(target_arch = "wasm32")]
pub(crate) enum WebDocsListener {
    /// Listener attached to the active browser `Window` for one or more DOM event names.
    Window {
        /// Target browser window.
        target: Window,
        /// Registered DOM event names removed on drop.
        events: &'static [&'static str],
        /// Owned JavaScript-callable closure kept alive until drop.
        closure: Closure<dyn FnMut(web_sys::Event)>,
    },
    /// Listener attached to the active browser `Document` for one or more DOM event names.
    Document {
        /// Target browser document.
        target: Document,
        /// Registered DOM event names removed on drop.
        events: &'static [&'static str],
        /// Owned JavaScript-callable closure kept alive until drop.
        closure: Closure<dyn FnMut(web_sys::Event)>,
    },
    /// Listener attached to a browser `MediaQueryList` for one or more DOM event names.
    MediaQuery {
        /// Target media query list.
        target: MediaQueryList,
        /// Registered DOM event names removed on drop.
        events: &'static [&'static str],
        /// Owned JavaScript-callable closure kept alive until drop.
        closure: Closure<dyn FnMut(web_sys::Event)>,
    },
}
