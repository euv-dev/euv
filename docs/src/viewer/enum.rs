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
    /// Deferred browser fullscreen exit reconciliation.
    FullscreenExited,
    /// Deferred browser color-scheme transition.
    ThemeChanged(ThemeMode),
}
