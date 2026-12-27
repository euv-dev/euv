use super::*;

/// Strict Web showcase presentation mode separating true GPU direct draw, WebGL2 CPU upload, and Canvas 2D fallback.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ShowcaseWebPresentationPath {
    /// WebGL2 direct GPU primitive/uber-shader rendering (`cpu_mirror_active = false`).
    GpuDirect,
    /// WebGL2 uploading CPU-rasterized dirty rects (`precision highp float` + `texelFetch`, `cpu_mirror_active = true`).
    #[default]
    GpuUpload,
    /// Canvas 2D `putImageData` software fallback (`cpu_mirror_active = true`).
    Canvas2d,
}

/// Locked HTML5 `<canvas>` context family (a single `<canvas>` can NEVER bind both `WebGl2` and `Canvas2d`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ShowcaseWebCanvasContextFamily {
    /// Canvas locked to `webgl2` (`GpuDirect` or `GpuUpload`).
    #[default]
    WebGl2,
    /// Canvas locked to `2d` (`Canvas2d` fallback).
    Canvas2d,
}

/// Truthful browser presentation timing source for showcase rAF telemetry.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ShowcaseWebTimingSource {
    /// Browser `requestAnimationFrame` callback timestamp used strictly as a submission proxy (NOT hardware compositor proof).
    #[default]
    SubmissionProxy,
    /// Timing unavailable.
    Unobservable,
}

/// Non-reentrant browser DOM event buffered when `WEB_SHOWCASE_RUNTIME` is already borrowed mid-frame or mid-callback.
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
