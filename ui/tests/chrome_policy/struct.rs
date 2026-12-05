use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct ChromeNodeSnapshot {
    pub(super) display: Display,
    pub(super) pointer_events: PointerEvents,
    pub(super) opacity: f32,
    pub(super) transform: Transform2D,
    pub(super) has_transition: bool,
    pub(super) visible: bool,
    pub(super) interactive: bool,
}

#[derive(Clone, Debug)]
pub(super) struct BuilderChromeRecord {
    pub(super) path: String,
    pub(super) portal_display: Display,
    pub(super) portal_pointer_events: PointerEvents,
    pub(super) top: ChromeNodeSnapshot,
    pub(super) bottom: ChromeNodeSnapshot,
}
