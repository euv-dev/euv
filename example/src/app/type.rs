use super::*;

/// Retained `requestAnimationFrame` callback slot for the browser showcase host.
pub(crate) type WebRafCallback = RefCell<Option<Closure<dyn FnMut(f64)>>>;
/// Retained DPR `MediaQueryList` and its active change listener closure.
pub(crate) type WebDprWatcher =
    RefCell<Option<(MediaQueryList, Closure<dyn FnMut(web_sys::Event)>)>>;
